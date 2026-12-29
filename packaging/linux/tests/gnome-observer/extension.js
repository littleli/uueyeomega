const {Gio,Meta} = imports.gi;
const Main = imports.ui.main;
const XML = '<node><interface name="local.UuEyeOmega.Validation"><method name="Snapshot"><arg type="s" direction="out"/></method></interface></node>';
let exported = null;
function identity(w) { return w ? String(w.get_stable_sequence()) : null; }
function snapshot() {
    return JSON.stringify({overview:Main.overview.visible,monitors:Main.layoutManager.monitors.map(m => ({x:m.x,y:m.y,width:m.width,height:m.height})),focus: identity(global.display.focus_window), windows: global.get_window_actors().map(a => a.meta_window).map(w => {
        let r = w.get_frame_rect();
        return {id: identity(w), pid: w.get_pid(), title: w.get_title(), app_id: w.get_wm_class(),
            x:r.x,y:r.y,width:r.width,height:r.height, modal:w.get_window_type() === Meta.WindowType.MODAL_DIALOG, attached:w.is_attached_dialog(),
            parent:identity(w.get_transient_for()), focused:w.has_focus(), minimized:w.minimized,
            type:Number(w.get_window_type())};
    })});
}
function init() {}
function enable() {
    exported = Gio.DBusExportedObject.wrapJSObject(XML, {Snapshot: snapshot});
    exported.export(Gio.DBus.session, '/local/UuEyeOmega/Validation');
}
function disable() { if (exported) exported.unexport(); exported=null; }
