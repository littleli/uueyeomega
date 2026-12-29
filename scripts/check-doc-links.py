#!/usr/bin/env python3
"""Check repository documentation's local Markdown links, images and headings."""
import re
import sys
import unicodedata
from pathlib import Path
from urllib.parse import unquote, urlsplit
ROOT=Path(__file__).resolve().parents[1]
LINK=re.compile(r'!?\[[^\]\n]*\]\(\s*(<[^>]+>|[^\s)]+)(?:\s+"[^"]*")?\s*\)')
def without_code(text):
 return re.sub(r'^\s*(`{3,}|~{3,})[^\n]*\n.*?^\s*\1\s*$', '', text, flags=re.M|re.S)
def anchors(path):
 seen={};result=set()
 for title in re.findall(r'^ {0,3}#{1,6}\s+(.+?)\s*#*\s*$',without_code(path.read_text()),re.M):
  title=re.sub(r'!?\[([^]]+)\]\([^)]*\)',r'\1',title).replace('`','').lower()
  slug=''.join(c for c in title if c in '_- ' or not unicodedata.category(c).startswith(('P','S','C'))).replace(' ','-')
  count=seen.get(slug,0);seen[slug]=count+1;result.add(slug+(f'-{count}' if count else ''))
 result.update(re.findall(r'<(?:a|[a-z]+)\s+(?:name|id)=["\']([^"\']+)',path.read_text()))
 return result
files=[ROOT/'README.md',ROOT/'CONTRIBUTING.md',*sorted((ROOT/'docs').rglob('*.md'))]
failures=[];checked=0;external=0
for source in files:
 for match in LINK.finditer(without_code(source.read_text())):
  target=match[1].strip('<>');url=urlsplit(target)
  if url.scheme or url.netloc:external+=1;continue
  dest=(source.parent/unquote(url.path)).resolve() if url.path else source
  checked+=1
  if not dest.exists():failures.append((source,target,'missing path'));continue
  if url.fragment and dest.suffix=='.md' and unquote(url.fragment) not in anchors(dest):failures.append((source,target,'missing heading'))
for source,target,reason in failures:print(f'{source.relative_to(ROOT)}: {target}: {reason}',file=sys.stderr)
if failures:sys.exit(1)
print(f'Checked {checked} local links/images/anchors in {len(files)} documents; {external} external references retained (not fetched).')
