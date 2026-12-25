import SwiftUI
import WebKit
import UIKit

// SF identity: white / green / red.
extension Color {
    static let sfGreen = Color(red: 0.0, green: 0.65, blue: 0.40)
    static let sfRed = Color(red: 0.85, green: 0.10, blue: 0.27)
}

struct WebTabView: UIViewRepresentable {
    let tab: BrowserTab
    func makeUIView(context: Context) -> WKWebView { tab.webView }
    func updateUIView(_ uiView: WKWebView, context: Context) {}
}

struct ShareSheet: UIViewControllerRepresentable {
    let items: [Any]
    func makeUIViewController(context: Context) -> UIActivityViewController {
        UIActivityViewController(activityItems: items, applicationActivities: nil)
    }
    func updateUIViewController(_ vc: UIActivityViewController, context: Context) {}
}

enum SheetKind: String, Identifiable {
    case menu, history, bookmarks, settings, assistant, translate, reader
    case speed, shield, about, find
    var id: String { rawValue }
}

struct ContentView: View {
    @EnvironmentObject var model: BrowserModel
    @State private var address = ""
    @State private var sheet: SheetKind?
    @FocusState private var addressFocused: Bool

    var body: some View {
        VStack(spacing: 0) {
            tabStrip
            addressBar
            if let tab = model.current, tab.progress > 0, tab.progress < 1 {
                ProgressView(value: tab.progress).tint(.sfGreen)
            }
            if model.httpWarning {
                Text(model.t("httpWarning"))
                    .font(.caption).foregroundColor(.white)
                    .frame(maxWidth: .infinity).padding(6).background(Color.sfRed)
            }
            ZStack {
                if let tab = model.current {
                    if tab.urlString.isEmpty || tab.urlString == "about:blank" {
                        homeView
                    } else {
                        WebTabView(tab: tab)
                    }
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            bottomBar
        }
        .environment(\.layoutDirection, model.settings.lang.isRTL ? .rightToLeft : .leftToRight)
        .preferredColorScheme(model.settings.nightMode ? .dark : nil)
        .sheet(item: $sheet) { kind in sheetView(kind) }
        .sheet(isPresented: Binding(
            get: { model.shareItems != nil },
            set: { if !$0 { model.shareItems = nil } })) {
            if let items = model.shareItems { ShareSheet(items: items) }
        }
        .alert(model.jsAlert?.message ?? "", isPresented: Binding(
            get: { model.jsAlert != nil },
            set: { if !$0 { model.jsAlert?.handler(); model.jsAlert = nil } })) {
            Button("OK") { model.jsAlert?.handler(); model.jsAlert = nil }
        }
        .alert(model.mediaPermission?.host ?? "", isPresented: Binding(
            get: { model.mediaPermission != nil },
            set: { if !$0 { model.mediaPermission?.handler(false); model.mediaPermission = nil } })) {
            Button(model.t("cancel"), role: .cancel) {
                model.mediaPermission?.handler(false); model.mediaPermission = nil
            }
            Button("OK") { model.mediaPermission?.handler(true); model.mediaPermission = nil }
        } message: {
            Text("Camera / microphone")
        }
        .overlay(alignment: .bottom) {
            if let toast = model.toast {
                Text(toast)
                    .font(.subheadline).foregroundColor(.white)
                    .padding(.horizontal, 16).padding(.vertical, 10)
                    .background(Color.black.opacity(0.85)).cornerRadius(20)
                    .padding(.bottom, 70)
                    .onAppear {
                        DispatchQueue.main.asyncAfter(deadline: .now() + 3) {
                            if model.toast == toast { model.toast = nil }
                        }
                    }
            }
        }
        .onChange(of: model.current?.urlString) { new in
            if !addressFocused { address = new ?? "" }
        }
    }

    // Top tab strip, Chrome-style — no space-eating sidebar.
    private var tabStrip: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 6) {
                ForEach(Array(model.tabs.enumerated()), id: \.element.id) { index, tab in
                    HStack(spacing: 4) {
                        if tab.isPrivate {
                            Image(systemName: "eyeglasses").font(.caption2)
                        }
                        Text(tab.title.isEmpty ? "SF Surf" : tab.title)
                            .font(.caption).lineLimit(1)
                        Button {
                            model.closeTab(at: index)
                        } label: {
                            Image(systemName: "xmark").font(.caption2)
                        }
                        .accessibilityLabel(model.t("closeTab"))
                    }
                    .padding(.horizontal, 10).padding(.vertical, 6)
                    .background(index == model.currentIndex
                                ? Color.sfGreen.opacity(0.18) : Color.gray.opacity(0.12))
                    .cornerRadius(14)
                    .onTapGesture { model.currentIndex = index }
                }
                Button {
                    model.newTab(url: nil)
                } label: {
                    Image(systemName: "plus")
                }
                .accessibilityLabel(model.t("newTab"))
            }
            .padding(.horizontal, 8).padding(.vertical, 6)
        }
    }

    private var addressBar: some View {
        HStack(spacing: 8) {
            Text("S").font(.title3.bold()).foregroundColor(.sfGreen)
            Text("F").font(.title3.bold()).foregroundColor(.sfRed)
            TextField(model.t("hint"), text: $address)
                .textFieldStyle(.roundedBorder)
                .keyboardType(.webSearch)
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                .focused($addressFocused)
                .onSubmit { model.load(address) }
            Button {
                model.toggleBookmark()
            } label: {
                Image(systemName: model.currentIsBookmarked ? "star.fill" : "star")
                    .foregroundColor(model.currentIsBookmarked ? .sfRed : .primary)
            }
            .accessibilityLabel(model.t("bookmarks"))
        }
        .padding(.horizontal, 10).padding(.vertical, 4)
    }

    private var homeView: some View {
        VStack(spacing: 14) {
            HStack(spacing: 0) {
                Text("S").font(.system(size: 64, weight: .bold)).foregroundColor(.sfGreen)
                Text("F").font(.system(size: 64, weight: .bold)).foregroundColor(.sfRed)
                Text(" Surf").font(.system(size: 44, weight: .bold))
            }
            Text(model.t("welcome")).font(.title3.bold())
            Text(model.t("welcomeSub")).foregroundColor(.secondary)
            Text(model.t("prototypeNote")).font(.caption).foregroundColor(.sfRed)
            HStack(spacing: 18) {
                ForEach([("Google", "https://www.google.com"),
                         ("YouTube", "https://www.youtube.com"),
                         ("Wikipedia", "https://www.wikipedia.org"),
                         ("ORNBUZZ", "https://ornbuzz.com")], id: \.0) { name, url in
                    Button(name) { model.load(url) }
                        .buttonStyle(.bordered)
                }
            }
        }
        .padding()
    }

    private var bottomBar: some View {
        HStack {
            Button { model.current?.webView.goBack() } label: {
                Image(systemName: "chevron.backward")
            }
            .disabled(!(model.current?.canGoBack ?? false))
            .accessibilityLabel(model.t("back"))
            Spacer()
            Button { model.current?.webView.goForward() } label: {
                Image(systemName: "chevron.forward")
            }
            .disabled(!(model.current?.canGoForward ?? false))
            .accessibilityLabel(model.t("forward"))
            Spacer()
            Button { model.current?.webView.reload() } label: {
                Image(systemName: "arrow.clockwise")
            }
            .accessibilityLabel(model.t("reload"))
            Spacer()
            Button { sheet = .menu } label: {
                Image(systemName: "ellipsis")
            }
            .accessibilityLabel(model.t("menu"))
        }
        .font(.title3)
        .padding(.horizontal, 28).padding(.vertical, 10)
    }

    @ViewBuilder
    private func sheetView(_ kind: SheetKind) -> some View {
        switch kind {
        case .menu: MenuSheet(open: { sheet = $0 })
        case .history: HistorySheet()
        case .bookmarks: BookmarksSheet()
        case .settings: SettingsSheet()
        case .assistant: AssistantSheet()
        case .translate: TranslateSheet()
        case .reader: ReaderSheet()
        case .speed: SpeedSheet()
        case .shield: ShieldSheet()
        case .about: AboutSheet()
        case .find: FindSheet()
        }
    }
}
