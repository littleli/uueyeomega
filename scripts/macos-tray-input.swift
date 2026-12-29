// Native pointer input guarded to this app's identified NSStatusBarButton only.
import AppKit
import ApplicationServices
import Foundation

guard CommandLine.arguments.count == 5,
      let pid = Int32(CommandLine.arguments[1]),
      let x = Double(CommandLine.arguments[3]), let y = Double(CommandLine.arguments[4]),
      ["primary", "secondary"].contains(CommandLine.arguments[2]) else {
    fputs("Usage: macos-tray-input PID primary|secondary X Y\n", stderr); exit(2)
}
var hit: AXUIElement?
guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(), Float(x), Float(y), &hit) == .success,
      let target = hit else { exit(3) }
var owner: pid_t = 0
AXUIElementGetPid(target, &owner)
var identifier: CFTypeRef?
AXUIElementCopyAttributeValue(target, kAXIdentifierAttribute as CFString, &identifier)
guard owner == pid, identifier as? String == "local.uueyeomega.rust" else {
    fputs("Refusing input: point is not the selected app's tray button\n", stderr); exit(4)
}
let secondary = CommandLine.arguments[2] == "secondary"
let button: CGMouseButton = secondary ? .right : .left
let down: CGEventType = secondary ? .rightMouseDown : .leftMouseDown
let up: CGEventType = secondary ? .rightMouseUp : .leftMouseUp
let point = CGPoint(x: x, y: y)
CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: point, mouseButton: button)?.post(tap: .cghidEventTap)
CGEvent(mouseEventSource: nil, mouseType: down, mouseCursorPosition: point, mouseButton: button)?.post(tap: .cghidEventTap)
Thread.sleep(forTimeInterval: 0.1)
CGEvent(mouseEventSource: nil, mouseType: up, mouseCursorPosition: point, mouseButton: button)?.post(tap: .cghidEventTap)
