#!/usr/bin/env python3
"""Opt-in native macOS tray/minimum-window regression using an isolated bundle.

Requires existing macOS Accessibility/Automation/Screen Recording permissions.
Never grants permissions or changes preferences. Uses only the native-test bundle.
"""
import argparse
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
BUNDLE_ID = 'local.uueyeomega.rust.native-tests'
p = argparse.ArgumentParser()
p.add_argument('--output', type=Path, default=ROOT / 'artifacts' / ('macos-native-' + uuid.uuid4().hex))
a = p.parse_args()
if platform.system() != 'Darwin':
    p.error('Run on native macOS')
out = a.output.resolve()
if out.exists():
    p.error('Choose a fresh evidence directory')
out.mkdir(parents=True)
os.chdir(ROOT)
fixture = out / 'fixture'
checks = []
report = {'status': 'running', 'os': platform.mac_ver()[0], 'arch': platform.machine(), 'checks': checks}
restore_overflow = False
app_pid = None


def run(*command):
    return subprocess.check_output(command, text=True, timeout=30).strip()


def se(body):
    return run('osascript', '-e', f'with timeout of 10 seconds\ntell application "System Events"\n{body}\nend tell\nend timeout')


def app(body):
    return se(f'set p to first application process whose bundle identifier is "{BUNDLE_ID}"\ntell p\n{body}\nend tell')


def exists():
    return se(f'return count of (get application processes whose bundle identifier is "{BUNDLE_ID}")') != '0'


def wait(test, description):
    end = time.monotonic() + 15
    last = None
    while time.monotonic() < end:
        try:
            value = test()
            if value:
                return value
        except Exception as error:
            last = str(error)
        time.sleep(.15)
    raise AssertionError(f'Timed out: {description}; {last}')


def check(value, name):
    if not value:
        raise AssertionError(name)
    checks.append(name)


def events():
    file = fixture / 'native-events.jsonl'
    return [json.loads(line) for line in file.read_text().splitlines(keepends=True) if line.endswith('\n')] if file.exists() else []


def count(name):
    return sum(e['event'] == name for e in events())


def numbers(value):
    return [int(float(s)) for s in re.findall(r'-?\d+(?:\.\d+)?', value)]


def geometry():
    return numbers(app('return {position, size} of window 1'))


def overflow(mode):
    return json.loads(run(str(out / 'macos-menu-overflow'), mode))


def tray_rect():
    global restore_overflow
    if int(app('return count of menu bars')) < 2:
        result = overflow('show')
        restore_overflow |= result['changed']
        wait(lambda: int(app('return count of menu bars')) >= 2, 'tray visible through native overflow')
    return numbers(app('return {position, size} of menu bar item 1 of menu bar 2'))


def open_menu():
    x, y, w, h = tray_rect()
    run(str(out / 'macos-tray-input'), str(app_pid), 'secondary', str(x + w / 2), str(y + h / 2))
    labels = wait(lambda: app('return name of menu items of menu 1 of menu bar item 1 of menu bar 2'), 'real secondary tray menu')
    if 'Open UuEyeOmega' not in labels or 'Quit' not in labels:
        raise AssertionError(labels)
    return labels


def pick(label):
    app(f'click menu item "{label}" of menu 1 of menu bar item 1 of menu bar 2\nreturn ""')


def capture(name):
    info = json.loads(run(str(out / 'macos-window-probe'), str(app_pid)))
    (out / (name + '-windows.json')).write_text(json.dumps(info, indent=2))
    candidates = [w for w in info['windows'] if w['on_screen'] and w['bounds']['Width'] >= 800 and w['bounds']['Height'] >= 600]
    window = max(candidates, key=lambda w: w['bounds']['Width'] * w['bounds']['Height'])
    run('/usr/sbin/screencapture', '-x', '-o', '-l', str(window['id']), str(out / (name + '.png')))


def close_window():
    before = count('closed')
    # Native Window > Close, independent of the app's custom Cmd-W handler.
    app('set closeButton to value of attribute "AXCloseButton" of window 1\nperform action "AXPress" of closeButton\nreturn ""')
    wait(lambda: count('closed') > before, 'native Close callback')
    wait(lambda: events()[-1]['visible'] is False, 'hidden after native Close')
    check(exists(), 'process-retained-after-close')


