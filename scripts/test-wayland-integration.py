#!/usr/bin/env python3
"""GNOME/KWin native Wayland checks; only the disposable laboratory is supported."""
import argparse,json,os,signal,subprocess,time,uuid
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('desktop',choices=['gnome','kde']);p.add_argument('--binary',default='/work/dist/build-input/linux-arm64/uueyeomega');p.add_argument('--output',type=Path,required=True);p.add_argument('--application-modality',action='store_true');p.add_argument('--tray',action='store_true');p.add_argument('--tray-only',action='store_true');p.add_argument('--kde-version',choices=['5','6'],default='5');a=p.parse_args()
assert os.environ.get('UUEYEOMEGA_DISPOSABLE_TEST_ENV')=='1'
d=a.desktop;out=a.output.resolve();assert not out.exists();out.mkdir(parents=True)
runtime=Path('/tmp/gnome-session-runtime').read_text() if d=='gnome' else '/tmp/kde-runtime'
os.environ.update(HOME=f'/tmp/{d}-home',XDG_RUNTIME_DIR=runtime,DISPLAY=':98' if d=='gnome' else ':97',WAYLAND_DISPLAY='wayland-'+d,XDG_CURRENT_DESKTOP='GNOME' if d=='gnome' else 'KDE',XDG_SESSION_TYPE='wayland',GDK_BACKEND='wayland',QT_QPA_PLATFORM='wayland',DBUS_SESSION_BUS_ADDRESS=Path('/tmp/'+d+'-session-bus').read_text())
import dbus
import pyatspi
import ctypes
x11=ctypes.CDLL('libX11.so.6');xtst=ctypes.CDLL('libXtst.so.6')
x11.XOpenDisplay.argtypes=[ctypes.c_char_p];x11.XOpenDisplay.restype=ctypes.c_void_p
x11.XSync.argtypes=[ctypes.c_void_p,ctypes.c_int];x11.XFlush.argtypes=[ctypes.c_void_p];xdisplay=x11.XOpenDisplay(None)
xtst.XTestFakeMotionEvent.argtypes=[ctypes.c_void_p,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_ulong]
def move(x,y):
 xtst.XTestFakeMotionEvent(xdisplay,-1,int(x),int(y),0);x11.XSync(xdisplay,0);time.sleep(.12)

bus=dbus.SessionBus();checks=[];app=None;peer=None;monitor=None
report={'desktop':d,'status':'running','checks':checks,'tray_requested':a.tray}

def run(*c):return subprocess.check_output(c,text=True).strip()
def wait(test,what,seconds=20):
 end=time.monotonic()+seconds;last=None
 while time.monotonic()<end:
  try:
   v=test()
   if v:return v
  except Exception as e:last=repr(e)
  time.sleep(.15)
 raise AssertionError(f'Timed out: {what}; {last}')
def check(v,name):
 if not v:raise AssertionError(name)
 checks.append(name)
def snapshot():
 if d=='gnome':return json.loads(bus.get_object('org.gnome.Shell','/local/UuEyeOmega/Validation').Snapshot(dbus_interface='local.UuEyeOmega.Validation'))
 token=uuid.uuid4().hex;f=Path('/tmp/uueye-snapshot-'+token+'.js');f.write_text(Path('/work/packaging/linux/tests/kwin-snapshot.js').read_text().replace('__REQUEST__',token))
 name='uueye-'+token;i=bus.call_blocking('org.kde.KWin','/Scripting','org.kde.kwin.Scripting','loadScript','ss',(str(f),name))
 try:
  bus.get_object('org.kde.KWin',('/Scripting/Script' if a.kde_version=='6' else '/')+str(i)).run(dbus_interface='org.kde.kwin.Script')
  path=Path(os.environ.get('UUEYEOMEGA_KWIN_SNAPSHOT_DIR','/work/artifacts/wayland-desktops/kde/snapshots'))/(token+'.json');wait(path.exists,'KWin passive snapshot',5)
  return json.loads(path.read_text())
 finally:
  bus.get_object('org.kde.KWin','/Scripting').unloadScript(name,dbus_interface='org.kde.kwin.Scripting');f.unlink(missing_ok=True)
