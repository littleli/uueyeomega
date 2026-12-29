#!/usr/bin/env python3
"""Build Debian, portable tar and AppImage artifacts; validate ELF inputs."""
import argparse,hashlib,os,platform,shutil,struct,subprocess,tarfile,tempfile,tomllib
from pathlib import Path
from appimage import build_appimage
ROOT=Path(__file__).resolve().parents[1]
def run(*args,**kw): return subprocess.run(args,check=True,**kw)
def main():
 p=argparse.ArgumentParser();p.add_argument('--binary',type=Path);p.add_argument('--appimage-only',action='store_true',help='Rebuild only AppImage, preserving other existing format files');args=p.parse_args();os.chdir(ROOT)
 if platform.system()!='Linux': raise SystemExit('Run inside Linux (or scripts/package-linux-container.sh on this Mac).')
 if not args.binary: run('cargo','build','--locked','--release','-p','uueyeomega-desktop')
 binary=(args.binary or ROOT/'target/release/uueyeomega-desktop').resolve();header=binary.read_bytes()[:64]
 if header[:6]!=b'\x7fELF\x02\x01':raise SystemExit('Expected a 64-bit little-endian Linux ELF binary')
 machine=struct.unpack_from('<H',header,18)[0]
 arch,target={62:('amd64','x86_64-unknown-linux-gnu'),183:('arm64','aarch64-unknown-linux-gnu')}.get(machine,(None,None))
 if not arch:raise SystemExit('Unsupported ELF architecture')
 host_arch=subprocess.check_output(['dpkg','--print-architecture'],text=True).strip()
 if host_arch!=arch:raise SystemExit(f'Package {arch} binaries in a matching {arch} Debian environment, not {host_arch}')
 version=tomllib.loads((ROOT/'Cargo.toml').read_text())['workspace']['package']['version'];out=ROOT/'dist/linux'/target;out.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(prefix='uueyeomega-package-') as tmp:
  tmp=Path(tmp);probe=tmp/'probe';stage=probe/'debian/uueyeomega';bindir=stage/'usr/bin';bindir.mkdir(parents=True);shutil.copy2(binary,bindir/'uueyeomega');(bindir/'uueyeomega').chmod(0o755)
  for size in [48,128,256,512,1024]:
   dest=stage/f'usr/share/icons/hicolor/{size}x{size}/apps/local.uueyeomega.rust.png';dest.parent.mkdir(parents=True);shutil.copy2(ROOT/f'packaging/linux/icons/{size}.png',dest)
  applications=stage/'usr/share/applications';applications.mkdir(parents=True);shutil.copy2(ROOT/'packaging/linux/local.uueyeomega.rust.desktop',applications)
  doc=stage/'usr/share/doc/uueyeomega';doc.mkdir(parents=True);shutil.copy2(ROOT/'packaging/linux/README.txt',doc);shutil.copy2(ROOT/'LICENSE',doc/'copyright')
  if args.appimage_only:
   build_appimage(stage,out,version,{'arm64':'aarch64','amd64':'x86_64'}[arch])
   artifacts=sorted(f for f in out.iterdir() if f.name.startswith(f'UuEyeOmega-{version}-') and f.name.endswith(('.deb','.tar.gz','.AppImage')))
   (out/'SHA256SUMS').write_text(''.join(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n' for f in artifacts))
   print(out);return
  # Let Debian's own tooling derive the actual linked-library requirements.
  (probe/'debian').mkdir(parents=True,exist_ok=True);(probe/'debian/control').write_text('Source: uueyeomega\nSection: utils\nPriority: optional\nMaintainer: UuEyeOmega contributors <uueyeomega@localhost>\n\nPackage: uueyeomega\nArchitecture: any\nDescription: Local WiZ lighting controller\n')
  deps=subprocess.check_output(['dpkg-shlibdeps','-O','-edebian/uueyeomega/usr/bin/uueyeomega'],cwd=probe,text=True).strip().removeprefix('shlibs:Depends=')
  runtime=['libxkbcommon0','libxkbcommon-x11-0','libwayland-client0'];depends=', '.join(filter(None,[deps,*runtime]));control=stage/'DEBIAN';control.mkdir()
  maintainer=os.environ.get('UUEYEOMEGA_MAINTAINER','UuEyeOmega contributors <uueyeomega@localhost>')
  if '\n' in maintainer or '\r' in maintainer:raise SystemExit('Invalid maintainer field')
  (control/'control').write_text(f'Package: uueyeomega\nVersion: {version}\nArchitecture: {arch}\nSection: utils\nPriority: optional\nMaintainer: {maintainer}\nDepends: {depends}\nRecommends: xdg-desktop-portal, xdg-desktop-portal-gtk | xdg-desktop-portal-kde | xdg-desktop-portal-gnome, mesa-vulkan-drivers\nInstalled-Size: {sum(f.stat().st_size for f in stage.rglob("*") if f.is_file())//1024}\nDescription: Local WiZ lighting controller\n Native Rust desktop application for lights on your local network.\n')
  deb=out/f'UuEyeOmega-{version}-{arch}.deb';run('dpkg-deb','--root-owner-group','--build',str(stage),str(deb))
  portable=tmp/'UuEyeOmega';portable.mkdir();shutil.copy2(binary,portable/'uueyeomega');(portable/'uueyeomega').chmod(0o755);shutil.copy2(ROOT/'packaging/linux/README.txt',portable);shutil.copy2(ROOT/'assets/icons/appicon.png',portable)
  launcher=portable/'AppRun';launcher.write_text('#!/bin/sh\nset -eu\nHERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)\nexec "$HERE/uueyeomega" "$@"\n');launcher.chmod(0o755)
  archive=out/f'UuEyeOmega-{version}-{target}.tar.gz'
  with tarfile.open(archive,'w:gz') as tar:tar.add(portable,arcname='UuEyeOmega')
  appimage=build_appimage(stage,out,version,{'arm64':'aarch64','amd64':'x86_64'}[arch])
  (out/'SHA256SUMS').write_text(''.join(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n' for f in [deb,archive,appimage]))
  print(out)
if __name__=='__main__':main()
