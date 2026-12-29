#!/usr/bin/env python3
"""Inspect the packaged PE/resource tree without executing Windows code."""
import argparse,struct,zipfile,xml.etree.ElementTree as ET
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('archive',type=Path);args=p.parse_args()
with zipfile.ZipFile(args.archive) as z:
 assert z.testzip() is None
 data=z.read('UuEyeOmega.exe');ico=z.read('app.ico');assert ico==(Path(__file__).resolve().parents[1]/'assets/icons/icon.ico').read_bytes()
assert data[:2]==b'MZ';pe=struct.unpack_from('<I',data,0x3c)[0];assert data[pe:pe+4]==b'PE\0\0'
machine,nsects=struct.unpack_from('<HH',data,pe+4);assert machine==0x8664,'Expected x64 PE'
optsize=struct.unpack_from('<H',data,pe+20)[0];opt=pe+24;assert struct.unpack_from('<H',data,opt)[0]==0x20b
assert struct.unpack_from('<H',data,opt+68)[0]==2,'Expected GUI subsystem'
sections=[]
for i in range(nsects):
 off=opt+optsize+i*40;vsize,va,rawsize,raw=struct.unpack_from('<IIII',data,off+8);sections.append((va,max(vsize,rawsize),raw))
def rva(addr):
 for va,size,raw in sections:
  if va<=addr<va+size:return raw+addr-va
 raise AssertionError('Unmapped RVA')
resource_rva=struct.unpack_from('<I',data,opt+112+16)[0];base=rva(resource_rva)
def entries(offset):
 count=sum(struct.unpack_from('<HH',data,base+offset+12));return [struct.unpack_from('<II',data,base+offset+16+8*i) for i in range(count)]
types=dict(entries(0));assert {3,14,16,24}<=types.keys(),f'Missing icon/version/manifest: {types.keys()}'
def leaf(offset):
 while offset&0x80000000:offset=entries(offset&0x7fffffff)[0][1]
 addr,size=struct.unpack_from('<II',data,base+offset);return data[rva(addr):rva(addr)+size]
def leaves(offset):
 if offset&0x80000000:
  return [payload for _,child in entries(offset&0x7fffffff) for payload in leaves(child)]
 return [leaf(offset)]
frames=[]
for i in range(struct.unpack_from('<H',ico,4)[0]):
 size,offset=struct.unpack_from('<II',ico,6+i*16+8);frames.append(ico[offset:offset+size])
assert set(leaves(types[3]))==set(frames),'Embedded icon pixels differ from supplied bulb icon'
manifest=leaf(types[24]);ET.fromstring(manifest);assert b'asInvoker' in manifest and b'PerMonitorV2' in manifest
version=leaf(types[16]);assert 'UuEyeOmega'.encode('utf-16le') in version
print('Verified: ZIP CRC, x64 GUI PE, embedded bulb icon, version info and asInvoker/DPI manifest.')
