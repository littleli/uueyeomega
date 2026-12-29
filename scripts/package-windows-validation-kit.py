#!/usr/bin/env python3
"""Assemble an offline-copyable Windows validation kit; never claims native results."""
import argparse
import hashlib
import json
import re
from pathlib import Path
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
p = argparse.ArgumentParser()
p.add_argument('--target', choices=['x86_64-pc-windows-gnu', 'x86_64-pc-windows-msvc'], default='x86_64-pc-windows-gnu')
args = p.parse_args()
version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
base = ROOT / 'dist/windows'
installer = base / args.target / f'UuEyeOmega-{version}-{args.target}-setup.exe'
if not installer.is_file():
    p.error(f'Build the installer first: {installer}')
files = {
    'README.md': ROOT / 'docs/validation/WINDOWS_NATIVE_TEST.md',
    'scripts/test-windows-native.ps1': ROOT / 'scripts/test-windows-native.ps1',
    'scripts/test-windows-desktop.py': ROOT / 'scripts/test-windows-desktop.py',
    'packaging/windows/tests/requirements.txt': ROOT / 'packaging/windows/tests/requirements.txt',
    installer.relative_to(ROOT).as_posix(): installer,
}
# The guide is copied to the kit root; repository-only navigation cannot
# resolve there. Keep external links and render source-document references as
# plain paths, rather than shipping misleading clickable links.
contents = {name: path.read_bytes() for name, path in files.items()}
def standalone_reference(match):
    label, target = match.groups()
    if re.match(r"[a-zA-Z][\w+.-]*:", target) or target.startswith("#"):
        return match.group(0)
    source = (files['README.md'].parent / target.split('#', 1)[0]).resolve()
    return f"{label} (source: `{source.relative_to(ROOT).as_posix()}`)"
contents['README.md'] = re.sub(r"\[([^]\n]+)\]\(([^\s)]+)\)", standalone_reference,
                                contents['README.md'].decode()).encode()
metadata = {'status': 'prepared', 'executed_on_windows': False, 'target': args.target,
            'version': version, 'sha256': {name: hashlib.sha256(data).hexdigest() for name, data in contents.items()}}
archive = base / f'UuEyeOmega-{version}-windows-validation-kit.zip'
with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as z:
    for name, data in contents.items():
        z.writestr(name, data)
    z.writestr('LOCAL_VALIDATION.json', json.dumps(metadata, indent=2) + '\n')
    z.writestr('SHA256SUMS', ''.join(f'{digest}  {name}\n' for name, digest in metadata['sha256'].items()))
archive.with_suffix(archive.suffix + '.sha256').write_text(f'{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n')
with zipfile.ZipFile(archive) as z:
    assert z.testzip() is None
print(archive)
