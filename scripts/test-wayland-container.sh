#!/bin/sh
# Private native GNOME/KDE Wayland desktops; no host configuration or bulb access.
set -eu
cd "$(dirname "$0")/.."
engine=${CONTAINER_ENGINE:-podman}
e() {
 if [ "$engine" = podman ] && [ -n "${PODMAN_CONNECTION:-}" ]; then
  "$engine" --connection "$PODMAN_CONNECTION" "$@"
 else "$engine" "$@"; fi
}
relative="artifacts/wayland-desktops/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"
mkdir -p "$relative"
containers=""
cleanup() {
 for name in $containers; do
  e logs "$name" > "$relative/$name-session.log" 2>&1 || true
  e exec "$name" chmod -R a+rX "/work/$relative" >/dev/null 2>&1 || true
  e rm -f "$name" >/dev/null || true
 done
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
if [ "${UUEYEOMEGA_SKIP_TEST_IMAGE_BUILD:-0}" != 1 ]; then
 e build -f packaging/linux/Containerfile -t uueyeomega-linux-builder . > "$relative/builder.log" 2>&1
 e build --build-arg BUILDER_IMAGE=uueyeomega-linux-builder:latest -f packaging/linux/Containerfile.desktop-tests -t uueyeomega-linux-desktop-tests . > "$relative/desktop-image.log" 2>&1
 e build --build-arg DESKTOP_IMAGE=uueyeomega-linux-desktop-tests:latest -f packaging/linux/Containerfile.wayland-desktops -t uueyeomega-wayland-desktops . > "$relative/gnome-image.log" 2>&1
 e build -f packaging/linux/Containerfile.kde6-tests -t uueyeomega-kde6-tests . > "$relative/kde6-image.log" 2>&1
fi
if [ -z "${UUEYEOMEGA_TEST_BINARY:-}" ]; then
e run --rm -v "$PWD:/work" -v uueyeomega-cargo:/cargo -v uueyeomega-linux-target:/work/target --entrypoint sh uueyeomega-linux-builder -c 'set -eu; export RUSTUP_TOOLCHAIN=$(rustup default | cut -d" " -f1); CARGO_BUILD_JOBS=4 cargo build --locked --release -p uueyeomega-desktop; mkdir -p dist/build-input/wayland; cp target/release/uueyeomega-desktop dist/build-input/wayland/uueyeomega' > "$relative/build.log" 2>&1
fi
for desktop in ${UUEYEOMEGA_WAYLAND_DESKTOPS:-gnome kde6}; do
 case "$desktop" in gnome|kde6|kde5) ;; *) echo "Unsupported desktop: $desktop" >&2; exit 1;; esac
 session=$desktop; [ "$desktop" != kde5 ] || session=kde
 name="uueyeomega-$desktop-test-$$";containers="$containers $name"
 dest="/work/$relative/$desktop"
 mkdir -p "$relative/$desktop"
 image=uueyeomega-wayland-desktops;[ "$desktop" != kde6 ] || image=uueyeomega-kde6-tests
 e run -d --name "$name" --network none -e UUEYEOMEGA_DISPOSABLE_TEST_ENV=1 -e APPIMAGE_EXTRACT_AND_RUN=1 -e "UUEYEOMEGA_WAYLAND_ARTIFACTS=$dest" -e "UUEYEOMEGA_KWIN_SNAPSHOT_DIR=$dest/snapshots" -v "$PWD:/work" "$image" sleep infinity >/dev/null
 if [ -n "${UUEYEOMEGA_TEST_DEB:-}" ]; then
  e exec "$name" dpkg -i "$UUEYEOMEGA_TEST_DEB" > "$relative/$desktop/install.log" 2>&1
 fi
 e exec "$name" sh -c 'mkdir -p /run/dbus; dbus-uuidgen --ensure=/etc/machine-id; dbus-daemon --system --fork; /lib/systemd/systemd-logind >/tmp/test-logind.log 2>&1 &'
 e exec -d "$name" sh -c 'exec dbus-run-session -- sh "$1" > "$2/session.log" 2>&1' sh "/work/scripts/wayland-session-$session.sh" "$dest"
 # Wait for the session bus and compositor using native introspection.
 e exec "$name" sh -c '
  tries=0
  while :; do
   if [ -f "/tmp/$1-session-bus" ]; then
    export DBUS_SESSION_BUS_ADDRESS=$(cat "/tmp/$1-session-bus")
    if gdbus introspect --session --dest "$2" --object-path "$3" >/dev/null 2>&1; then break; fi
   fi
   tries=$((tries+1)); [ "$tries" -lt 150 ] || exit 1; sleep .2
  done' sh "$( [ "$desktop" = gnome ] && echo gnome || echo kde )" "$( [ "$desktop" = gnome ] && echo org.gnome.Shell || echo org.kde.KWin )" "$( [ "$desktop" = gnome ] && echo /local/UuEyeOmega/Validation || echo /Scripting )"
 e exec "$name" sh -c 'dpkg-query -W gnome-shell mutter-common kwin-wayland plasma-workspace xdg-desktop-portal xdg-desktop-portal-gnome xdg-desktop-portal-kde libqt6gui6 libqt5gui5 2>/dev/null || true' > "$relative/$desktop/versions.txt"
 binary=${UUEYEOMEGA_TEST_BINARY:-/work/dist/build-input/wayland/uueyeomega}
 if [ "$desktop" = gnome ]; then
  e exec "$name" python3 /work/scripts/test-wayland-integration.py gnome --binary "$binary" --output "$dest/dialogs" > "$relative/gnome/dialogs-test.log" 2>&1
  e exec "$name" python3 /work/scripts/test-wayland-integration.py gnome --binary "$binary" --tray --tray-only --output "$dest/tray" > "$relative/gnome/tray-test.log" 2>&1
 else
  version=6; [ "$desktop" != kde5 ] || version=5
  e exec "$name" sh -c 'export HOME=/tmp/kde-home DBUS_SESSION_BUS_ADDRESS=$(cat /tmp/kde-session-bus); if command -v gsettings >/dev/null; then gsettings set org.gnome.desktop.interface toolkit-accessibility true; fi'
  e exec "$name" sh -c 'export DBUS_SESSION_BUS_ADDRESS=$(cat /tmp/kde-session-bus); gdbus call --session --dest "org.kde.kded$1" --object-path /kded --method "org.kde.kded$1.loadModule" statusnotifierwatcher' sh "$version"
  e exec -d "$name" sh -c 'exec python3 /work/scripts/kwin-validation-collector.py > "$1/collector.log" 2>&1' sh "$dest"
  if [ "$desktop" = kde5 ]; then
   e exec "$name" python3 /work/scripts/test-wayland-integration.py kde --application-modality --binary "$binary" --tray --output "$dest/integration" > "$relative/$desktop/test.log" 2>&1
  else
   e exec "$name" python3 /work/scripts/test-wayland-integration.py kde --kde-version 6 --binary "$binary" --tray --output "$dest/integration" > "$relative/$desktop/test.log" 2>&1
  fi
 fi
done
printf 'Wayland validation passed: %s\n' "$relative"
