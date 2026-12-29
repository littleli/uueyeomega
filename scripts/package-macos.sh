#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
profile=${1:-debug}
case "$profile" in debug) cargo build --locked -p uueyeomega-desktop ;; release) cargo build --locked --release -p uueyeomega-desktop ;; *) echo 'Use debug or release' >&2; exit 1 ;; esac
bundle="dist/UuEyeOmega.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "target/$profile/uueyeomega-desktop" "$bundle/Contents/MacOS/UuEyeOmega"
cp LICENSE "$bundle/Contents/Resources/LICENSE.txt"
cp assets/icons/icons.icns "$bundle/Contents/Resources/icons.icns"
cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>UuEyeOmega</string>
<key>CFBundleIdentifier</key><string>local.uueyeomega.rust</string>
<key>CFBundleName</key><string>UuEyeOmega</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>icons</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSLocalNetworkUsageDescription</key><string>UuEyeOmega discovers and controls your WiZ lights on this local network. No cloud service is used.</string>
</dict></plist>
PLIST
# Opt-in local diagnostics for a native stability session; omitted from ordinary builds.
python3 - <<'PYDIAG'
import os,plistlib,tomllib
from pathlib import Path
path=Path('dist/UuEyeOmega.app/Contents/Info.plist')
info=plistlib.loads(path.read_bytes())
version=tomllib.loads(Path('Cargo.toml').read_text())['workspace']['package']['version']
info['CFBundleShortVersionString']=version
info['CFBundleVersion']=version
if os.environ.get('UUEYEOMEGA_DIAGNOSTICS'):
    info['LSEnvironment']={'UUEYEOMEGA_DIAGNOSTICS':str(Path(os.environ['UUEYEOMEGA_DIAGNOSTICS']).resolve())}
path.write_bytes(plistlib.dumps(info))
PYDIAG
codesign --force --deep --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
printf '%s\n' "$bundle"
