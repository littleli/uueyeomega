#!/usr/bin/env python3
"""Package an explicitly cross-built GNU Windows binary; never claims native validation."""
import hashlib,re,shutil,subprocess,tempfile,tomllib,zipfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
version=tomllib.loads((root/'Cargo.toml').read_text())['workspace']['package']['version'];target='x86_64-pc-windows-gnu'
binary=root/f'target/{target}/release/uueyeomega-desktop.exe'
if binary.read_bytes()[:2]!=b'MZ':raise SystemExit('Not a PE executable')
imports=subprocess.check_output(['x86_64-w64-mingw32-objdump','-p',str(binary)],text=True)
dlls=re.findall(r'DLL Name:\s*(\S+)',imports)
# Catch toolchain runtime DLLs before shipping a portable archive that cannot launch.
if any(d.lower().startswith(('libgcc','libstdc++','libwinpthread')) for d in dlls):raise SystemExit(f'Unbundled MinGW runtime dependency: {dlls}')
out=root/'dist/windows'/target;out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix='uueyeomega-windows-') as tmp:
 stage=Path(tmp);shutil.copy2(binary,stage/'UuEyeOmega.exe');shutil.copy2(root/'assets/icons/icon.ico',stage/'app.ico');shutil.copy2(root/'packaging/windows/README.txt',stage);shutil.copy2(root/'LICENSE',stage/'LICENSE.txt')
 archive=out/f'UuEyeOmega-{version}-{target}.zip'
 with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as z:
  for file in sorted(stage.iterdir()):z.write(file,file.name)
 installer=out/f'UuEyeOmega-{version}-{target}-setup.exe'
 subprocess.run(['makensis',f'-DAPP_VERSION={version}',f'-DSOURCE_DIR={stage}',f'-DOUTPUT_FILE={installer}',str(root/'packaging/windows/installer.nsi')],check=True)
 (out/'SHA256SUMS').write_text(''.join(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n' for f in [archive,installer]))
 (out/'imports.txt').write_text('\n'.join(dlls)+'\n')
 print(out)
