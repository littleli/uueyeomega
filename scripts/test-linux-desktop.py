#!/usr/bin/env python3
"""Real XFCE/Weston + GTK portal tests. Run only inside the disposable desktop image."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import time

import dbus
import pyatspi

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('mode', choices=['x11', 'wayland', 'lifecycle'])
parser.add_argument('--output', type=Path)
parser.add_argument('--app-name', help='Accessibility application name, if different from the launcher filename')
parser.add_argument('--binary', default='/work/target/release/uueyeomega-desktop')
args = parser.parse_args()
APP = args.app_name or Path(args.binary).name
assert os.environ.get('UUEYEOMEGA_DISPOSABLE_TEST_ENV') == '1', 'Use the disposable Linux desktop test container'
os.environ['DBUS_SESSION_BUS_ADDRESS'] = Path('/tmp/uueyeomega-session-bus').read_text()
bus = dbus.SessionBus()
out = args.output or ROOT / 'artifacts/linux-desktop' / (args.mode + '-verified')
out.mkdir(parents=True, exist_ok=True)
assert not (out / 'native-events.jsonl').exists(), 'Use a fresh evidence directory for every run'


def run(*command):
    return subprocess.check_output(command, text=True).strip()


def wait(test, description, seconds=15):
    deadline = time.monotonic() + seconds
    last = None
    while time.monotonic() < deadline:
        try:
            value = test()
            if value:
                return value
        except (dbus.DBusException, RuntimeError) as e:
            last = e
        time.sleep(.15)
    raise AssertionError(f'Timed out: {description}; {last}')


def walk(node):
    yield node
    for child in node:
        yield from walk(child)


def node(app_name, name=None, role=None):
    for app in pyatspi.Registry.getDesktop(0):
        if app.name != app_name:
            continue
        for n in walk(app):
            if (name is None or n.name == name) and (role is None or n.getRoleName() == role):
                if n.getState().contains(pyatspi.STATE_SHOWING):
                    return n


def press(app, name):
    n = wait(lambda: node(app, name), f'{app}: {name}')
    assert n.queryAction().doAction(0), f'Could not activate {name}'
    time.sleep(.3)


def screenshot(name):
    run('import', '-window', 'root', str(out / (name + '.png')))


def events():
    paths = sorted(out.glob('launch-*/native-events.jsonl')) if args.mode == 'lifecycle' else [out / 'native-events.jsonl']
    # The diagnostic worker can be in the middle of appending the last line.
    return [json.loads(line) for path in paths if path.exists() for line in path.read_text().splitlines(keepends=True) if line.endswith('\n')]


def saw(name):
    return any(e['event'] == name for e in events())


def item():
    obj = bus.get_object('org.kde.StatusNotifierWatcher', '/StatusNotifierWatcher')
    values = obj.Get('org.kde.StatusNotifierWatcher', 'RegisteredStatusNotifierItems', dbus_interface='org.freedesktop.DBus.Properties')
    return next((str(v).split('/')[0] for v in values if 'UuEyeOmega' == str(bus.get_object(str(v).split('/')[0], '/StatusNotifierItem').Get('org.kde.StatusNotifierItem', 'Title', dbus_interface='org.freedesktop.DBus.Properties'))), None)


def menu_action(label):
    dest = wait(item, 'registered application tray item')
    menu = bus.get_object(dest, '/MenuBar')
    _, layout = menu.GetLayout(dbus.Int32(0), dbus.Int32(-1), dbus.Array([], signature='s'), dbus_interface='com.canonical.dbusmenu')
    child = next(c for c in layout[2] if c[1].get('label') == label)
    menu.Event(dbus.Int32(child[0]), 'clicked', dbus.Int32(0, variant_level=1), dbus.UInt32(0), dbus_interface='com.canonical.dbusmenu')


def portal():
    return node('xdg-desktop-portal-gtk', 'Import UuEyeOmega metadata', role='file chooser') or node('xdg-desktop-portal-gtk', 'Export UuEyeOmega metadata', role='file chooser')


def choose_path(path, save):
    dialog = wait(portal, 'real GTK FileChooser')
    if not save:
        # GTK's Location entry; enter text through its actual accessibility API to
        # avoid keyboard-layout/timing artefacts with spaces and non-ASCII names.
        dialog.queryComponent().grabFocus()
        run('xdotool', 'key', '--clearmodifiers', 'ctrl+l')
        time.sleep(.3)
    fields = [n for n in walk(dialog) if n.getRoleName() == 'text' and n.getState().contains(pyatspi.STATE_SHOWING) and n.getState().contains(pyatspi.STATE_EDITABLE)]
    assert fields, 'No editable filename/location field'
    field = fields[0]
    assert field.queryEditableText().setTextContents(str(path))
    time.sleep(.8)
    screenshot('chosen-filename-' + ('save' if save else 'open'))
    press('xdg-desktop-portal-gtk', 'Save' if save else 'Select')
    wait(lambda: not portal(), 'file chooser dismissed')


# Each phase needs its portal backend in the same display protocol as its app.
# Kill only services on this disposable private session bus, then update D-Bus's
# activation environment before the real portal is activated again by the app.
for service in ['org.freedesktop.portal.Desktop', 'org.freedesktop.impl.portal.desktop.gtk']:
    try:
        pid = bus.get_object('org.freedesktop.DBus', '/org/freedesktop/DBus').GetConnectionUnixProcessID(service, dbus_interface='org.freedesktop.DBus')
        os.kill(int(pid), signal.SIGTERM)
        wait(lambda: not bus.name_has_owner(service), service + ' stopped')
    except dbus.DBusException:
        pass
display_mode = 'wayland' if args.mode == 'wayland' else 'x11'
run('dbus-update-activation-environment', 'GDK_BACKEND=' + display_mode, 'XDG_SESSION_TYPE=' + display_mode, 'WAYLAND_DISPLAY=wayland-test')

def lifecycle():
    app = None
    env = os.environ.copy()
    env['UUEYEOMEGA_NATIVE_TEST_DIR'] = str(out)
    env.pop('WAYLAND_DISPLAY', None)
    log = (out / 'app.log').open('w')
    launches = 0
    def start():
        nonlocal launches
        env['UUEYEOMEGA_NATIVE_TEST_DIR'] = str(out / f'launch-{launches}')
        launches += 1
        count = sum(e['event'] == 'started' for e in events())
        process = subprocess.Popen([args.binary], env=env, stdout=log, stderr=log)
        wait(lambda: sum(e['event'] == 'started' for e in events()) > count, 'fresh app started')
        return process
    def close():
        count = sum(e['event'] == 'closed' for e in events())
        window = run('xdotool', 'search', '--name', '^UuEyeOmega Native Tests$').splitlines()[0]
        run('xdotool', 'windowactivate', '--sync', window)
        run('xdotool', 'key', '--clearmodifiers', 'ctrl+w')
        run('xdotool', 'keyup', 'Control_L', 'Control_R')
        # For a fast no-host exit the diagnostic thread may lose its final event;
        # the caller verifies successful process termination independently.
        wait(lambda: (app.poll() is not None) or sum(e['event'] == 'closed' for e in events()) > count, 'window closed')
    try:
        app = start()
        wait(lambda: saw('tray-host-shown'), 'tray present initially')
        close()
        assert app.poll() is None
        assert not events()[-1]['visible']
        run('xfce4-panel', '--quit')
        wait(lambda: saw('tray-host-missing') and events()[-1]['visible'], 'hidden app restored after tray host disappears')
        assert not events()[-1]['tray_available']
        screenshot('host-lost-window-restored')
        close()
        assert app.wait(timeout=10) == 0
        # Fresh startup with a bus but no watcher must also quit normally on close.
        app = start()
        wait(lambda: not events()[-1]['tray_available'], 'no-host startup')
        close()
        assert app.wait(timeout=10) == 0
        # A host started later must be detected and restore close-to-tray behavior.
        app = start()
        panel_log = (out / 'restarted-panel.log').open('w')
        subprocess.Popen(['xfce4-panel', '--disable-wm-check'], stdout=panel_log, stderr=panel_log)
        wait(lambda: events()[-1]['tray_available'], 'late tray host detected')
        close()
        assert app.poll() is None
        menu_action('Quit')
        assert app.wait(timeout=10) == 0
        assert all(not e['network_allowed'] for e in events())
        (out / 'result.json').write_text(json.dumps({'mode': 'lifecycle', 'passed': True, 'checks': ['host-loss-restores-window', 'no-host-close-quits', 'no-host-startup-close-quits', 'late-host-registration', 'late-host-close-to-tray', 'quit-while-hidden', 'offline-network-gate']}, indent=2))
        print('Tray host loss, absence and late registration tests passed')
    finally:
        if app and app.poll() is None:
            app.terminate()
            app.wait(timeout=5)


if args.mode == 'lifecycle':
    lifecycle()
    raise SystemExit(0)

app = None
try:
    env = os.environ.copy()
    env['UUEYEOMEGA_NATIVE_TEST_DIR'] = str(out)
    if args.mode == 'wayland':
        env['WAYLAND_DISPLAY'] = 'wayland-test'
        env['GDK_BACKEND'] = 'wayland'
        env['XDG_SESSION_TYPE'] = 'wayland'
        env.pop('DISPLAY', None)  # Cannot silently use X11 or XWayland.
        # Capture native protocol evidence without changing application behavior.
        env['WAYLAND_DEBUG'] = 'client'
    log = (out / 'app.log').open('w')
    app = subprocess.Popen([args.binary], env=env, stdout=log, stderr=log)
    wait(lambda: saw('tray-host-shown'), 'tray host availability')
    wait(lambda: node(APP, 'Library & connection'), 'native UI accessibility tree')
    screenshot('started')
    press(APP, 'Library & connection')
    wait(lambda: node(APP, 'Export metadata'), 'settings view')
    screenshot('settings')

    # Cancellation must not create metadata or leave a pending UI operation.
    press(APP, 'Import metadata')
    wait(portal, 'import dialog')
    screenshot('import-dialog')
    press('xdg-desktop-portal-gtk', 'Cancel')
    wait(lambda: saw('import-dialog-cancelled'), 'cancel callback')
    assert not (out / 'library.json').exists()

    # Import from a filename requiring URI decoding, then export and compare data.
    incoming = out / 'rooms & names ž.json'
    library = {'version': 1, 'lights': {'00:00:00:00:00:00': {'name': 'Linux desk ž', 'room': 'Linux room'}}}
    incoming.write_text(json.dumps(library), encoding='utf-8')
    press(APP, 'Import metadata')
    choose_path(incoming, False)
    wait(lambda: (out / 'library.json').exists(), 'persisted import')
    assert json.loads((out / 'library.json').read_text())['lights'] == library['lights']
    press(APP, 'Export metadata')
    wait(portal, 'export dialog')
    screenshot('export-dialog')
    exported = out / 'exported rooms & names ž.json'
    choose_path(exported, True)
    wait(exported.exists, 'exported JSON')
    assert json.loads(exported.read_text())['lights'] == library['lights']
    assert app.poll() is None

    # Close via a real keyboard event; on Wayland the outer Weston X11 window
    # forwards that input to the native Wayland client, with DISPLAY unset there.
    window = run('xdotool', 'search', '--name', '^UuEyeOmega Native Tests$').splitlines()[0] if args.mode == 'x11' else run('xdotool', 'search', '--class', 'weston').splitlines()[0]
    run('xdotool', 'windowactivate', '--sync', window)
    if args.mode == 'wayland':
        # Enter the nested compositor with real pointer input before keyboard input.
        run('xdotool', 'mousemove', '--window', window, '900', '650', 'click', '1')
    time.sleep(.3)
    run('xdotool', 'key', '--clearmodifiers', 'ctrl+w')
    run('xdotool', 'keyup', 'Control_L', 'Control_R')
    wait(lambda: saw('closed'), 'native close callback')
    assert app.poll() is None, 'Closing with an available tray must keep the app alive'
    assert not events()[-1]['visible']
    # Use the real GTK tray popup and pointer, as a user would.
    run('xdotool', 'mousemove', '12', '16', 'click', '3')
    time.sleep(.4)
    screenshot('tray-menu')
    run('xdotool', 'mousemove', '80', '50', 'click', '1')
    wait(lambda: saw('tray-open'), 'tray menu Open callback')
    wait(lambda: events()[-1]['visible'], 'window restored from tray')
    screenshot('reopened')
    menu_action('Quit')
    assert app.wait(timeout=10) == 0
    assert all(not e['network_allowed'] for e in events())
    if args.mode == 'wayland':
        protocol = (out / 'app.log').read_text()
        assert 'xdg_wm_base' in protocol and 'wl_surface' in protocol
        assert 'set_app_id(\"local.uueyeomega.rust\")' in protocol
    (out / 'result.json').write_text(json.dumps({'mode': args.mode, 'passed': True, 'checks': ['native-startup', 'tray-registration', 'close-to-tray', 'pointer-tray-open', 'portal-import-cancel', 'portal-import-unicode-path', 'portal-export-roundtrip', 'tray-open', 'tray-quit', 'offline-network-gate']}, indent=2))
    print(f'{args.mode}: native desktop, tray and GTK portal checks passed')
except Exception:
    screenshot('failure')
    dialog = portal()
    if dialog:
        for n in walk(dialog):
            if n.getRoleName() in ('text', 'push button', 'label'):
                try: value = n.queryText().getText(0, -1)
                except NotImplementedError: value = ''
                print(repr(n.name), n.getRoleName(), repr(value), flush=True)
    raise
finally:
    if app and app.poll() is None:
        app.terminate()
        try:
            app.wait(timeout=5)
        except subprocess.TimeoutExpired:
            app.kill()
