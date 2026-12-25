import SwiftUI
import UIKit

struct MenuSheet: View {
    @EnvironmentObject var model: BrowserModel
    @Environment(\.dismiss) var dismiss
    let open: (SheetKind) -> Void

    var body: some View {
        NavigationStack {
            List {
                Section {
                    row("plus.square", model.t("newTab")) { model.newTab(url: nil); dismiss() }
                    row("eyeglasses", model.t("privateTab")) {
                        model.newTab(url: nil, isPrivate: true); dismiss()
                    }
                    row("clock", model.t("history")) { open(.history) }
                    row("star", model.t("bookmarks")) { open(.bookmarks) }
                    row("magnifyingglass", model.t("find")) { open(.find) }
                }
                Section {
                    row("shield", "\(model.t("adblock")): \(model.settings.adBlock ? "ON" : "OFF")") {
                        model.settings.adBlock.toggle()
                        model.settingsChanged()
                    }
                    row("text.book.closed", model.t("reader")) { open(.reader) }
                    row("character.bubble", model.t("translate")) { open(.translate) }
                    row("camera", model.t("screenshot")) {
                        dismiss()
                        Task { await model.screenshot() }
                    }
                    row("gauge", model.t("speedTest")) { open(.speed) }
                    row("sparkles", model.t("assistant")) { open(.assistant) }
                }
                Section {
                    row("lock.shield", model.t("safeShield")) { open(.shield) }
                    row("square.and.arrow.up", model.t("share")) {
                        if let url = model.current?.webView.url {
                            model.shareItems = [url]
                        }
                        dismiss()
                    }
                    row("link", model.t("copyLink")) {
                        UIPasteboard.general.string = model.current?.webView.url?.absoluteString
                        model.toast = model.t("copied")
                        dismiss()
                    }
                    row("gearshape", model.t("settings")) { open(.settings) }
                    row("info.circle", model.t("about")) { open(.about) }
                }
            }
            .navigationTitle("SF Surf")
        }
    }

    private func row(_ icon: String, _ title: String, _ action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Label(title, systemImage: icon).foregroundColor(.primary)
        }
    }
}

struct HistorySheet: View {
    @EnvironmentObject var model: BrowserModel
    @Environment(\.dismiss) var dismiss
    var body: some View {
        NavigationStack {
            List {
                if model.history.isEmpty { Text(model.t("emptyHistory")) }
                ForEach(model.history) { item in
                    Button {
                        model.load(item.url); dismiss()
                    } label: {
                        VStack(alignment: .leading) {
                            Text(item.title).lineLimit(1)
                            Text(item.url).font(.caption).foregroundColor(.secondary).lineLimit(1)
                        }
                    }
                }
                .onDelete { model.history.remove(atOffsets: $0) }
            }
            .navigationTitle(model.t("history"))
            .toolbar {
                Button(model.t("deleteAll"), role: .destructive) { model.history = [] }
            }
        }
    }
}

struct BookmarksSheet: View {
    @EnvironmentObject var model: BrowserModel
    @Environment(\.dismiss) var dismiss
    var body: some View {
        NavigationStack {
            List {
                if model.bookmarks.isEmpty { Text(model.t("emptyBookmarks")) }
                ForEach(model.bookmarks) { item in
                    Button {
                        model.load(item.url); dismiss()
                    } label: {
                        VStack(alignment: .leading) {
                            Text(item.title).lineLimit(1)
                            Text(item.url).font(.caption).foregroundColor(.secondary).lineLimit(1)
                        }
                    }
                }
                .onDelete { model.bookmarks.remove(atOffsets: $0) }
            }
            .navigationTitle(model.t("bookmarks"))
        }
    }
}

struct FindSheet: View {
    @EnvironmentObject var model: BrowserModel
    @Environment(\.dismiss) var dismiss
    @State private var query = ""
    @State private var found: Bool?
    var body: some View {
        NavigationStack {
            Form {
                TextField(model.t("find"), text: $query)
                    .autocorrectionDisabled()
                Button(model.t("findNext")) {
                    Task { found = await model.findInPage(query) }
                }
                if let found {
                    Text(found ? "✓" : "—").foregroundColor(found ? .sfGreen : .sfRed)
                }
                Section(model.t("zoom")) {
                    HStack {
                        Button("−") { zoom(by: 0.8) }
                        Spacer()
                        Button("100%") { model.current?.webView.pageZoom = 1.0 }
                        Spacer()
                        Button("+") { zoom(by: 1.25) }
                    }
                    .font(.title3)
                }
            }
            .navigationTitle(model.t("find"))
            .toolbar { Button(model.t("findDone")) { dismiss() } }
        }
    }
    private func zoom(by factor: CGFloat) {
        guard let web = model.current?.webView else { return }
        web.pageZoom = min(max(web.pageZoom * factor, 0.25), 5.0)
    }
}