def window(title):return next((w for w in snapshot()['windows'] if title in (w['title'] or '')),None)
def process_family():
 pids={app.pid};pending=[app.pid]
 while pending:
  pid=pending.pop()
  try:children=Path(f'/proc/{pid}/task/{pid}/children').read_text().split()
  except FileNotFoundError:continue
  for child in map(int,children):
   if child not in pids:pids.add(child);pending.append(child)
 return pids
def main():return next((w for w in snapshot()['windows'] if w['pid'] in process_family() and w['title']=='UuEyeOmega Native Tests'),None)
def save_snapshot(name):
 value=snapshot();(out/(name+'.json')).write_text(json.dumps(value,indent=2));return value
def shot(name):run('import','-window','root',str(out/(name+'.png')))
def walk(n,depth=0):
 yield n
 if depth<20:
  for c in n:yield from walk(c,depth+1)
def app_node(name):
 for root in pyatspi.Registry.getDesktop(0):
  if root.name=='uueyeomega':
   for n in walk(root):
    if n.name==name and n.getState().contains(pyatspi.STATE_SHOWING):return n
 return None
def press(name):
 def action():
  for root in pyatspi.Registry.getDesktop(0):
   if root.name!='uueyeomega':continue
   for n in walk(root):
    if n.name==name and n.getRoleName() in ['button','push button']:
     r=n.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
     if r.width>0 and r.height>0:
      frame=next(c for c in root if c.getRoleName()=='frame')
      bounds=frame.queryComponent().getExtents(pyatspi.DESKTOP_COORDS);w=main()
      border=(w['width']-bounds.width)/2
      if r.y < bounds.y+36 or r.y+r.height > bounds.y+bounds.height:
       # Real Tab traversal reveals focused controls through Rune's scroller.
       # Nested Mutter 43 can drop XTEST wheel deltas at wl_pointer v8;
       # never claim a wheel-scroll pass or invoke an offscreen action.
       report.setdefault('revealed_by_keyboard',[]).append(name)
       run('xdotool','key','--clearmodifiers','Tab');return False
      if name=='Save details':
       check(r.x>=bounds.x and r.x+r.width<=bounds.x+bounds.width and r.y>=bounds.y+36 and r.y+r.height<=bounds.y+bounds.height,'save-details-fully-visible-before-pointer-click')
       report.setdefault('save_button_geometry',[]).append({'control':[r.x,r.y,r.width,r.height],'viewport':[bounds.x,bounds.y,bounds.width,bounds.height]})
      click(w['x']+border+r.x-bounds.x+r.width/2,w['y']+w['height']-bounds.height-border+r.y-bounds.y+r.height/2);return True
  return False
 wait(action,name);time.sleep(.2)
def picker():
 for root in pyatspi.Registry.getDesktop(0):
  for child in root:
   if child.getRoleName() in ['frame','dialog','file chooser','window'] and 'UuEyeOmega metadata' in child.name and child.getState().contains(pyatspi.STATE_SHOWING):return child
 return None
def picker_button(label):
 dia=wait(picker,'native chooser accessibility')
 for n in walk(dia):
  if n.name==label and n.getRoleName() in ['push button','menu button'] and n.getState().contains(pyatspi.STATE_SHOWING):return n
 return None
def click(x,y):
 move(x,y);run('xdotool','click','1');time.sleep(.3)
def focus(w):
 if d=='gnome' and snapshot().get('overview'):
  click(50,16);wait(lambda:not snapshot()['overview'],'Overview closed before focus');time.sleep(.4)
 click(w['x']+w['width']*.4,w['y']+12)
 wait(lambda:snapshot()['focus']==w['id'],'real pointer focus')
def events():
 f=out/'fixture/native-events.jsonl';return [json.loads(x) for x in f.read_text().splitlines(keepends=True) if x.endswith('\n')] if f.exists() else []
