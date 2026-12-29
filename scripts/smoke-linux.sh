#!/bin/sh
# Run only in a disposable Debian container/VM; installs the candidate package there.
set -eu
[ "${UUEYEOMEGA_DISPOSABLE_TEST_ENV:-}" = 1 ] || { echo 'Set UUEYEOMEGA_DISPOSABLE_TEST_ENV=1 only in a disposable test environment.' >&2; exit 1; }
cd "$(dirname "$0")/.."
package=${1:?Pass candidate .deb path}
apt-get update
apt-get install -y --no-install-recommends "$package" desktop-file-utils xvfb xauth
mkdir -p artifacts/packaging
# Offline headless scene cannot send bulb requests.
uueyeomega --scene demo --snap artifacts/packaging/linux-installed.png --scale 1 --settle
[ -s artifacts/packaging/linux-installed.png ]
desktop-file-validate /usr/share/applications/local.uueyeomega.rust.desktop
# Exercise the installed native X11 host too, without a real display or LAN traffic.
set +e
timeout 8s xvfb-run -a /usr/bin/uueyeomega --scene demo > artifacts/packaging/linux-x11.log 2>&1
status=$?
set -e
[ "$status" = 124 ] || { cat artifacts/packaging/linux-x11.log; echo "Native X11 host exited early ($status)" >&2; exit 1; }
# User config must not be deleted on package removal.
mkdir -p /root/.config/UuEyeOmega-rust
printf '%s\n' 'preserve-test' > /root/.config/UuEyeOmega-rust/package-smoke-sentinel
apt-get remove -y uueyeomega
[ -f /root/.config/UuEyeOmega-rust/package-smoke-sentinel ]
printf '%s\n' 'Installed render, virtual X11 startup, desktop validation and uninstall preservation passed.'
