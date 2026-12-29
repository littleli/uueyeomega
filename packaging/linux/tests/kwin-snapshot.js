// Read-only KWin script. A private test-bus collector receives the snapshot.
function id(c) { return c ? String(c.internalId || c.windowId) : null; }
var result = {request: "__REQUEST__", focus: id((workspace.activeWindow || workspace.activeClient)), windows: (workspace.windowList ? workspace.windowList() : workspace.clientList()).map(function(c) {
    var r=c.frameGeometry;
    return {id:id(c),pid:c.pid,title:c.caption,app_id:String(c.desktopFileName),
        x:r.x,y:r.y,width:r.width,height:r.height,modal:c.modal,parent:id(c.transientFor),
        focused:c.active,minimized:c.minimized};
})};
callDBus("local.UuEyeOmega.ValidationCollector", "/local/UuEyeOmega/Validation", "local.UuEyeOmega.Validation", "Snapshot", JSON.stringify(result));
