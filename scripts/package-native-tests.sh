#!/bin/sh
# Build an isolated, offline native integration app. Never points at user metadata.
set -eu
cd "$(dirname "$0")/.."
./scripts/package-macos.sh
python3 - <<'PY'
from pathlib import Path
import os, shutil, plistlib
source=Path('dist/UuEyeOmega.app')
dest=Path('dist/UuEyeOmega Native Tests.app')
shutil.copytree(source,dest,dirs_exist_ok=True)
plist=dest/'Contents/Info.plist'
info=plistlib.loads(plist.read_bytes())
fixture=Path(os.environ.get('UUEYEOMEGA_NATIVE_TEST_DIR','artifacts/native-tests')).resolve()
info.update(CFBundleIdentifier='local.uueyeomega.rust.native-tests',CFBundleName='UuEyeOmega Native Tests',LSEnvironment={'UUEYEOMEGA_NATIVE_TEST_DIR':str(fixture)})
plist.write_bytes(plistlib.dumps(info))
PY
codesign --force --deep --sign - 'dist/UuEyeOmega Native Tests.app'
codesign --verify --deep --strict 'dist/UuEyeOmega Native Tests.app'
