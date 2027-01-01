import AppKit
import SwiftUI

private let page = "https://vnrevival.fun/ru/games/the-murder-of-sonic-the-hedgehog"
private let espresso = shade(0x30221b)
private let gold = shade(0xe7ba58)
private let paper = shade(0xfcf9f2)
private let muted = shade(0x705f4f)
private let canvas = CGSize(width: 822, height: 515)

private func shade(_ hex: UInt32) -> Color {
    Color(red: Double((hex >> 16) & 255) / 255,
          green: Double((hex >> 8) & 255) / 255,
          blue: Double(hex & 255) / 255)
}

private func text(_ field: Int32, _ index: Int = 0) -> String {
    let ptr = sonic_text(field, index)
    defer { sonic_free(ptr) }
    return String(cString: ptr)
}

@MainActor
private final class Installer: NSObject, ObservableObject, NSWindowDelegate, NSApplicationDelegate {
    let languages = (0..<30).map { text(5, $0) }
    @Published var copies = [String]()
    @Published var selected = -1
    @Published var language = -1
    @Published var busy = false
    @Published var message = ""
    @Published var log = ""
    @Published var action = ""
    @Published var failed = false
    @Published var removable = false
    @Published var launch = false
    @Published var details = false
    @Published var update = false

    func send(_ command: String) {
        guard !busy else { return }
        sonic_command(command)
        refresh()
    }

    func refresh() {
        busy = text(0) == "true"
        message = text(10)
        log = text(11)
        if busy {
            Task {
                try? await Task.sleep(for: .milliseconds(100))
                refresh()
            }
            return
        }
        copies = (0..<(Int(text(1)) ?? 0)).map { text(2, $0) }
        selected = Int(text(3)) ?? -1
        language = Int(text(4)) ?? -1
        action = text(6)
        removable = text(7) == "true"
        launch = text(8) == "true"
        failed = text(9) == "true"
        if failed { details = true }
    }

    func browse() {
        let panel = NSOpenPanel()
        panel.prompt = "Select Steam Folder"
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.canCreateDirectories = false
        panel.treatsFilePackagesAsDirectories = true
        if panel.runModal() == .OK, let url = panel.url { send("browse:" + url.path) }
    }

    func checkUpdates() async {
        guard let url = URL(string: page) else { return }
        let config = URLSessionConfiguration.ephemeral
        config.httpShouldSetCookies = false
        config.timeoutIntervalForResource = 10
        let session = URLSession(configuration: config)
        guard let (data, response) = try? await session.data(from: url),
              (response as? HTTPURLResponse)?.statusCode == 200, response.url == url,
              data.count <= 4_194_304, let html = String(data: data, encoding: .utf8) else { return }
        update = sonic_newer(html)
    }

    func copyLog() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(log, forType: .string)
    }

    func saveLog() {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "VN Revival Sonic.log"
        if panel.runModal() == .OK, let file = panel.url {
            do { try log.write(to: file, atomically: true, encoding: .utf8) }
            catch { message = "Could not save the log. Choose a writable location." }
        }
    }

    func confirmClose() -> Bool {
        guard busy else { return true }
        let alert = NSAlert()
        alert.messageText = "Cancel this operation?"
        alert.informativeText = "The installer will stay open until it is safe to close."
        alert.addButton(withTitle: "Keep Working")
        alert.addButton(withTitle: "Cancel Operation")
        if alert.runModal() == .alertSecondButtonReturn { sonic_command("cancel") }
        return false
    }
    func windowDidChangeScreen(_ notification: Notification) {
        if let window = notification.object as? NSWindow { fit(window) }
    }

    func fit(_ window: NSWindow) {
        guard let work = (window.screen ?? NSScreen.main)?.visibleFrame else {
            window.setContentSize(canvas)
            return
        }
        let full = window.frameRect(forContentRect: NSRect(origin: .zero, size: canvas))
        let margin: CGFloat = 16
        let scale = max(0.1, min(1, (work.width - margin) / full.width,
                                    (work.height - margin) / full.height))
        window.setContentSize(CGSize(width: floor(canvas.width * scale),
                                    height: floor(canvas.height * scale)))
        let frame = window.frame
        let origin = NSPoint(x: min(max(frame.minX, work.minX), work.maxX - frame.width),
                             y: min(max(frame.minY, work.minY), work.maxY - frame.height))
        if origin != frame.origin { window.setFrameOrigin(origin) }
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool { confirmClose() }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        confirmClose() ? .terminateNow : .terminateCancel
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

private struct CompactStyle: ButtonStyle {
    var filled = false
    var outlined = false
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        let active = enabled && configuration.isPressed
        let surface = filled ? (enabled ? (active ? shade(0xf1c96e) : gold) : shade(0xebe6dd))
            : active ? shade(0xf4ebd9) : outlined ? shade(0xfffcf6) : .clear
        let shape = RoundedRectangle(cornerRadius: filled ? 8 : 6)
        configuration.label
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .foregroundStyle(enabled ? espresso : muted)
            .background(surface, in: shape)
            .overlay { if outlined { shape.strokeBorder(shade(0xcdbfa9)) } }
            .contentShape(shape)
    }
}

