"""Build a type-2 AppImage using checksum-pinned official AppImage tooling."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
# Keep glibc and the ELF loader on the host. Bundle the runtime-loaded display
# libraries explicitly: they do not appear in the Rust executable's DT_NEEDED.
HOST_LIBRARIES = re.compile(r'^(ld-linux.*|lib(c|m|dl|rt|pthread|util|resolv|anl)\.so\..*|libnss_.*)$')
SEEDS = ['libgcc_s.so.1', 'libxcb.so.1', 'libxkbcommon.so.0', 'libxkbcommon-x11.so.0', 'libwayland-client.so.0']


def tool_file(kind, arch):
    pins = json.loads((ROOT / 'packaging/linux/appimage/tools.json').read_text())
    pin = pins[kind]
    asset = pin['assets'][arch]
    cache = Path(os.environ.get('UUEYEOMEGA_APPIMAGE_CACHE', ROOT / 'dist/appimage-tools'))
    cache.mkdir(parents=True, exist_ok=True)
    path = cache / (asset['sha256'] + '-' + asset['name'])
    if not path.exists():
        url = f"https://api.github.com/repos/{pin['repository']}/releases/assets/{asset['id']}"
        request = urllib.request.Request(url, headers={'Accept': 'application/octet-stream', 'User-Agent': 'UuEyeOmega-packaging'})
        with urllib.request.urlopen(request, timeout=90) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != asset['sha256']:
            raise RuntimeError(f"Checksum mismatch for official {asset['name']}; refusing to execute")
        with tempfile.NamedTemporaryFile(dir=cache, delete=False) as tmp:
            tmp.write(data)
            temporary = Path(tmp.name)
        temporary.replace(path)
    if hashlib.sha256(path.read_bytes()).hexdigest() != asset['sha256']:
        raise RuntimeError(f'Corrupt packaging cache: {path}')
    path.chmod(0o755)
    return path


def elf_machine(path):
    with path.open('rb') as file:
        header = file.read(64)
    if header[:6] != b'\x7fELF\x02\x01':
        raise RuntimeError(f'Expected a little-endian ELF64: {path}')
    return struct.unpack_from('<H', header, 18)[0]


def dependencies(path):
    result = subprocess.run(['ldd', str(path)], text=True, capture_output=True, check=True)
    if 'not found' in result.stdout:
        raise RuntimeError(f'Missing dependency for {path}: {result.stdout}')
    return [(match.group(1), Path(match.group(2))) for match in re.finditer(r'^\s*(\S+) => (/\S+)', result.stdout, re.M)]


def package_owner(path):
    candidates = [str(path)]
    if str(path).startswith('/usr/lib/'):
        candidates.append(str(path)[4:])
    elif str(path).startswith('/lib/'):
        candidates.append('/usr' + str(path))
    for candidate in candidates:
        result = subprocess.run(['dpkg-query', '-S', candidate], text=True, capture_output=True)
        if result.returncode == 0:
            return result.stdout.split(': ', 1)[0].split(':', 1)[0]
    raise RuntimeError(f'Cannot identify package copyright for {path}')


def build_appimage(stage, out, version, arch):
    machine = {'aarch64': 183, 'x86_64': 62}[arch]
    tool = tool_file('appimagetool', arch)
    runtime = tool_file('runtime', arch)
    if elf_machine(tool) != machine or elf_machine(runtime) != machine:
        raise RuntimeError('Wrong AppImage tool/runtime architecture')
    with tempfile.TemporaryDirectory(prefix='uueyeomega-appimage-') as tmp:
        appdir = Path(tmp) / 'UuEyeOmega.AppDir'
        shutil.copytree(stage / 'usr', appdir / 'usr')
        shutil.copy2(ROOT / 'packaging/linux/appimage/AppRun', appdir / 'AppRun')
        (appdir / 'AppRun').chmod(0o755)
        desktop = 'local.uueyeomega.rust.desktop'
        icon = 'local.uueyeomega.rust.png'
        (appdir / desktop).symlink_to('usr/share/applications/' + desktop)
        (appdir / icon).symlink_to('usr/share/icons/hicolor/512x512/apps/' + icon)
        (appdir / '.DirIcon').symlink_to(icon)
        library_dir = appdir / 'usr/lib'
        library_dir.mkdir(parents=True, exist_ok=True)
        cache = subprocess.check_output(['/sbin/ldconfig', '-p'], text=True)
        available = {name: Path(path) for name, path in re.findall(r'^\s*(\S+) \([^\n]*\) => (\S+)', cache, re.M)}
        pending = [(name, available[name]) for name in SEEDS]
        pending += dependencies(appdir / 'usr/bin/uueyeomega')
        bundled = {}
        packages = {'xkb-data'}
        while pending:
            name, path = pending.pop()
            if name in bundled or HOST_LIBRARIES.fullmatch(name):
                continue
            resolved = path.resolve()
            if elf_machine(resolved) != machine:
                raise RuntimeError(f'Wrong architecture for bundled library: {resolved}')
            package = package_owner(resolved)
            packages.add(package)
            shutil.copy2(resolved, library_dir / name)
            bundled[name] = {'package': package, 'sha256': hashlib.sha256(resolved.read_bytes()).hexdigest()}
            pending += dependencies(resolved)
        xkb = Path('/usr/share/X11/xkb')
        if not xkb.is_dir():
            raise RuntimeError('Install xkb-data before building an AppImage')
        shutil.copytree(xkb, appdir / 'usr/share/X11/xkb', symlinks=True)
        notices = appdir / 'usr/share/doc/uueyeomega/bundled-licenses'
        notices.mkdir()
        for package in sorted(packages):
            copyright_file = Path('/usr/share/doc') / package / 'copyright'
            if not copyright_file.is_file():
                raise RuntimeError(f'Missing copyright notice for {package}')
            shutil.copy2(copyright_file, notices / (package + '.copyright'))
        shutil.copytree('/usr/share/common-licenses', appdir / 'usr/share/common-licenses')
        (notices / 'libraries.json').write_text(json.dumps(bundled, indent=2) + '\n')
        subprocess.run(['desktop-file-validate', str(appdir / desktop)], check=True)
        output = out / f'UuEyeOmega-{version}-{arch}.AppImage'
        env = os.environ | {'ARCH': arch, 'APPIMAGE_EXTRACT_AND_RUN': '1', 'VERSION': version}
        # Execute the verified tool's extracted payload. This also works when an
        # existing binfmt emulator recognizes ELF but rejects AppImage's AI marker.
        tool_bytes = tool.read_bytes()
        section_offset = struct.unpack_from('<Q', tool_bytes, 40)[0]
        section_size, section_count = struct.unpack_from('<HH', tool_bytes, 58)
        filesystem_offset = section_offset + section_size * section_count
        if not section_count or tool_bytes[filesystem_offset:filesystem_offset + 4] != b'hsqs':
            raise RuntimeError('Unsupported official tool AppImage layout')
        extracted_tool = Path(tmp) / 'appimagetool'
        subprocess.run(['unsquashfs', '-quiet', '-no-progress', '-o', str(filesystem_offset), '-d', str(extracted_tool), str(tool)], check=True)
        subprocess.run([str(extracted_tool / 'AppRun'), '--mksquashfs-opt=-no-xattrs', '--runtime-file', str(runtime), str(appdir), str(output)], env=env, check=True)
        output.chmod(0o755)
        with output.open('rb') as file:
            header = file.read(64)
        if header[8:11] != b'AI\x02' or elf_machine(output) != machine:
            raise RuntimeError('Invalid type-2 AppImage output')
        return output
