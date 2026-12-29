"""Private-session compositor snapshot collector; no activation/control methods."""
import json,os
from pathlib import Path
import dbus,dbus.service,dbus.mainloop.glib
from gi.repository import GLib
os.environ['DBUS_SESSION_BUS_ADDRESS']=Path('/tmp/kde-session-bus').read_text()
dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
bus=dbus.SessionBus()
name=dbus.service.BusName('local.UuEyeOmega.ValidationCollector',bus=bus)
class Collector(dbus.service.Object):
 @dbus.service.method('local.UuEyeOmega.Validation',in_signature='s',out_signature='')
 def Snapshot(self,payload):
  value=json.loads(payload)
  root=Path(os.environ.get('UUEYEOMEGA_KWIN_SNAPSHOT_DIR','/work/artifacts/wayland-desktops/kde/snapshots'));root.mkdir(exist_ok=True)
  temporary=root/(value['request']+'.tmp')
  temporary.write_text(json.dumps(value,indent=2));temporary.replace(root/(value['request']+'.json'))
collector=Collector(bus,'/local/UuEyeOmega/Validation')
GLib.MainLoop().run()