private struct Content: View {
    @ObservedObject var model: Installer
    let iconDirectory: URL

    private func icon(_ name: String) -> some View {
        let url = iconDirectory.appendingPathComponent(name + ".png")
        return Image(nsImage: NSImage(contentsOf: url) ?? NSImage())
            .resizable().scaledToFit().frame(width: 17, height: 17).accessibilityHidden(true)
    }

    private func place<V: View>(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat,
                               alignment: Alignment = .center, @ViewBuilder view: () -> V) -> some View {
        view().frame(width: w, height: h, alignment: alignment).position(x: x + w / 2, y: y + h / 2)
    }

    private func link(_ label: String, _ symbol: String, _ url: String) -> some View {
        Link(destination: URL(string: url)!) { Label(label, systemImage: symbol).font(.system(size: 13)) }
            .buttonStyle(CompactStyle()).help(label)
    }

    private func contact(_ label: String, _ glyph: String?, _ url: String, _ help: String) -> some View {
        Link(destination: URL(string: url)!) {
            HStack(spacing: 7) {
                if let glyph { icon(glyph) }
                Text(label)
            }.font(.system(size: 13, weight: .medium))
        }
        .buttonStyle(CompactStyle()).help(help)
    }

    private var sidebar: some View {
        ZStack(alignment: .topLeading) {
            gold
            espresso.frame(width: 242)
            place(0, 33, 242, 24) {
                Text("VN REVIVAL").font(.system(size: 14, weight: .bold)).tracking(4).foregroundStyle(gold)
            }
            place(45, 79, 152, 152) {
                Image(nsImage: NSApplication.shared.applicationIconImage)
                    .resizable().scaledToFit().padding(4)
                    .background(shade(0x533e29), in: RoundedRectangle(cornerRadius: 18))
                    .overlay { RoundedRectangle(cornerRadius: 18).strokeBorder(shade(0xbb9146)) }
                    .accessibilityHidden(true)
            }
            place(10, 245, 222, 64) {
                Text("The Murder of\nSonic the Hedgehog")
                    .font(.system(size: 20, weight: .bold)).multilineTextAlignment(.center)
                    .foregroundStyle(shade(0xfff8e9))
            }
            place(46, 322, 150, 25) {
                HStack(spacing: 8) {
                    Rectangle().fill(shade(0x846738)).frame(height: 1)
                    Image(systemName: "diamond.fill").font(.system(size: 10)).foregroundStyle(gold)
                    Rectangle().fill(shade(0x846738)).frame(height: 1)
                }.accessibilityHidden(true)
            }
            place(0, 422, 242, 22) {
                Text("Steam · Game 1.01").foregroundStyle(shade(0xeadcc8))
            }
            place(0, 447, 242, 22) {
                Text("Translation 0.2.1 · r8").foregroundStyle(shade(0xcbbba4))
            }
        }.font(.system(size: 13))
    }

    private func picker(_ label: String, width: CGFloat, values: [String],
                        selection: Binding<Int>, placeholder: String, help: String,
                        truncation: Text.TruncationMode = .tail) -> some View {
        let index = selection.wrappedValue
        let value = values.indices.contains(index) ? values[index] : placeholder
        return Menu {
            Picker(label, selection: selection) {
                if !values.indices.contains(index) { Text(placeholder).tag(-1).disabled(true) }
                ForEach(values.indices, id: \.self) { Text(values[$0]).tag($0) }
            }.pickerStyle(.inline)
        } label: {
            HStack(spacing: 10) {
                Text(value).lineLimit(1).truncationMode(truncation)
                Spacer(minLength: 4)
                Image(systemName: "chevron.down").font(.system(size: 10, weight: .semibold))
            }
            .font(.system(size: 14))
            .padding(.horizontal, 13).frame(width: width - 2, height: 41)
            .contentShape(Rectangle())
        }
        .menuStyle(.borderlessButton).menuIndicator(.hidden)
        .frame(width: width, height: 43)
        .background(.white, in: RoundedRectangle(cornerRadius: 7))
        .overlay { RoundedRectangle(cornerRadius: 7).strokeBorder(shade(0xd5cab9)).allowsHitTesting(false) }
        .accessibilityLabel(label).accessibilityValue(value).help(help)
    }