struct SettingsSheet: View {
    @EnvironmentObject var model: BrowserModel
    var body: some View {
        NavigationStack {
            Form {
                Section(model.t("language")) {
                    Picker(model.t("language"), selection: $model.settings.lang) {
                        ForEach(Lang.allCases, id: \.self) { lang in
                            Text(lang.displayName).tag(lang)
                        }
                    }
                    .pickerStyle(.menu)
                }
                Section {
                    Toggle(model.t("adblock"), isOn: $model.settings.adBlock)
                        .onChange(of: model.settings.adBlock) { _ in model.settingsChanged() }
                    Toggle(model.t("nightMode"), isOn: $model.settings.nightMode)
                    Picker(model.t("searchEngine"), selection: $model.settings.engine) {
                        ForEach(SearchEngine.allCases, id: \.self) { engine in
                            Text(engine.displayName).tag(engine)
                        }
                    }
                    Picker(model.t("restReminder"), selection: $model.settings.restMinutes) {
                        Text("Off").tag(0)
                        Text("1 h").tag(60)
                        Text("2 h").tag(120)
                        Text("4 h").tag(240)
                        Text("7 h").tag(420)
                    }
                    .onChange(of: model.settings.restMinutes) { _ in model.settingsChanged() }
                }
                Section {
                    Button(model.t("clearData"), role: .destructive) {
                        model.clearBrowsingData()
                    }
                }
                Section {
                    Text(model.t("donationNote")).font(.caption)
                }
            }
            .navigationTitle(model.t("settings"))
        }
    }
}

struct AssistantSheet: View {
    @EnvironmentObject var model: BrowserModel
    @State private var keyField = ""
    @State private var prompt = ""
    @State private var answer = ""
    @State private var busy = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker("Provider", selection: $model.settings.assistantProvider) {
                        ForEach(AssistantProvider.allCases, id: \.self) { p in
                            Text(p.displayName).tag(p)
                        }
                    }
                    TextField("Model", text: $model.settings.assistantModel)
                        .autocorrectionDisabled().textInputAutocapitalization(.never)
                    if model.settings.assistantProvider == .custom {
                        TextField("https://…/v1", text: $model.settings.customBase)
                            .autocorrectionDisabled().textInputAutocapitalization(.never)
                    }
                    SecureField(model.t("assistantKey"), text: $keyField)
                    Button(model.t("save")) {
                        if !keyField.isEmpty {
                            Keychain.set(keyField,
                                         for: Assistant.keychainKey(model.settings.assistantProvider))
                            keyField = ""
                        }
                    }
                    Text(maskedKey).font(.caption).foregroundColor(.secondary)
                }
                Section {
                    TextField(model.t("assistant"), text: $prompt, axis: .vertical)
                    Button(model.t("assistantSend")) { ask(prompt) }
                        .disabled(busy || prompt.isEmpty)
                    Button(model.t("summarize")) {
                        Task {
                            let text = await model.pageText()
                            ask("Summarize this page:\n\n" + text)
                        }
                    }
                    .disabled(busy)
                    Button(model.t("assistantTest")) { ask("Reply with: OK") }
                        .disabled(busy)
                    if busy { ProgressView() }
                    if !answer.isEmpty { Text(answer).textSelection(.enabled) }
                }
            }
            .navigationTitle(model.t("assistant"))
        }
    }

    private var maskedKey: String {
        guard let key = Keychain.get(Assistant.keychainKey(model.settings.assistantProvider)),
              key.count > 4 else { return "—" }
        return "••••" + String(key.suffix(4))
    }

    private func ask(_ text: String) {
        busy = true
        answer = ""
        let provider = model.settings.assistantProvider
        let modelName = model.settings.assistantModel.isEmpty
            ? provider.defaultModel : model.settings.assistantModel
        let base = model.settings.customBase
        Task {
            do {
                answer = try await Assistant.ask(provider: provider, model: modelName,
                                                 customBase: base, prompt: text)
            } catch {
                answer = error.localizedDescription
            }
            busy = false
        }
    }
}

struct TranslateSheet: View {
    @EnvironmentObject var model: BrowserModel
    @State private var result = ""
    @State private var busy = false
    var body: some View {
        NavigationStack {
            Form {
                Button(model.t("translate")) {
                    busy = true
                    Task {
                        var text = await model.selectedText()
                        if text.isEmpty { text = await model.pageText() }
                        result = (try? await Translator.translate(text, to: model.settings.lang)) ?? ""
                        busy = false
                    }
                }
                if busy { ProgressView() }
                if !result.isEmpty { Text(result).textSelection(.enabled) }
            }
            .navigationTitle(model.t("translate"))
        }
    }
}

