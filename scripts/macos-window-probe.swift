// Read-only geometry/evidence helper for one explicitly selected test process.
import AppKit
import CoreGraphics
import Foundation

guard CommandLine.arguments.count == 2, let pid = Int(CommandLine.arguments[1]) else {
    fputs("Usage: macos-window-probe PID\n", stderr)
    exit(2)
}
let all = CGWindowListCopyWindowInfo(.optionAll, kCGNullWindowID) as? [[String: Any]] ?? []
let own = all.filter { ($0[kCGWindowOwnerPID as String] as? Int) == pid }.map { row in
    ["id": row[kCGWindowNumber as String] ?? 0,
     "layer": row[kCGWindowLayer as String] ?? 0,
     "bounds": row[kCGWindowBounds as String] ?? [:],
     "on_screen": row[kCGWindowIsOnscreen as String] ?? false] as [String: Any]
}
let result: [String: Any] = ["pid": pid, "windows": own,
    "screens": NSScreen.screens.map { ["width": $0.frame.width, "height": $0.frame.height, "scale": $0.backingScaleFactor] }]
let data = try JSONSerialization.data(withJSONObject: result, options: [.prettyPrinted, .sortedKeys])
FileHandle.standardOutput.write(data)
