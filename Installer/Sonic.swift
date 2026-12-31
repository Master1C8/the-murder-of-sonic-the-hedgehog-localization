import AppKit
import SwiftUI

private let page = "https://vnrevival.fun/ru/games/the-murder-of-sonic-the-hedgehog"
private let espresso = Color(red: 48/255, green: 34/255, blue: 27/255)
private let gold = Color(red: 218/255, green: 178/255, blue: 77/255)
private let cream = Color(red: 249/255, green: 244/255, blue: 229/255)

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
    func windowShouldClose(_ sender: NSWindow) -> Bool { confirmClose() }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        confirmClose() ? .terminateNow : .terminateCancel
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

private struct Content: View {
    @ObservedObject var model: Installer
    private func link(_ label: String, _ symbol: String, _ url: String) -> some View {
        Link(destination: URL(string: url)!) { Label(label, systemImage: symbol) }
            .help(label).font(.caption).foregroundStyle(espresso)
    }
    var body: some View {
        HStack(spacing: 0) {
            VStack(spacing: 16) {
                Image(nsImage: NSApplication.shared.applicationIconImage)
                    .resizable().scaledToFit().frame(width: 140, height: 140)
                    .padding(8).background(cream, in: RoundedRectangle(cornerRadius: 20))
                Text("VN REVIVAL").font(.title2.bold()).tracking(1).foregroundStyle(gold)
                Text("THE MURDER OF SONIC\nTHE HEDGEHOG")
                    .font(.headline).multilineTextAlignment(.center).foregroundStyle(cream)
                Spacer()
                Text("30 languages").foregroundStyle(cream)
                Text("Steam · Game 1.01\nTranslation 0.2.1 · r4").font(.caption)
                    .multilineTextAlignment(.center).foregroundStyle(cream.opacity(0.82))
            }.padding(.vertical, 38).frame(width: 220).background(espresso)
            Rectangle().fill(gold).frame(width: 5)
            ScrollView {
                VStack(alignment: .leading, spacing: 14) {
                    Text("Choose a language").font(.system(size: 28, weight: .bold))
                    Text("Select the language you want to use in the game.").font(.body)
                    VStack(alignment: .leading, spacing: 12) {
                        HStack {
                            Picker("Steam copy", selection: Binding(get: { model.selected }, set: { model.send("copy:\($0)") })) {
                                Text("Select Steam folder").tag(-1)
                                ForEach(model.copies.indices, id: \.self) { n in
                                    Text(model.copies[n]).tag(n)
                                }
                            }.labelsHidden().frame(maxWidth: .infinity)
                            Button("Browse…") { model.browse() }
                            Button("Rescan") { model.send("scan") }
                        }.disabled(model.busy)
                        if model.copies.indices.contains(model.selected) {
                            Text(model.copies[model.selected]).font(.caption).lineLimit(1)
                                .truncationMode(.middle).help(model.copies[model.selected]).textSelection(.enabled)
                        }
                        Picker("Language", selection: Binding(get: { model.language }, set: { model.send("locale:\($0)") })) {
                            if model.language < 0 { Text("Select a language").tag(-1) }
                            ForEach(model.languages.indices, id: \.self) { i in Text(model.languages[i]).tag(i) }
                        }.disabled(model.busy || model.action == "Recover")
                        Text(model.message).foregroundStyle(model.failed ? .red : espresso)
                            .fixedSize(horizontal: false, vertical: true).textSelection(.enabled)
                        if model.busy {
                            HStack { ProgressView().controlSize(.small); Spacer(); Button("Cancel") { sonic_command("cancel") } }
                        } else {
                            HStack {
                                if model.removable {
                                    Button("Uninstall", role: .destructive) { model.send("Uninstall") }
                                }
                                if model.launch { Button("Reinstall") { model.send("Reinstall") } }
                                Spacer()
                                Button {
                                    model.send(model.launch ? "Launch" : model.action)
                                } label: {
                                    Text(model.launch ? "Launch Game" : (model.action.isEmpty ? "Install" : model.action))
                                        .font(.headline).padding(.horizontal, 18).padding(.vertical, 10)
                                        .background(model.action.isEmpty ? Color.gray.opacity(0.26) : gold,
                                                    in: RoundedRectangle(cornerRadius: 8))
                                }.buttonStyle(.plain).disabled(model.action.isEmpty).keyboardShortcut(.defaultAction)
                            }
                        }
                    }.padding(20).background(.white.opacity(0.78), in: RoundedRectangle(cornerRadius: 14))
                    if model.update { Link("A new version is available · Download Update", destination: URL(string: page)!) }
                    HStack {
                        Button(model.details ? "Hide Details" : "Show Details") { model.details.toggle() }
                        Spacer()
                        link("Installation help", "questionmark.circle", page + "#translation-guide-title")
                    }
                    if model.details {
                        Text(model.log).font(.system(size: 11, design: .monospaced)).textSelection(.enabled)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        HStack {
                            Button(model.failed ? "Copy Error Details" : "Copy Log") { model.copyLog() }
                            Button("Save Log…") { model.saveLog() }
                        }
                    }
                    Divider()
                    HStack(spacing: 12) {
                        link("Website", "globe", "https://vnrevival.fun")
                        link("Discord", "bubble.left", "https://vnrevival.fun/discord")
                        link("Telegram", "paperplane", "https://t.me/VnRevival")
                        link("Email", "envelope", "mailto:master1c8@proton.me?subject=Sonic%200.2.1%20macOS%20r4")
                        link("GitHub", "chevron.left.forwardslash.chevron.right", "https://github.com/Master1C8")
                    }
                }.padding(28).frame(maxWidth: .infinity, alignment: .leading)
            }.background(cream)
        }.foregroundStyle(espresso).environment(\.colorScheme, .light)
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
        let window = NSWindow(contentViewController: NSHostingController(rootView: Content(model: model)))
        window.delegate = model
        window.title = "VN Revival Languages for The Murder of Sonic the Hedgehog"
        window.isReleasedWhenClosed = false
        window.styleMask = [.titled, .closable, .miniaturizable]
        let space = NSScreen.main?.visibleFrame.size ?? NSSize(width: 800, height: 600)
        window.setContentSize(NSSize(width: min(760, space.width - 16), height: min(510, space.height - 40)))
        window.center()
        window.makeKeyAndOrderFront(nil)
        app.activate(ignoringOtherApps: true)
        model.send("scan")
        Task { await model.checkUpdates() }
        withExtendedLifetime((window, model)) { app.run() }
    }
}
