#!/usr/bin/env python3
"""Collect only the expected four-platform package outputs for a tagged draft."""
import hashlib,json,os,shutil,tomllib
from pathlib import Path
version=tomllib.loads(Path('Cargo.toml').read_text())['workspace']['package']['version']
assert os.environ['RELEASE_TAG']=='v'+version,'tag must match Cargo version'
expected=[f'UuEyeOmega-{version}-macos-arm64.zip',f'UuEyeOmega-{version}-x86_64-pc-windows-msvc-setup.exe',f'UuEyeOmega-{version}-x86_64-pc-windows-msvc.zip']
for arch,deb in [('x86_64','amd64'),('aarch64','arm64')]:
 expected += [f'UuEyeOmega-{version}-{deb}.deb',f'UuEyeOmega-{version}-{arch}-unknown-linux-gnu.tar.gz',f'UuEyeOmega-{version}-{arch}.AppImage']
out=Path('release-assets');out.mkdir(exist_ok=True);records=[]
for name in expected:
 found=list(Path('release-input').rglob(name));assert len(found)==1,(name,'missing or duplicate')
 dest=out/name;shutil.copy2(found[0],dest);records.append({'file':name,'sha256':hashlib.sha256(dest.read_bytes()).hexdigest(),'size':dest.stat().st_size})
(out/'SHA256SUMS').write_text(''.join(f"{r['sha256']}  {r['file']}\n" for r in records))
(out/'release-manifest.json').write_text(json.dumps({'version':version,'commit':os.environ.get('GITHUB_SHA'),'run':os.environ.get('GITHUB_RUN_ID'),'artifacts':records,'interactive_windows_validation':'pending'},indent=2))
