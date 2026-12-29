#!/bin/sh
set -eu
[ "${UUEYEOMEGA_DISPOSABLE_TEST_ENV:-}" = 1 ] || exit 1
export HOME=/tmp/kde-home XDG_RUNTIME_DIR=/tmp/kde-runtime DISPLAY=:97
export XDG_MENU_PREFIX=plasma-
export XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland KDE_FULL_SESSION=true KDE_SESSION_VERSION=6
export WAYLAND_DISPLAY=wayland-kde LIBGL_ALWAYS_SOFTWARE=1 QT_QUICK_BACKEND=software LANG=C.UTF-8
export GDK_BACKEND=wayland QT_QPA_PLATFORM=wayland
artifacts=${UUEYEOMEGA_WAYLAND_ARTIFACTS:-/work/artifacts/wayland-desktops/kde6}
mkdir -p "$HOME" "$XDG_RUNTIME_DIR" "$artifacts"
chmod 700 "$XDG_RUNTIME_DIR"
printf '%s' "$DBUS_SESSION_BUS_ADDRESS" > /tmp/kde-session-bus
if ! xdotool getdisplaygeometry >/dev/null 2>&1; then
Xvfb :97 -screen 0 1600x1200x24 -ac +extension GLX +render -noreset > "$artifacts/xvfb.log" 2>&1 &
fi
until xdotool getdisplaygeometry >/dev/null 2>&1; do sleep .1; done
dbus-update-activation-environment DISPLAY WAYLAND_DISPLAY GDK_BACKEND QT_QPA_PLATFORM QT_QUICK_BACKEND QT_ACCESSIBILITY QT_LINUX_ACCESSIBILITY_ALWAYS_ON XDG_MENU_PREFIX XDG_RUNTIME_DIR XDG_CURRENT_DESKTOP XDG_SESSION_TYPE KDE_FULL_SESSION KDE_SESSION_VERSION HOME LANG
gsettings set org.gnome.desktop.interface toolkit-accessibility true
kbuildsycoca6 --noincremental > "$artifacts/service-cache.log" 2>&1
kwin_wayland --x11-display=:97 --socket=wayland-kde --width=1440 --height=1000 --no-lockscreen --no-kactivities > "$artifacts/kwin.log" 2>&1 &
tries=0
until [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]; do
 tries=$((tries+1)); [ "$tries" -lt 100 ] || { cat "$artifacts/kwin.log"; exit 1; }; sleep .1
done
exec plasmashell --no-respawn > "$artifacts/plasma.log" 2>&1
