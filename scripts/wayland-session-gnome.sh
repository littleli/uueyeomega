#!/bin/sh
set -eu
[ "${UUEYEOMEGA_DISPOSABLE_TEST_ENV:-}" = 1 ] || exit 1
export HOME=/tmp/gnome-home XDG_RUNTIME_DIR=${UUEYEOMEGA_TEST_RUNTIME:-/tmp/gnome-runtime} DISPLAY=:98
export XDG_CURRENT_DESKTOP=GNOME XDG_SESSION_TYPE=wayland GNOME_SHELL_SESSION_MODE=user
export WAYLAND_DISPLAY=wayland-gnome LIBGL_ALWAYS_SOFTWARE=1 MUTTER_DEBUG_DUMMY_MODE_SPECS=1440x1000
export GDK_BACKEND=wayland QT_QPA_PLATFORM=wayland
artifacts=${UUEYEOMEGA_WAYLAND_ARTIFACTS:-/work/artifacts/wayland-desktops/gnome}
mkdir -p "$HOME" "$XDG_RUNTIME_DIR" "$artifacts"
chmod 700 "$XDG_RUNTIME_DIR"
printf '%s' "$DBUS_SESSION_BUS_ADDRESS" > /tmp/gnome-session-bus
printf '%s' "$XDG_RUNTIME_DIR" > /tmp/gnome-session-runtime
if ! xdotool getdisplaygeometry >/dev/null 2>&1; then
  Xvfb :98 -screen 0 1600x1200x24 -ac +extension GLX +render -noreset > "$artifacts/xvfb.log" 2>&1 &
fi
until xdotool getdisplaygeometry >/dev/null 2>&1; do sleep .1; done
extension="$HOME/.local/share/gnome-shell/extensions/uueyeomega-observer@local"
mkdir -p "$extension"
cp /work/packaging/linux/tests/gnome-observer/* "$extension/"
dbus-update-activation-environment DISPLAY WAYLAND_DISPLAY GDK_BACKEND QT_QPA_PLATFORM XDG_RUNTIME_DIR XDG_CURRENT_DESKTOP XDG_SESSION_TYPE HOME
gsettings set org.gnome.desktop.interface toolkit-accessibility true
gsettings set org.gnome.desktop.interface enable-hot-corners false
gsettings set org.gnome.shell disable-user-extensions false
gsettings set org.gnome.shell enabled-extensions "['uueyeomega-observer@local']"
exec gnome-shell --nested --wayland --no-x11 --wayland-display=wayland-gnome --sm-disable > "$artifacts/shell.log" 2>&1
