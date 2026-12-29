#!/bin/sh
# Private desktop session in a disposable container, using only the offline fixture.
set -eu
[ "${UUEYEOMEGA_DISPOSABLE_TEST_ENV:-}" = 1 ] || { echo 'Disposable test environment required' >&2; exit 1; }
artifacts=${UUEYEOMEGA_DESKTOP_ARTIFACTS:-/work/artifacts/linux-desktop}
mkdir -p "$HOME" "$XDG_RUNTIME_DIR" "$artifacts"
chmod 700 "$XDG_RUNTIME_DIR"
printf '%s' "$DBUS_SESSION_BUS_ADDRESS" > /tmp/uueyeomega-session-bus
Xvfb "$DISPLAY" -screen 0 1600x1200x24 -ac > "$artifacts/xvfb.log" 2>&1 &
tries=0
until xdotool getdisplaygeometry >/dev/null 2>&1; do
  tries=$((tries+1)); [ "$tries" -lt 100 ] || exit 1
  sleep .1
done
xfwm4 --compositor=off > "$artifacts/xfwm.log" 2>&1 &
config="$HOME/.config/xfce4/xfconf/xfce-perchannel-xml"
mkdir -p "$config"
cp /work/packaging/linux/tests/xfce4-panel.xml "$config/xfce4-panel.xml"
# D-Bus-activated GTK portals must share this display and runtime directory.
dbus-update-activation-environment DISPLAY XDG_RUNTIME_DIR XDG_CURRENT_DESKTOP XDG_SESSION_TYPE HOME
gsettings set org.gnome.desktop.interface toolkit-accessibility true
xfce4-panel --disable-wm-check > "$artifacts/panel.log" 2>&1 &
weston --backend=x11-backend.so --use-pixman --width=1440 --height=1000 --socket=wayland-test --idle-time=0 > "$artifacts/weston.log" 2>&1 &
exec sleep infinity
