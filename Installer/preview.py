"""Render just the SwiftUI content with inert controls. Never link or run the installer."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
HERE = ROOT/"Installer"
OUT = ROOT/"dist/native"
OUT.mkdir(parents=True, exist_ok=True)
source = (HERE/"Sonic.swift").read_text()
content = source[source.index("private struct Content:"):source.index("@main")]
base = source[:source.index("private func text(")]
stub = """
@MainActor
private final class Installer: ObservableObject {
    let copies = ["Steam/steamapps/common/Themurderofsonicthehedgehog"]
    let selected = 0
    let languages = ["中文（简体）", "русский"]
    let language = 1
    let message = "Steam 20535215 · Ready to install"
    let action = "Install"
    let log = ""
    let failed = false, busy = false, launch = false, removable = false, update = false
    var details = false
    func send(_ command: String) {}
    func browse() {}
    func copyLog() {}
    func saveLog() {}
}
private func sonic_command(_ command: String) {}
"""
main = """
@main
struct Proposal {
    @MainActor static func main() throws {
        let app = NSApplication.shared
        app.setActivationPolicy(.prohibited)
        app.applicationIconImage = NSImage(contentsOfFile: CommandLine.arguments[1])!
        let view = NSHostingView(rootView: Content(model: Installer()).frame(width: 760, height: 510))
        let win = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 760, height: 510),
                           styleMask: [.borderless], backing: .buffered, defer: false)
        win.contentView = view
        win.layoutIfNeeded()
        view.layoutSubtreeIfNeeded()
        guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { exit(2) }
        view.cacheDisplay(in: view.bounds, to: image)
        let bytes = image.representation(using: .png, properties: [:])!
        try bytes.write(to: URL(fileURLWithPath: CommandLine.arguments[2]))
    }
}
"""
with tempfile.TemporaryDirectory(dir=ROOT/".build") as temp:
    swift = Path(temp)/"Preview.swift"
    swift.write_text(base + stub + content + main)
    tool = Path(temp)/"render"
    subprocess.run(["xcrun", "swiftc", "-parse-as-library", swift, "-o", tool], check=True)
    png = OUT/"Sonic-macOS-preview.png"
    subprocess.run([tool, ROOT/"App/App.icns", png], check=True)
    preview = OUT/"Sonic-macOS-preview.webp"
    subprocess.run(["python3", "-B", Path.home()/".codex/tools/screenshot_preview.py",
                    png, "--output", preview], check=True)
    print(json.dumps({p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in (png, preview, HERE/"Sonic.swift")}))
