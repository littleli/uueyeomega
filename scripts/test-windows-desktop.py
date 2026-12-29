#!/usr/bin/env python3
"""Prepared native Windows UIA suite; requires an unlocked Explorer desktop.

Uses the installed EXE and real tray/common file dialogs. No virtual Rune dialogs,
synthetic tray callback messages, or live light transport are used.
"""
import argparse
import ctypes
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import traceback

parser = argparse.ArgumentParser()
parser.add_argument('--exe', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
args = parser.parse_args()
if sys.platform != 'win32':
    parser.error('Native Windows and an interactive Explorer desktop are required')

from PIL import ImageGrab
from pywinauto import Desktop
from ctypes import wintypes

user32 = ctypes.WinDLL('user32', use_last_error=True)
user32.FindWindowW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR]
user32.FindWindowW.restype = wintypes.HWND

exe = args.exe.resolve(strict=True)
out = args.output.resolve()
if out.exists():
    raise SystemExit('Use a new evidence directory; existing evidence will not be overwritten')
out.mkdir(parents=True)
fixture = out / 'fixture'
ui = Desktop(backend='uia')
checks = []
app = None
report = {'status': 'running', 'platform': sys.platform, 'exe': str(exe), 'checks': checks}


def wait(test, description, seconds=20):
    deadline = time.monotonic() + seconds
    last = None
    while time.monotonic() < deadline:
        try:
            value = test()
            if value:
                return value
        except Exception as error:
            last = repr(error)
        time.sleep(.15)
    raise AssertionError(f'Timed out: {description}; last error: {last}')


def check(value, name):
    if not value:
        raise AssertionError(name)
    checks.append(name)


def screenshot(name):
    ImageGrab.grab(all_screens=True).save(out / (name + '.png'))


def events():
    file = fixture / 'native-events.jsonl'
    if not file.exists():
        return []
    return [json.loads(line) for line in file.read_text(encoding='utf-8').splitlines(keepends=True) if line.endswith('\n')]


def count(event):
    return sum(row['event'] == event for row in events())


def main_window():
    return ui.window(process=app.pid, title='UuEyeOmega Native Tests').wrapper_object()


def find(name, control_type=None, parent=None):
    root = parent or main_window()
    for element in root.descendants():
        if (element.element_info.name == name and
                (control_type is None or element.element_info.control_type == control_type) and
                element.is_visible()):
            return element
    return None


def click(name, control_type=None, parent=None):
    element = wait(lambda: find(name, control_type, parent), name)
    element.click_input()
    time.sleep(.2)


def start():
    global app
    prior = count('started')
    env = os.environ.copy()
    env['UUEYEOMEGA_NATIVE_TEST_DIR'] = str(fixture)
    with (out / 'app.log').open('ab') as log:
        app = subprocess.Popen([str(exe)], env=env, stdout=log, stderr=log)
    wait(lambda: count('started') > prior, 'isolated app startup')
    wait(lambda: main_window().is_visible(), 'native application window')
    wait(lambda: events()[-1]['tray_available'], 'registered Windows tray icon')
    main_window().set_focus()


def tray_icon():
    roots = [root for root in ui.windows() if root.class_name() in (
        'Shell_TrayWnd', 'Shell_SecondaryTrayWnd', 'NotifyIconOverflowWindow',
        'TopLevelWindowForOverflowXamlIsland')]
    for root in roots:
        for element in root.descendants():
            if ('UuEyeOmega' in element.element_info.name and element.is_visible()
                    and element.element_info.control_type in ('Button', 'ListItem', 'Custom')):
                return element
    return None


def open_tray_menu():
    icon = tray_icon()
    if icon is None:
        taskbar = ui.window(class_name='Shell_TrayWnd').wrapper_object()
        for element in taskbar.descendants(control_type='Button'):
            if (element.element_info.automation_id in ('ChevronButton', 'NotifyIconOverflowButton')
                    or 'hidden icons' in element.window_text().lower()):
                element.click_input()
                break
        icon = wait(tray_icon, 'app icon in Explorer tray or overflow')
    icon.click_input(button='right')
    return wait(lambda: ui.window(process=app.pid, class_name='#32768').wrapper_object(), 'real native tray popup')


def tray_action(name):
    menu = open_tray_menu()
    screenshot('tray-menu-' + name.split()[0].lower())
    item = wait(lambda: find(name, 'MenuItem', menu), 'tray menu item ' + name)
    item.click_input()


def dialog(title):
    return ui.window(process=app.pid, title=title, class_name='#32770').wrapper_object()