    private var fields: some View {
        Group {
            place(282, 122, 240, 22, alignment: .leading) { Text("Steam folder").font(.system(size: 14, weight: .semibold)) }
            place(699, 116, 87, 34) {
                Button { model.send("scan") } label: { Label("Rescan", systemImage: "arrow.clockwise").font(.system(size: 13)) }
                    .buttonStyle(CompactStyle())
            }.disabled(model.busy)
            place(282, 152, 395, 43) {
                picker("Steam folder", width: 395, values: model.copies,
                       selection: Binding(get: { model.selected }, set: { model.send("copy:\($0)") }),
                       placeholder: "Select Steam folder",
                       help: model.copies.indices.contains(model.selected) ? model.copies[model.selected] : "Select Steam folder",
                       truncation: .middle)
            }.disabled(model.busy)
            place(688, 152, 98, 43) {
                Button("Browse…") { model.browse() }.font(.system(size: 14))
                    .buttonStyle(CompactStyle(outlined: true))
            }.disabled(model.busy)
            place(282, 215, 240, 22, alignment: .leading) { Text("Language").font(.system(size: 14, weight: .semibold)) }
            place(540, 215, 246, 22, alignment: .trailing) {
                Text("\(model.languages.count) languages").font(.system(size: 13)).foregroundStyle(muted)
            }
            place(282, 245, 504, 43) {
                picker("Language", width: 504, values: model.languages,
                       selection: Binding(get: { model.language }, set: { model.send("locale:\($0)") }),
                       placeholder: "Select a language", help: "Choose the language to use in the game")
            }.disabled(model.busy || model.action == "Recover")
        }
    }

    private var status: some View {
        HStack(alignment: .top, spacing: 8) {
            if model.busy {
                ProgressView().controlSize(.small).padding(.top, 2).accessibilityLabel("Working")
            }
            if !model.busy && !model.failed,
               let separator = model.message.range(of: " · "), model.message.hasPrefix("Steam ") {
                let ready = ["Install", "Change Language", "Update", "Reinstall"].contains(model.action)
                if ready {
                    Image(systemName: "checkmark.circle.fill").font(.system(size: 19))
                        .foregroundStyle(shade(0x317152)).accessibilityHidden(true)
                }
                VStack(alignment: .leading, spacing: 3) {
                    Text(model.message[separator.upperBound...]).font(.system(size: 14, weight: .semibold))
                        .foregroundStyle(ready ? shade(0x245d43) : espresso).lineLimit(1)
                    Text("Steam build " + model.message.dropFirst(6)[..<separator.lowerBound])
                        .foregroundStyle(muted).lineLimit(1)
                }
            } else {
                Text(model.message).foregroundStyle(model.failed ? shade(0xa63630) : espresso)
                    .lineLimit(3).textSelection(.enabled)
            }
        }.font(.system(size: 13)).help(model.message)
    }

    private var actions: some View {
        Group {
            let secondary = !model.busy && (model.removable || model.launch)
            place(282, secondary ? 295 : 306, 308, secondary ? 46 : 60, alignment: .leading) { status }
            if model.busy {
                place(601, 313, 185, 47) {
                    Button("Cancel") { sonic_command("cancel") }.buttonStyle(CompactStyle(outlined: true))
                }
            } else {
                let label = model.launch ? "Launch Game" : (model.action.isEmpty ? "Install" : model.action)
                place(601, 313, 185, 47) {
                    Button { model.send(model.launch ? "Launch" : model.action) } label: {
                        if label == "Install" && !model.action.isEmpty {
                            Label(label, systemImage: "arrow.down.to.line")
                        } else { Text(label) }
                    }
                    .font(.system(size: 15, weight: .semibold)).buttonStyle(CompactStyle(filled: true))
                    .disabled(model.action.isEmpty).keyboardShortcut(.defaultAction)
                }
                if model.removable {
                    place(282, 343, 101, 32) {
                        Button("Uninstall", role: .destructive) { model.send("Uninstall") }
                            .buttonStyle(CompactStyle())
                    }
                }
                if model.launch {
                    place(395, 343, 101, 32) {
                        Button("Reinstall") { model.send("Reinstall") }.buttonStyle(CompactStyle())
                    }
                }
            }
        }
    }

