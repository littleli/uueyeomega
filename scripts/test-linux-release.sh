#!/bin/sh
# Run only inside a disposable matching-architecture Linux test container.
set -eu
[ "${UUEYEOMEGA_DISPOSABLE_TEST_ENV:-}" = 1 ] || exit 1
cd "$(dirname "$0")/.."
arch=$(uname -m)
case "$arch" in x86_64) debarch=amd64;; aarch64) debarch=arm64;; *) exit 1;; esac
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["version"])')
root="dist/linux/$arch-unknown-linux-gnu"
output="${UUEYEOMEGA_RELEASE_OUTPUT:-artifacts/linux-release-safeguard/$arch}"
mkdir -p "$output"
python3 scripts/verify-linux-release.py "$root" --output "$output/integrity.json"
dpkg -i "$root/UuEyeOmega-$version-$debarch.deb"
desktop-file-validate /usr/share/applications/local.uueyeomega.rust.desktop
uueyeomega --scene demo --snap "$output/installed.png" --scale 1 --settle
[ -s "$output/installed.png" ]
set +e
timeout 8s xvfb-run -a /usr/bin/uueyeomega --scene demo > "$output/installed-x11.log" 2>&1
status=$?
set -e
[ "$status" = 124 ] || exit 1
mkdir -p /root/.config/UuEyeOmega-rust
printf '%s\n' preserve-test > /root/.config/UuEyeOmega-rust/release-sentinel
dpkg -r uueyeomega
[ -f /root/.config/UuEyeOmega-rust/release-sentinel ]
./scripts/smoke-appimage.sh "$root/UuEyeOmega-$version-$arch.AppImage" "${1:-}"
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT
tar -xzf "$root/UuEyeOmega-$version-$arch-unknown-linux-gnu.tar.gz" -C "$temporary"
"$temporary/UuEyeOmega/AppRun" --scene demo --snap "$output/portable.png" --scale 1 --settle
[ -s "$output/portable.png" ]
printf '%s\n' 'Debian install/render/X11/uninstall-preservation, AppImage and portable archive tests passed.'
printf '%s\n' '{"passed":true,"checks":["integrity","installed-render","installed-x11","uninstall-preserves-config","appimage-smoke","portable-render"]}' > "$output/result.json"