try:
    if exists():
        raise AssertionError('Close the existing native-test app before starting a fresh run')
    env = os.environ | {'UUEYEOMEGA_NATIVE_TEST_DIR': str(fixture)}
    with (out / 'build.log').open('w') as log:
        subprocess.run(['./scripts/package-native-tests.sh'], env=env, stdout=log, stderr=log, check=True, timeout=600)
    for name in ('macos-window-probe', 'macos-tray-input', 'macos-menu-overflow'):
        subprocess.run(['swiftc', '-module-cache-path', '/tmp/uueyeomega-swift-module-cache', str(ROOT / 'scripts' / (name + '.swift')), '-o', str(out / name)], check=True, timeout=60)
    run('open', '-a', str(ROOT / 'dist/UuEyeOmega Native Tests.app'), '--stdout', str(out / 'app.log'), '--stderr', str(out / 'app.log'))
    wait(exists, 'isolated app launch')
    app_pid = int(app('return unix id'))
    report['tested_pid'] = app_pid
    wait(lambda: count('tray-host-shown') > 0, 'shared tray availability state')
    app('set frontmost to true')
    # Opt in to Rune's process-local, on-demand accessibility tree.
    app('set value of attribute "AXManualAccessibility" to true')
    wait(lambda: app('return count of (get entire contents of window 1)') != '0', 'native accessibility tree')
    # A draft demonstrates that hide/open retains current in-memory state.
    changed = app('''set allElements to (get entire contents of window 1)
repeat with e in allElements
try
if role of e is "AXTextField" and name of e is "Light name" then
set value of e to "macOS tray draft"
return "changed"
end if
end try
end repeat
return "not found"''')
    check(changed == 'changed', 'draft-entered-through-native-accessibility')
    app('set size of window 1 to {850, 620}')
    wait(lambda: geometry()[2:] == [850, 620], 'native minimum size')
    capture('minimum-size')
    # Exercise the native accessibility scroll action, not an offscreen button press.
    scroll_to_save = app('''set allElements to (get entire contents of window 1)
repeat with e in allElements
try
if role of e is "AXButton" and name of e is "Save details" then
set supportedActions to name of actions of e
if supportedActions contains "AXScrollToVisible" then
perform action "AXScrollToVisible" of e
return "scrolled"
end if
end if
end try
end repeat
return "unsupported"''')
    check(scroll_to_save == 'scrolled', 'native-scroll-to-lower-controls')
    def save_geometry():
        return numbers(app('''set allElements to (get entire contents of window 1)
repeat with e in allElements
try
if role of e is "AXButton" and name of e is "Save details" then return {position, size} of e
end try
end repeat
return {}'''))
    def lower_controls_visible():
        button = save_geometry()
        x, y, w, h = geometry()
        return len(button) == 4 and button[2] > 0 and button[3] > 0 and button[0] >= x and button[1] >= y and button[0] + button[2] <= x + w and button[1] + button[3] <= y + h
    wait(lower_controls_visible, 'Save details physically inside the minimum window')
    check(True, 'lower-controls-within-native-window-bounds')
    (out / 'save-control-geometry.json').write_text(json.dumps({'window': geometry(), 'save_button': save_geometry()}, indent=2))
    capture('minimum-size-scrolled')
    app('set size of window 1 to {700, 480}')
    check(geometry()[2:] == [850, 620], 'undersized-request-clamps-to-850x620')
    (out / 'minimum-geometry.json').write_text(json.dumps({'requested': [700, 480], 'actual_frame': geometry()}, indent=2))
    close_window()
    before = count('tray-open')
    labels = open_menu()
    (out / 'tray-menu.txt').write_text(labels + '\n')
    popup = numbers(app('return {position, size} of menu 1 of menu bar item 1 of menu bar 2'))
    run('/usr/sbin/screencapture', '-x', '-R' + ','.join(map(str, popup)), str(out / 'tray-menu.png'))
    pick('Open UuEyeOmega')
    wait(lambda: count('tray-open') > before and events()[-1]['visible'], 'tray Open callback and visible window')
    check(geometry()[2:] == [850, 620], 'tray-open-retains-window-size')
    draft = app('''set allElements to (get entire contents of window 1)
repeat with e in allElements
try
if role of e is "AXTextField" and value of e is "macOS tray draft" then return "retained"
end try
end repeat
return "missing"''')
    check(draft == 'retained', 'tray-open-retains-unsaved-draft')
    capture('reopened-minimum')
    close_window()
    before = count('tray-activate')
    x, y, w, h = tray_rect()
    run(str(out / 'macos-tray-input'), str(app_pid), 'primary', str(x + w / 2), str(y + h / 2))
    wait(lambda: count('tray-activate') > before and events()[-1]['visible'], 'primary tray click reopens')
    check(True, 'primary-tray-activation')
    # Grow again to check that compact reflow is reversible.
    app('set size of window 1 to {1180, 790}')
    wait(lambda: geometry()[2:] == [1180, 790], 'normal window size restored')
    capture('restored-size')
    close_window()
    open_menu()
    pick('Quit')
    def terminated():
        try: os.kill(app_pid, 0)
        except ProcessLookupError: return True
        return False
    wait(terminated, 'real tray Quit terminates tested PID')
    wait(lambda: not exists(), 'no remaining test-app instance')
    check(True, 'real-tray-quit-while-hidden')
    check(all(not event['network_allowed'] for event in events()), 'light-transport-always-disabled')
    report['status'] = 'passed'
except Exception as error:
    report['status'] = 'failed'
    report['error'] = str(error)
    raise
finally:
    if restore_overflow:
        try:
            report['overflow_restore'] = overflow('hide')
        except Exception as error:
            report['overflow_restore_error'] = str(error)
    (out / 'result.json').write_text(json.dumps(report, indent=2))
