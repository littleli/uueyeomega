#!/bin/sh
# Offline artifact test; requires Python, desktop-file-utils and Xvfb/xauth on Linux.
set -eu
cd "$(dirname "$0")/.."
image=$(realpath "${1:?Pass candidate AppImage}")
architecture=$(uname -m)
output="$(pwd)/artifacts/appimage/$architecture"
mkdir -p "$output"
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
appdir="$temporary/squashfs-root"
if [ "${2:-}" = --payload-only ]; then
  # Some binfmt registrations reject the AppImage AI marker under emulation.
  # Inspect/extract its filesystem and execute the unchanged application payload.
  offset=$(python3 - "$image" <<'PYOFFSET'
import struct,sys
with open(sys.argv[1],'rb') as f:
 header=f.read(64)
 assert header[:6]==b'\x7fELF\x02\x01' and header[8:11]==b'AI\x02'
 section_offset=struct.unpack_from('<Q',header,40)[0]
 section_size,section_count=struct.unpack_from('<HH',header,58)
 offset=section_offset+section_size*section_count
 f.seek(offset);assert f.read(4)==b'hsqs'
 print(offset)
PYOFFSET
)
  unsquashfs -quiet -no-progress -o "$offset" -d "$appdir" "$image" >/dev/null
else
  (cd "$temporary" && "$image" --appimage-extract >/dev/null)
fi
desktop-file-validate "$appdir/local.uueyeomega.rust.desktop"
python3 - "$appdir" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[1])
assert (root/'AppRun').stat().st_mode & 0o111
assert (root/'.DirIcon').resolve().is_file()
assert all(path.resolve().is_relative_to(root.resolve()) for path in root.rglob('*') if path.is_symlink())
assert (root/'usr/share/X11/xkb/rules/evdev').is_file()
libs=json.loads((root/'usr/share/doc/uueyeomega/bundled-licenses/libraries.json').read_text())
assert {'libxcb.so.1','libwayland-client.so.0','libxkbcommon.so.0','libxkbcommon-x11.so.0'} <= libs.keys()
assert not (root/'usr/lib/libc.so.6').exists()
assert not list((root/'usr/lib').glob('ld-linux*'))
for name,info in libs.items():
 assert (root/'usr/lib'/name).is_file()
 assert (root/'usr/share/doc/uueyeomega/bundled-licenses'/(info['package']+'.copyright')).is_file()
print('AppDir, icon, desktop entry, keyboard data and bundled library notices verified')
PY
# Use the actual runtime's extract-and-run mode without installing or mounting it.
if [ "${2:-}" = --payload-only ]; then
  "$appdir/AppRun" --scene demo --snap "$output/render.png" --scale 1 --settle
  launcher="$appdir/AppRun"
else
  "$image" --appimage-extract-and-run --scene demo --snap "$output/render.png" --scale 1 --settle
  launcher="$image"
fi
[ -s "$output/render.png" ]
set +e
timeout 8s xvfb-run -a env APPIMAGE_EXTRACT_AND_RUN=1 "$launcher" --scene demo > "$output/x11.log" 2>&1
status=$?
set -e
[ "$status" = 124 ] || { cat "$output/x11.log"; echo "AppImage X11 startup failed ($status)" >&2; exit 1; }
printf 'AppImage extraction, offline render and X11 startup passed (no FUSE; mode=%s).\n' "${2:-runtime}"
