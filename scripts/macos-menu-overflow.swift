// Temporarily show/hide the native macOS status-item overflow for validation.
// Acts only on the identified overflow button, never on protection/settings controls.
import AppKit
import ApplicationServices
import Foundation

guard CommandLine.arguments.count == 2,
      ["show", "hide", "state"].contains(CommandLine.arguments[1]) else { exit(2) }
guard AXIsProcessTrusted() else {
    fputs("Accessibility permission is required; this helper does not grant it\n", stderr); exit(3)
}
let mode = CommandLine.arguments[1]
var result: [String: Any] = ["found": false, "changed": false]
if let agent = NSWorkspace.shared.runningApplications.first(where: { $0.bundleIdentifier == "com.apple.MenuBarAgent" }),
   let screen = NSScreen.screens.first {
    for x in stride(from: Int(screen.frame.width) - 2, through: 0, by: -4) {
        var hit: AXUIElement?
        guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(), Float(x), 16, &hit) == .success,
              let element = hit else { continue }
        var pid: pid_t = 0
        AXUIElementGetPid(element, &pid)
        guard pid == agent.processIdentifier else { continue }
        var identifier: CFTypeRef?
        AXUIElementCopyAttributeValue(element, kAXIdentifierAttribute as CFString, &identifier)
        guard identifier as? String == "menu-bar-overflow-indicator" else { continue }
        var rawDescription: CFTypeRef?
        AXUIElementCopyAttributeValue(element, kAXDescriptionAttribute as CFString, &rawDescription)
        let description = rawDescription as? String ?? ""
        result["found"] = true
        result["description_before"] = description
        if (mode == "show" && description.hasPrefix("Show Hidden")) ||
           (mode == "hide" && description.hasPrefix("Hide Hidden")) {
            let error = AXUIElementPerformAction(element, kAXPressAction as CFString)
            guard error == .success else { exit(4) }
            result["changed"] = true
        }
        break
    }
}
let data = try JSONSerialization.data(withJSONObject: result, options: [.prettyPrinted, .sortedKeys])
FileHandle.standardOutput.write(data)