def count(name):return sum(e['event']==name for e in events())
def open_picker(save=False):
 title=('Export' if save else 'Import')+' UuEyeOmega metadata'
 before=main();focus(before)
 press('Export metadata' if save else 'Import metadata')
 child=wait(lambda:window(title),'chooser mapped')
 wait(lambda:snapshot()['focus']==child['id'],'chooser gets compositor focus')
 state=save_snapshot('export-open' if save else 'import-open')
 child=next(w for w in state['windows'] if title in w['title'])
 check(child['parent']==before['id'],('export' if save else 'import')+'-transient-parent')
 report.setdefault('modal_flags',[]).append(bool(child['modal']))
 if d=='gnome' or a.kde_version=='6':check(child['modal'],('export' if save else 'import')+'-compositor-modal')
 check(child['x']<before['x']+before['width'] and child['x']+child['width']>before['x'] and child['y']<before['y']+before['height'] and child['y']+child['height']>before['y'],'dialog-overlaps-parent')
 for x,y in [(before['x']+10,before['y']+60),(before['x']+before['width']-10,before['y']+60),(before['x']+10,before['y']+before['height']-10)]:
  if not(child['x']<=x<child['x']+child['width'] and child['y']<=y<child['y']+child['height']):
   click(x,y)
   if a.application_modality and not child['modal']:
    check(bool(app_node('File selection in progress')),'waiting-view-shown')
    check(not app_node('Import metadata') and not app_node('Library & connection'),'background-controls-unmounted')
    run('xdotool','key','--clearmodifiers','ctrl+w');time.sleep(.2)
    check(bool(main()) and bool(window(title)),'parent-shortcut-blocked')
    check(events()[-1]['file_dialog_pending'] and not events()[-1]['network_allowed'],'pending-chooser-gate-closed')
    focus(child)
   else:check(snapshot()['focus']==child['id'],'parent-pointer-input-redirected-to-modal')
   break
 shot('export-dialog' if save else 'import-dialog')
 return child

def choose(path,save=False):
 if d=='kde':
  dia=wait(picker,'Qt native chooser accessibility')
  name=next(n for n in walk(dia) if n.name==('UuEyeOmega-library.json' if save else 'Name:') and n.getRoleName()=='combo box')
  field=next(n for n in walk(name) if n.getRoleName()=='text')
  assert field.queryEditableText().setTextContents(str(path));time.sleep(.3)
  button=next(n for n in walk(dia) if n.name==('Save' if save else 'Open') and n.getRoleName() in ['button','push button'])
  assert button.queryAction().doAction(0)
 else:
  run('xdotool','key','--clearmodifiers','ctrl+l');time.sleep(.4)
  run('xdotool','key','--clearmodifiers','ctrl+a')
  run('xdotool','type','--clearmodifiers','--delay','40',str(path));time.sleep(.5)
  run('xdotool','key','--clearmodifiers','Return')
 wait(lambda:not window(('Export' if save else 'Import')+' UuEyeOmega metadata'),'chooser closed')
 wait(lambda:snapshot()['focus']==main()['id'],'parent regains focus')

