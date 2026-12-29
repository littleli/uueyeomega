#!/usr/bin/env python3
"""Native AppKit chooser/safeguard regression; isolated fixture bundle only."""
import argparse,json,os,platform,subprocess,time
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args()
assert platform.system()=='Darwin'
root=Path(__file__).resolve().parents[1];os.chdir(root);out=a.output.resolve();assert not out.exists();out.mkdir(parents=True)
fixture=out/'fixture';bid='local.uueyeomega.rust.native-tests';checks=[];report={'status':'running','checks':checks}
def run(*c):return subprocess.check_output(c,text=True,timeout=30).strip()
def se(body):return run('osascript','-e','with timeout of 10 seconds\ntell application "System Events"\n'+body+'\nend tell\nend timeout')
def app(body):return se(f'set p to first application process whose bundle identifier is "{bid}"\ntell p\n'+body+'\nend tell')
def exists():return se(f'return count of (get application processes whose bundle identifier is "{bid}")')!='0'
def wait(f,what):
 end=time.monotonic()+20;last=None
 while time.monotonic()<end:
  try:
   v=f()
   if v:return v
  except Exception as e:last=str(e)
  time.sleep(.2)
 raise AssertionError(f'{what}: {last}')
def check(v,name):
 assert v,name;checks.append(name)
def eventlog():
 p=fixture/'native-events.jsonl';return [json.loads(x) for x in p.read_text().splitlines() if x.endswith('}')] if p.exists() else []
def click(name):
 value=app('''repeat with e in (get entire contents of window 1)
try
if role of e is "AXButton" and name of e is "'''+name+'''" then
perform action "AXPress" of e
return "clicked"
end if
end try
end repeat
return "missing"''');assert value=='clicked',name
 time.sleep(.3)
def sheet():return app('return count of sheets of window 1')!='0'
def has_text(value):return value in app('return value of every static text of window 1')
def names():return app('set resultText to ""\nrepeat with e in (get entire contents of window 1)\ntry\nset resultText to resultText & (name of e as text) & linefeed\nend try\nend repeat\nreturn resultText')
def tree():return app('return {role, name, value, description} of every UI element of sheet 1 of window 1')
def open_picker(save):
 click('Export metadata' if save else 'Import metadata');wait(sheet,'native sheet opens')
 wait(lambda:any(e.get('file_dialog_pending') for e in eventlog()),'pending trace')
 # Inspect the underlying main window as well as the actual native sheet.
 content=app('return name of every UI element of window 1')
 (out/('export-sheet.txt' if save else 'import-sheet.txt')).write_text(tree()+'\n'+content)
 check('File selection in progress' in names(),'waiting-view-visible')
 check(eventlog()[-1]['network_allowed'] is False,'chooser-network-gate-closed')
def folder():
 app('set frontmost to true\nkeystroke "g" using {command down, shift down}')
 time.sleep(.5)
 # The Go to Folder panel is owned by this app's native file chooser.
 app('keystroke "'+str(out)+'"\nkey code 36')
 time.sleep(.8)
def finish(save):
 app('key code 36');wait(lambda:not sheet(),'chooser dismissed')
 wait(lambda:not eventlog()[-1]['file_dialog_pending'],'waiting state clears')
def launch():
 run('open','-a',str(root/'dist/UuEyeOmega Native Tests.app'))
 wait(exists,'fixture launch');wait(lambda:app('return count of windows')!='0','native window ready');app('set frontmost to true');app('set value of attribute "AXManualAccessibility" to true')
 wait(lambda:app('return count of (get entire contents of window 1)')!='0','accessibility tree')
try:
 assert not exists(),'Close the existing native-test app first'
 with (out/'build.log').open('w') as log:
  subprocess.run(['./scripts/package-native-tests.sh'],env=os.environ|{'UUEYEOMEGA_NATIVE_TEST_DIR':str(fixture),'CARGO_NET_OFFLINE':'true'},stdout=log,stderr=log,check=True)
 launch();click('Library & connection')
 open_picker(False);app('key code 53');wait(lambda:not sheet(),'cancel native import')
 wait(lambda:eventlog() and not eventlog()[-1]['file_dialog_pending'],'cancel clears waiting')
 check(not(fixture/'library.json').exists(),'cancel-preserves-library')
 data={'version':1,'lights':{'00:00:00:00:00:00':{'name':'Mac safeguard ž','room':'Native room'}}};incoming=out/'import.json';incoming.write_text(json.dumps(data))
 open_picker(False);folder();app('keystroke "import.json"');time.sleep(.4);finish(False)
 wait(lambda:(fixture/'library.json').exists(),'import persists');check(json.loads((fixture/'library.json').read_text())['lights']==data['lights'],'unicode-metadata-import')
 open_picker(True)
 changed=app('''repeat with e in (get entire contents of sheet 1 of window 1)
try
if role of e is "AXTextField" and value of e is "UuEyeOmega-library.json" then
set value of e to "exported.json"
return "changed"
end if
end try
end repeat
return "missing"''');check(changed=='changed','native-save-filename')
 folder();finish(True);exported=out/'exported.json';wait(exported.exists,'export written');check(json.loads(exported.read_text())['lights']==data['lights'],'export-roundtrip')
 app('keystroke "q" using command down');wait(lambda:not exists(),'quit before restart');launch()
 check('Mac safeguard ž' in names(),'restart-restores-metadata')
 app('keystroke "q" using command down');wait(lambda:not exists(),'final quit')
 check(all(not e['network_allowed'] for e in eventlog()),'all-transport-disabled');report['status']='passed'
except Exception as error:
 report['status']='failed';report['error']=str(error)
 try:(out/'failure-tree.txt').write_text(app('return {role, name, value, description} of (get entire contents of window 1)'))
 except Exception:pass
 raise
finally:(out/'result.json').write_text(json.dumps(report,indent=2))
