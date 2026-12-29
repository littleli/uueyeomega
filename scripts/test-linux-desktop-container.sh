#!/bin/sh
# Build, install and test in a disposable desktop; leaves only artifacts and caches.
set -eu
cd "$(dirname "$0")/.."
engine=${CONTAINER_ENGINE:-podman}
engine_call() {
  if [ "$engine" = podman ] && [ -n "${PODMAN_CONNECTION:-}" ]; then
    "$engine" --connection "$PODMAN_CONNECTION" "$@"
  else
    "$engine" "$@"
  fi
}
name="uueyeomega-desktop-test-$$"
relative="artifacts/linux-desktop/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"
artifacts="/work/$relative"
mkdir -p "$relative"
engine_call build -f packaging/linux/Containerfile -t uueyeomega-linux-builder .
engine_call build --build-arg BUILDER_IMAGE=uueyeomega-linux-builder:latest -f packaging/linux/Containerfile.desktop-tests -t uueyeomega-linux-desktop-tests .
started=0
cleanup() {
  if [ "$started" = 1 ]; then
    engine_call logs "$name" > "$relative/session.log" 2>&1 || true
    # Fixture-only metadata uses private permissions in the app. Make the isolated
    # evidence readable by artifact uploaders outside a root-owned Docker container.
    engine_call exec "$name" chmod -R a+rX "$artifacts" >/dev/null 2>&1 || true
    engine_call rm -f "$name" >/dev/null
  fi
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
engine_call run -d --name "$name" -e UUEYEOMEGA_DISPOSABLE_TEST_ENV=1 -e "UUEYEOMEGA_DESKTOP_ARTIFACTS=$artifacts" -v "$PWD:/work" -v uueyeomega-cargo:/cargo -v uueyeomega-linux-target:/work/target uueyeomega-linux-desktop-tests >/dev/null
started=1
engine_call exec "$name" sh -c 'CARGO_HOME=/cargo CARGO_BUILD_JOBS=4 cargo build --locked --release -p uueyeomega-desktop && python3 scripts/package-linux.py && dpkg -i dist/linux/$(uname -m)-unknown-linux-gnu/*.deb' > "$relative/build-install.log" 2>&1
for mode in x11 wayland lifecycle; do
  engine_call exec "$name" sh -c 'export DBUS_SESSION_BUS_ADDRESS=$(cat /tmp/uueyeomega-session-bus); exec python3 scripts/test-linux-desktop.py "$1" --binary /usr/bin/uueyeomega --output "$2"' sh "$mode" "$artifacts/$mode" > "$relative/$mode-test.log" 2>&1
done
for mode in x11 wayland; do
  engine_call exec "$name" sh -c 'export DBUS_SESSION_BUS_ADDRESS=$(cat /tmp/uueyeomega-session-bus); export APPIMAGE_EXTRACT_AND_RUN=1; image=$(find dist/linux -name "*$(uname -m).AppImage" -print -quit); [ -n "$image" ]; exec python3 scripts/test-linux-desktop.py "$1" --binary "/work/$image" --app-name uueyeomega --output "$2"' sh "$mode" "$artifacts/appimage-$mode" > "$relative/appimage-$mode-test.log" 2>&1
done
printf 'Desktop integration passed: %s\n' "$relative"