try:
 import re
 tree=run('xwininfo','-root','-tree')
 name_pattern=r'(0x[0-9a-f]+) \"gnome-shell\"' if d=='gnome' else r'(0x[0-9a-f]+) \"KDE Wayland Compositor'
 outer=re.search(name_pattern,tree).group(1)
 run('xdotool','windowfocus','--sync',outer);time.sleep(2)
 move(600,400)
 if d=='gnome' and snapshot().get('overview'):
  click(50,16);wait(lambda:not snapshot()['overview'],'GNOME Overview closed');time.sleep(.5)
 if d=='gnome' and a.tray:
  bus.get_object('org.gnome.Shell','/org/gnome/Shell').EnableExtension('ubuntu-appindicators@ubuntu.com',dbus_interface='org.gnome.Shell.Extensions')
 fixture=out/'fixture';env=os.environ|{'UUEYEOMEGA_NATIVE_TEST_DIR':str(fixture),'WAYLAND_DEBUG':'client'};env.pop('DISPLAY',None)
 log=(out/'app.log').open('w');app=subprocess.Popen([a.binary],env=env,stdout=log,stderr=log)
 wait(main,'native main window');time.sleep(.5)
 if d=='gnome' and snapshot().get('overview'):
  click(50,16);wait(lambda:not snapshot()['overview'],'Overview closed after launch');time.sleep(.5)
 focus(main());shot('started')
 if not a.tray_only:
  press('Library & connection');wait(lambda:app_node('Import metadata'),'settings view')
  # Native cancel, then round trip with proper parent/focus at each request.
  open_picker();run('xdotool','key','--clearmodifiers','Escape')
  wait(lambda:not window('Import UuEyeOmega metadata'),'cancel dismissed');wait(lambda:snapshot()['focus']==main()['id'],'cancel restores parent focus')
  check(not(fixture/'library.json').exists(),'cancel-does-not-create-metadata')
  check(bool(wait(lambda:app_node('Import metadata'),'controls restored after Cancel')),'cancel-restores-controls')
  incoming=out/'rooms-and-names.json';data={'version':1,'lights':{'00:00:00:00:00:00':{'name':'Wayland desk ž','room':'Wayland room'}}};incoming.write_text(json.dumps(data),encoding='utf-8')
  open_picker();choose(incoming);wait(lambda:(fixture/'library.json').exists(),'import persisted')
  check(json.loads((fixture/'library.json').read_text())['lights']==data['lights'],'unicode-import')
  exported=out/'exported-rooms.json';open_picker(True);choose(exported,True);wait(exported.exists,'export written');check(json.loads(exported.read_text())['lights']==data['lights'],'export-roundtrip')
  # Exercise shared room identity through the packaged app, not fixture file edits.
  press('All lights   4')
  def room_field():
   for root in pyatspi.Registry.getDesktop(0):
    if root.name=='uueyeomega':
     for n in walk(root):
      if n.name=='Room name':return n
  def room_text():return wait(room_field,'room field').queryText().getText(0,-1)
  def rename_room(name):
   field=wait(room_field,'native room field')
   assert field.queryEditableText().setTextContents(name)
   press('Save details')
   wait(lambda:json.loads((fixture/'library.json').read_text()).get('rooms',{}).get('2')==name,'room label persisted by ID')
  press('WiZ 0:01');rename_room('Shared office')
  press('WiZ 0:03');check(room_text()=='Shared office','room-id-name-propagates-to-second-light')
  rename_room('Studio');press('WiZ 0:01');check(room_text()=='Studio','room-id-name-propagates-back')
  press('Studio   2')
  check(not app_node('Wayland desk ž') and bool(app_node('WiZ 0:03')),'room-id-filter-keeps-both-members')
  check(json.loads((fixture/'library.json').read_text())['lights']['00:00:00:00:00:00']['name']=='Wayland desk ž','room-rename-preserves-unrelated-light')
  focus(main());run('xdotool','key','--clearmodifiers','ctrl+q');wait(lambda:app.poll() is not None,'quit before room persistence check')
  app=subprocess.Popen([a.binary],env=env,stdout=log,stderr=log);wait(main,'restart packaged app');time.sleep(.4);focus(main())
  press('WiZ 0:03');check(room_text()=='Studio','room-id-name-survives-packaged-restart')
  check(json.loads((fixture/'library.json').read_text())['lights']['00:00:00:00:00:01']['name']=='WiZ 0:01','room-rename-preserves-light-name')
 if a.tray:
  wait(lambda:any(e['event']=='tray-host-shown' for e in events()),'real tray host')
  peer_code="""import gi
gi.require_version('Gtk','3.0')
from gi.repository import Gtk
w=Gtk.Window(title='Wayland focus peer');w.set_default_size(360,220);w.add(Gtk.Label(label='Independent focus target'));w.connect('destroy',Gtk.main_quit);w.show_all();Gtk.main()
"""
  peer=subprocess.Popen(['/usr/bin/python3','-c',peer_code],env=os.environ,stdout=log,stderr=log)
  other=wait(lambda:window('Wayland focus peer'),'independent Wayland focus target')
  focus(main());run('xdotool','key','--clearmodifiers','ctrl+w')
  wait(lambda:not main(),'close-to-tray');check(app.poll() is None,'close-to-tray-process-alive')
  focus(other);save_snapshot('peer-focused')
  # Select the actual shell tray icon and menu with real input.
  def shell_node(label,substring=False):
   for root in pyatspi.Registry.getDesktop(0):
    if root.name=='uueyeomega':continue
    for n in walk(root):
     if label==n.name and (not substring or n.getRoleName() in (['menu'] if d=='gnome' else ['push button','button'])) and n.getState().contains(pyatspi.STATE_SHOWING):
      try:
       r=n.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
       if r.width>0 and r.height>0:return n
      except Exception:pass
   return None
  def click_node(n,button=1):
   r=n.queryComponent().getExtents(pyatspi.DESKTOP_COORDS);move(r.x+r.width/2,r.y+r.height/2);run('xdotool','click',str(button));time.sleep(.4)
  icon=wait(lambda:shell_node('UuEyeOmega',True),'actual shell tray icon')
  click_node(icon,3);shot('tray-menu')
  if d=='kde':
   # Qt5's tray popup is visible but has no AT-SPI menu tree. Use its
   # keyboard selection, with real compositor input (first item is Open).
   run('xdotool','key','--clearmodifiers','Down','Return')
  else:
   item=wait(lambda:shell_node('Open UuEyeOmega'),'actual shell Open menu item');click_node(item)
  wait(lambda:main() and snapshot()['focus']==main()['id'],'tray Open compositor focus')
  check(any(e['event']=='tray-open' for e in events()),'native-tray-menu-open')
  log.flush();check(bool(re.search(r'xdg_activation_v1[@#]\d+\.activate\("[^"]+"', (out/'app.log').read_text())), 'host-token-forwarded-to-compositor')
  check(events()[-1]['visible'] and events()[-1]['focused'],'tray-open-native-focused')
  save_snapshot('tray-open-focused');shot('tray-open-focused')
  run('xdotool','key','--clearmodifiers','alt+Tab');wait(lambda:snapshot()['focus']==other['id'],'native Alt-Tab to peer')
  click_node(wait(lambda:shell_node('UuEyeOmega',True),'tray icon'),3)
  if d=='kde':run('xdotool','key','--clearmodifiers','Down','Return')
  else:click_node(wait(lambda:shell_node('Open UuEyeOmega'),'actual shell Open menu item'))
  wait(lambda:snapshot()['focus']==main()['id'],'already-open window receives compositor focus')
  check(events()[-1]['focused'],'existing-window-tray-focus');save_snapshot('existing-window-focused')
  focus(main());run('xdotool','key','--clearmodifiers','ctrl+w');wait(lambda:not main(),'second close-to-tray')
  click_node(wait(lambda:shell_node('UuEyeOmega',True),'tray icon'),3)
  if d=='kde':run('xdotool','key','--clearmodifiers','End','Return')
  else:click_node(wait(lambda:shell_node('Quit'),'actual shell Quit menu item'))
  wait(lambda:app.poll() is not None,'tray Quit exits');check(app.returncode==0,'pointer-tray-quit-clean-exit')
 if not a.tray:
  focus(main());run('xdotool','key','--clearmodifiers','ctrl+w')
  if d=='gnome':
   wait(lambda:app.poll() is not None,'GNOME close without tray host quits');check(app.returncode==0,'no-tray-host-close-quits')
 report['status']='passed';check(all(not e['network_allowed'] for e in events()),'offline-fixture-network-gate')
 print(d,'requested native integration checks passed')
except Exception as error:
 report['status']='failed';report['error']=repr(error)
 try:
  save_snapshot('failure');shot('failure')
  (out/'a11y-roots.txt').write_text('\n'.join(str((r.name,n.name,n.getRoleName())) for r in pyatspi.Registry.getDesktop(0) for n in walk(r)))
 except Exception:pass
 raise
finally:
 (out/'result.json').write_text(json.dumps(report,indent=2))
 if peer and peer.poll() is None:peer.terminate()
 if app and app.poll() is None:
  app.terminate()
  try:app.wait(timeout=5)
  except subprocess.TimeoutExpired:app.kill()