struct ReaderSheet: View {
    @EnvironmentObject var model: BrowserModel
    @State private var text = ""
    var body: some View {
        NavigationStack {
            ScrollView {
                Text(text.isEmpty ? "…" : text)
                    .padding()
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .textSelection(.enabled)
            }
            .navigationTitle(model.t("reader"))
            .task { text = await model.pageText() }
        }
    }
}

struct SpeedSheet: View {
    @EnvironmentObject var model: BrowserModel
    @Environment(\.dismiss) var dismiss
    @State private var result: SpeedResult?
    @State private var busy = false
    var body: some View {
        NavigationStack {
            Form {
                Text(model.t("speedNote")).font(.caption)
                Button(model.t("speedStart")) {
                    busy = true
                    Task {
                        result = try? await SpeedTest.run()
                        busy = false
                    }
                }
                .disabled(busy)
                if busy { ProgressView() }
                if let result {
                    Text("Ping: \(Int(result.pingMs)) ms")
                    Text("↓ \(String(format: "%.1f", result.downMbps)) Mbps")
                    Text("↑ \(String(format: "%.1f", result.upMbps)) Mbps")
                }
                Button(model.t("openFast")) {
                    model.newTab(url: URL(string: "https://fast.com"))
                    dismiss()
                }
            }
            .navigationTitle(model.t("speedTest"))
        }
    }
}

struct ShieldSheet: View {
    @EnvironmentObject var model: BrowserModel
    @State private var pin = ""
    @State private var allowlistText = ""
    @State private var message = ""

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Text(model.settings.shield.enabled
                         ? model.t("safeShieldOn") : model.t("safeShieldOff"))
                        .foregroundColor(model.settings.shield.enabled ? .sfGreen : .secondary)
                    SecureField(model.t("enterPin"), text: $pin)
                        .keyboardType(.numberPad)
                }
                Section {
                    Toggle("Allowlist only", isOn: $model.settings.shield.allowlistOnly)
                    TextField("wikipedia.org, example.com", text: $allowlistText)
                        .autocorrectionDisabled().textInputAutocapitalization(.never)
                    Picker("Time limit", selection: $model.settings.shield.timeLimitMinutes) {
                        Text("Off").tag(0)
                        Text("30 min").tag(30)
                        Text("60 min").tag(60)
                        Text("120 min").tag(120)
                    }
                }
                Section {
                    if !model.settings.shield.enabled {
                        Button(model.t("safeShieldOn")) { enable() }
                    } else {
                        Button(model.t("safeShieldOff"), role: .destructive) { disable() }
                    }
                    if !message.isEmpty { Text(message).foregroundColor(.sfRed) }
                }
                Section {
                    // Honest limit, always visible — never claim 100%.
                    Text("Not 100% protection. Local lists cannot know every site, and a child can use another browser. Full protection also needs Screen Time / family DNS.")
                        .font(.caption)
                }
            }
            .navigationTitle(model.t("safeShield"))
            .onAppear {
                allowlistText = model.settings.shield.allowlist.joined(separator: ", ")
            }
        }
    }

    private func enable() {
        guard pin.count >= 4 else { message = model.t("enterPin"); return }
        SafeShield.setPIN(pin)
        model.settings.shield.allowlist = allowlistText
            .split(separator: ",")
            .map { $0.trimmingCharacters(in: .whitespaces).lowercased() }
            .filter { !$0.isEmpty }
        let minutes = model.settings.shield.timeLimitMinutes
        model.settings.shield.deadlineEpoch = minutes > 0
            ? Date().timeIntervalSince1970 + Double(minutes * 60) : 0
        model.settings.shield.enabled = true
        pin = ""
        message = ""
    }

    private func disable() {
        guard SafeShield.checkPIN(pin) else {
            message = model.t("wrongPin")
            return
        }
        model.settings.shield.enabled = false
        model.settings.shield.deadlineEpoch = 0
        pin = ""
        message = ""
    }
}

struct AboutSheet: View {
    @EnvironmentObject var model: BrowserModel
    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    HStack(spacing: 0) {
                        Text("S").font(.largeTitle.bold()).foregroundColor(.sfGreen)
                        Text("F").font(.largeTitle.bold()).foregroundColor(.sfRed)
                        Text(" Surf").font(.largeTitle.bold())
                    }
                    Text(model.t("aboutText"))
                    Text(model.t("donationNote")).font(.caption)
                    Text("الأمان والوظائف الأساسية مجانية دائماً")
                        .font(.headline)
                }
                .padding()
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .navigationTitle(model.t("about"))
        }
    }
}
