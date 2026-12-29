#!/usr/bin/env python3
"""Verify Linux archive checksums, ELF architecture and identical guarded payloads."""
import argparse, hashlib, json, struct, subprocess, tarfile, tempfile
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('directory',type=Path);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
root=a.directory.resolve();entries=[]
for line in (root/'SHA256SUMS').read_text().splitlines():
 expected,name=line.split(maxsplit=1);path=root/name.strip();assert hashlib.sha256(path.read_bytes()).hexdigest()==expected,(name,'checksum')
 with tempfile.TemporaryDirectory() as work:
  work=Path(work)
  if name.endswith('.deb'):
   subprocess.run(['dpkg-deb','-x',str(path),str(work)],check=True);payload=(work/'usr/bin/uueyeomega').read_bytes()
  elif name.endswith('.tar.gz'):
   with tarfile.open(path) as archive:payload=archive.extractfile('UuEyeOmega/uueyeomega').read()
  elif name.endswith('.AppImage'):
   h=path.read_bytes()[:64];offset=struct.unpack_from('<Q',h,40)[0]+struct.unpack_from('<H',h,58)[0]*struct.unpack_from('<H',h,60)[0]
   subprocess.run(['unsquashfs','-quiet','-no-progress','-o',str(offset),'-d',str(work/'appdir'),str(path),'usr/bin/uueyeomega'],check=True,stdout=subprocess.DEVNULL)
   payload=(work/'appdir/usr/bin/uueyeomega').read_bytes()
  else:raise ValueError(name)
  assert payload[:6]==b'\x7fELF\x02\x01'
  arch={183:'aarch64',62:'x86_64'}[struct.unpack_from('<H',payload,18)[0]]
  assert root.name.startswith(arch)
  assert b'File selection in progress' in payload,'missing chooser safeguard'
  assert b'room-id-' in payload,'missing ID-based room navigation'
  entries.append(dict(file=name,sha256=expected,payload_sha256=hashlib.sha256(payload).hexdigest(),architecture=arch))
assert len(entries)==3 and len({e['payload_sha256'] for e in entries})==1,'release formats differ'
a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(json.dumps(dict(passed=True,artifacts=entries),indent=2));print(root.name,'all checksums, architectures and guarded payloads match')