def picker_path(title, path, save=False):
    picker = wait(lambda: dialog(title), title)
    picker.set_focus()
    edits = picker.descendants(control_type='Edit')
    filename = next((e for e in edits if e.is_visible() and
                     ('file name' in e.element_info.name.lower() or
                      e.element_info.automation_id in ('1001', '1148'))), None)
    if filename is None:
        raise AssertionError('Cannot identify native common-dialog File name field; inspect UIA tree')
    filename.set_edit_text(str(path))
    screenshot('save-dialog' if save else 'open-dialog')
    button = next(e for e in picker.descendants(control_type='Button') if e.element_info.automation_id == '1')
    wait(button.is_enabled, 'native file dialog confirmation enabled')
    button.click_input()
    wait(lambda: not ui.window(handle=picker.handle).exists(), 'file dialog dismissed')


def load_json(path):
    return json.loads(path.read_text(encoding='utf-8'))


try:
    # Fail rather than report GUI success from a service, locked session or Wine.
    if not user32.FindWindowW('Shell_TrayWnd', None):
        raise AssertionError('An unlocked Explorer desktop is required')
    start()
    screenshot('started')
    click('Library & connection', 'Button')
    click('Import metadata', 'Button')
    picker = wait(lambda: dialog('Import UuEyeOmega metadata'), 'real Open dialog')
    screenshot('import-cancel')
    next(e for e in picker.descendants(control_type='Button') if e.element_info.automation_id == '2').click_input()
    wait(lambda: count('import-dialog-cancelled') == 1, 'Import cancel callback')
    check(not (fixture / 'library.json').exists(), 'cancel-does-not-create-library')

    incoming = out / 'rooms & names ž.json'
    expected = None
    # The second import must replace the existing metadata file on Windows.
    for number in (1, 2):
        expected = {'version': 1, 'lights': {
            '00:00:00:00:00:00': {'name': f'Windows desk ž {number}', 'room': 'Windows room'}}}
        incoming.write_text(json.dumps(expected, ensure_ascii=False), encoding='utf-8')
        saved_before = count('metadata-saved')
        click('Import metadata', 'Button')
        picker_path('Import UuEyeOmega metadata', incoming)
        wait(lambda: count('metadata-saved') > saved_before, 'import persisted')
        check(load_json(fixture / 'library.json')['lights'] == expected['lights'], f'persisted-import-{number}')

    exported = out / 'exported rooms & names ž.json'
    click('Export metadata', 'Button')
    picker_path('Export UuEyeOmega metadata', exported, save=True)
    wait(exported.exists, 'exported JSON')
    check(load_json(exported)['lights'] == expected['lights'], 'unicode-export-roundtrip')
    click('Theme', 'ComboBox')
    click('Neon Retro')
    wait(lambda: (fixture / 'theme.txt').read_text(encoding='utf-8').strip() == 'neon-retro', 'theme persisted')
    check(True, 'theme-file-persistence')

    before_close = count('closed')
    main_window().close()
    wait(lambda: count('closed') > before_close, 'native window close callback')
    check(app.poll() is None, 'close-keeps-tray-app-alive')
    wait(lambda: not main_window().is_visible(), 'window hidden after close')
    before_open = count('tray-open')
    tray_action('Open UuEyeOmega')
    wait(lambda: count('tray-open') > before_open, 'real tray Open callback')
    wait(lambda: main_window().is_visible(), 'window reopened')
    screenshot('tray-reopened')
    check(True, 'real-explorer-tray-open')
    tray_action('Quit')
    check(app.wait(timeout=15) == 0, 'real-explorer-tray-quit')

    start()
    wait(lambda: find('Windows desk ž 2') is not None, 'imported label displayed after restart')
    wait(lambda: find('Neon Retro') is not None, 'persisted theme displayed after restart')
    screenshot('restarted-persistence')
    check(True, 'metadata-and-theme-restored-in-native-ui')
    click('Library & connection', 'Button')
    restart_export = out / 'after restart ž.json'
    click('Export metadata', 'Button')
    picker_path('Export UuEyeOmega metadata', restart_export, save=True)
    wait(restart_export.exists, 'export after restart')
    check(load_json(restart_export)['lights'] == expected['lights'], 'restart-export-retains-metadata')
    main_window().close()
    wait(lambda: not main_window().is_visible(), 'closed to tray for hidden Quit')
    tray_action('Quit')
    check(app.wait(timeout=15) == 0, 'quit-while-hidden')
    check(all(not event['network_allowed'] for event in events()), 'fixture-never-enables-light-transport')
    report['status'] = 'passed'
    print('Native Windows tray, file dialogs and restart persistence passed')
except Exception:
    report['status'] = 'failed'
    report['error'] = traceback.format_exc()
    try:
        screenshot('failure')
        for window in ui.windows(process=app.pid):
            window.print_control_identifiers(filename=str(out / f'uia-tree-{window.handle}.txt'))
    except Exception:
        pass
    raise
finally:
    (out / 'result.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
    if app is not None and app.poll() is None:
        app.terminate()
        try:
            app.wait(timeout=5)
        except subprocess.TimeoutExpired:
            app.kill()
            app.wait(timeout=5)
