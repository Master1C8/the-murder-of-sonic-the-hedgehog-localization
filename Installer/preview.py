"""Render SwiftUI content with inert controls. Never link the installer."""
import argparse
import json
from pathlib import Path
import tempfile

from build import HERE, ROOT, digest, macos_icons, output, run

source = (HERE/"Sonic.swift").read_text()
content = source[source.index("private struct CompactStyle:"):source.index("@main")]
base = source[:source.index("private func text(")]
stub = """
@MainActor
private final class Installer: ObservableObject {
    let copies = ["Steam/steamapps/common/Themurderofsonicthehedgehog"]
    let selected = 0
    let languages = ["中文（简体）", "русский"] + Array(repeating: "Example", count: 28)
    let language = 1
    let message: String
    let action: String
    let log = "12:00:00 · Steam copy detected\\n12:00:01 · Checking game files\\n12:00:02 · Example compatibility error"
    let failed: Bool
    let busy = false
    let launch: Bool
    let removable: Bool
    let update: Bool
    var details: Bool

    init(state: String) {
        failed = state == "details"
        details = failed
        launch = state == "installed"
        removable = launch
        update = failed
        message = failed ? "The game files could not be verified." :
            "Steam 20535215 · " + (launch ? "Translation installed" : "Ready to install")
        action = failed ? "" : launch ? "Reinstall" : "Install"
    }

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
        let icons = URL(fileURLWithPath: CommandLine.arguments[2])
        let directory = URL(fileURLWithPath: CommandLine.arguments[3])
        for state in ["ready", "installed", "details"] {
            let size = state == "details" ? CGSize(width: 740, height: 464) : canvas
            let content = Content(model: Installer(state: state), iconDirectory: icons)
            let view = NSHostingView(rootView: content.frame(width: size.width, height: size.height))
            let frame = NSRect(origin: .zero, size: size)
            let win = NSWindow(contentRect: frame, styleMask: [.borderless],
                               backing: .buffered, defer: false)
            win.contentView = view
            win.layoutIfNeeded()
            view.layoutSubtreeIfNeeded()
            guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { exit(2) }
            view.cacheDisplay(in: view.bounds, to: image)
            let bytes = image.representation(using: .png, properties: [:])!
            try bytes.write(to: directory.appendingPathComponent(state + ".png"))
        }
    }
}
"""
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--output", type=Path, default=output("macos")/"preview/macos")
out = parser.parse_args().output.resolve()
if ROOT not in out.parents:
    parser.error("Use a new preview directory in the game checkout")
out.parent.mkdir(parents=True, exist_ok=True)
out.mkdir()
with tempfile.TemporaryDirectory(dir=ROOT/".build") as temp:
    work = Path(temp)
    swift = work/"Preview.swift"
    swift.write_text(base + stub + content + main)
    icons = work/"InstallerIcons"
    macos_icons(icons)
    tool = work/"render"
    run("xcrun", "swiftc", "-parse-as-library", swift, "-o", tool)
    run(tool, ROOT/"App/App.icns", icons, out)
    for png in sorted(out.glob("*.png")):
        metadata = run("python3", "-B", Path.home()/".codex/tools/screenshot_preview.py",
                       png, "--output", png.with_suffix(".webp"), capture=True)
        (out/(png.stem+".json")).write_text(metadata)
    print(json.dumps({p.name: digest(p.read_bytes())
                      for p in (*out.glob("*.webp"), HERE/"Sonic.swift", ROOT/"App/App.icns")}, indent=2))