    private var details: some View {
        Group {
            place(282, 104, 504, 48, alignment: .leading) { status }
            place(282, 158, 504, 141) {
                ScrollView {
                    Text(model.log).font(.system(size: 11, design: .monospaced))
                        .textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading).padding(10)
                }
                .background(.white, in: RoundedRectangle(cornerRadius: 7))
                .overlay { RoundedRectangle(cornerRadius: 7).strokeBorder(shade(0xd5cab9)).allowsHitTesting(false) }
                .accessibilityLabel("Installation log")
            }
            place(282, 313, 155, 42) {
                Button(model.failed ? "Copy Error Details" : "Copy Log") { model.copyLog() }
                    .buttonStyle(CompactStyle(outlined: true))
            }
            place(447, 313, 123, 42) {
                Button("Save Log…") { model.saveLog() }.buttonStyle(CompactStyle(outlined: true))
            }
            if model.busy {
                place(601, 313, 185, 47) {
                    Button("Cancel") { sonic_command("cancel") }.buttonStyle(CompactStyle(outlined: true))
                }
            }
        }
    }

    private var footer: some View {
        Group {
            place(275, 377, 148, 38) {
                Button { model.details.toggle() } label: {
                    Label(model.details ? "Hide Details" : "Show Details",
                          systemImage: model.details ? "chevron.down" : "chevron.right").font(.system(size: 13))
                }.buttonStyle(CompactStyle())
            }
            if model.update {
                place(435, 377, 174, 38) { link("Download Update", "arrow.down.circle", page) }
            }
            place(622, 377, 171, 38) {
                link("Installation Help", "questionmark.circle", page + "#translation-guide-title")
            }
            place(282, 430, 504, 1) { Rectangle().fill(shade(0xe4dacc)) }
            place(282, 439, 504, 22) {
                Text("Need help with the mod or want another game translated? Write to us.")
                    .font(.system(size: 13)).foregroundStyle(muted).multilineTextAlignment(.center)
            }
            place(272, 467, 96, 37) { contact("Website", nil, "https://vnrevival.fun", "Visit vnrevival.fun") }
            place(385, 467, 92, 37) { contact("Discord", "discord", "https://vnrevival.fun/discord", "Join VN Revival on Discord") }
            place(495, 467, 105, 37) { contact("Telegram", "telegram", "https://t.me/VnRevival", "Open VN Revival on Telegram") }
            place(615, 467, 78, 37) {
                contact("Email", "mail", "mailto:master1c8@proton.me?subject=Sonic%200.2.1%20macOS%20r8",
                        "Email master1c8@proton.me")
            }
            place(704, 467, 92, 37) { contact("GitHub", "github", "https://github.com/Master1C8", "Open Master1C8 on GitHub") }
        }
    }

    var body: some View {
        GeometryReader { geometry in
            let scale = min(1, geometry.size.width / canvas.width, geometry.size.height / canvas.height)
            ZStack(alignment: .topLeading) {
                paper
                place(0, 0, 246, 515) { sidebar }
                place(282, 30, 504, 40, alignment: .leading) {
                    Text("Choose a language").font(.system(size: 29, weight: .bold))
                }
                place(282, 75, 504, 22, alignment: .leading) {
                    Text("Select the language you want to use in the game.").font(.system(size: 14)).foregroundStyle(muted)
                }
                if model.details { details } else { fields; actions }
                footer
            }.frame(width: canvas.width, height: canvas.height).scaleEffect(scale)
                .position(x: geometry.size.width / 2, y: geometry.size.height / 2)
        }.background(paper).foregroundStyle(espresso).environment(\.colorScheme, .light)
    }
}
@main
private struct Sonic {
    @MainActor static func main() {
        let app = NSApplication.shared
        if let id = Bundle.main.bundleIdentifier,
           let other = NSRunningApplication.runningApplications(withBundleIdentifier: id)
             .first(where: { $0.processIdentifier != ProcessInfo.processInfo.processIdentifier }) {
            other.activate(options: [.activateAllWindows])
            return
        }
        sonic_defaults(Bundle.main.bundleURL.lastPathComponent, Locale.preferredLanguages.joined(separator: ","))
        let model = Installer()
        app.setActivationPolicy(.regular)
        app.delegate = model
        let icons = Bundle.main.resourceURL!.appendingPathComponent("InstallerIcons", isDirectory: true)
        let view = Content(model: model, iconDirectory: icons)
        let window = NSWindow(contentViewController: NSHostingController(rootView: view))
        window.delegate = model
        window.title = "VN Revival  ·  The Murder of Sonic the Hedgehog"
        window.isReleasedWhenClosed = false
        window.styleMask = [.titled, .closable, .miniaturizable]
        model.fit(window)
        window.center()
        window.makeKeyAndOrderFront(nil)
        app.activate(ignoringOtherApps: true)
        model.send("scan")
        Task { await model.checkUpdates() }
        withExtendedLifetime((window, model)) { app.run() }
    }
}
