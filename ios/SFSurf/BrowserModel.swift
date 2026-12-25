import Foundation
import WebKit
import SwiftUI
import UIKit
import UserNotifications

struct HistoryItem: Codable, Identifiable {
    var id = UUID()
    var title: String
    var url: String
    var date: Date
}

struct Settings: Codable {
    var lang: Lang = .ar
    var adBlock = true
    var engine: SearchEngine = .duckduckgo
    var nightMode = false
    var restMinutes = 240          // 0 = off; default 4h like Windows
    var restoreSession = true
    var assistantProvider: AssistantProvider = .gemini
    var assistantModel = ""
    var customBase = ""
    var shield = SafeShieldConfig()
}

final class BrowserTab: ObservableObject, Identifiable {
    let id = UUID()
    let isPrivate: Bool
    let webView: WKWebView
    @Published var title = "SF Surf"
    @Published var urlString = ""
    @Published var canGoBack = false
    @Published var canGoForward = false
    @Published var progress: Double = 0
    private var observations: [NSKeyValueObservation] = []

    init(isPrivate: Bool, delegate: BrowserModel) {
        self.isPrivate = isPrivate
        let config = WKWebViewConfiguration()
        // Private tabs: real isolation via a non-persistent data store,
        // wiped when the tab closes. Private is not anonymity (labelled in UI).
        config.websiteDataStore = isPrivate ? .nonPersistent() : .default()
        config.allowsInlineMediaPlayback = true
        config.mediaTypesRequiringUserActionForPlayback = .all // block autoplay
        config.preferences.javaScriptCanOpenWindowsAutomatically = false
        config.upgradeKnownHostsToHTTPS = true
        self.webView = WKWebView(frame: .zero, configuration: config)
        webView.allowsBackForwardNavigationGestures = true
        webView.navigationDelegate = delegate
        webView.uiDelegate = delegate
        observations = [
            webView.observe(\.title) { [weak self] w, _ in
                DispatchQueue.main.async { self?.title = w.title ?? "SF Surf" }
            },
            webView.observe(\.url) { [weak self] w, _ in
                DispatchQueue.main.async { self?.urlString = w.url?.absoluteString ?? "" }
            },
            webView.observe(\.canGoBack) { [weak self] w, _ in
                DispatchQueue.main.async { self?.canGoBack = w.canGoBack }
            },
            webView.observe(\.canGoForward) { [weak self] w, _ in
                DispatchQueue.main.async { self?.canGoForward = w.canGoForward }
            },
            webView.observe(\.estimatedProgress) { [weak self] w, _ in
                DispatchQueue.main.async { self?.progress = w.estimatedProgress }
            },
        ]
    }
}

final class BrowserModel: NSObject, ObservableObject {
    @Published var tabs: [BrowserTab] = []
    @Published var currentIndex = 0
    @Published var settings = Settings() { didSet { saveSettings() } }
    @Published var history: [HistoryItem] = []
    @Published var bookmarks: [HistoryItem] = []
    @Published var toast: String?
    @Published var blockedMainFrameCount = 0
    @Published var httpWarning = false
    @Published var shareItems: [Any]?
    @Published var jsAlert: (message: String, handler: () -> Void)?
    @Published var mediaPermission: (host: String, handler: (Bool) -> Void)?

    var current: BrowserTab? { tabs.indices.contains(currentIndex) ? tabs[currentIndex] : nil }
    func t(_ key: String) -> String { L10n.t(settings.lang, key) }

    private var downloadDestinations: [ObjectIdentifier: URL] = [:]
    private var restTimer: Timer?
    private var sessionStart = Date()

    override init() {
        super.init()
        loadSettings()
        history = Self.loadJSON("history.json") ?? []
        bookmarks = Self.loadJSON("bookmarks.json") ?? []
        let restored = settings.restoreSession
            ? (UserDefaults.standard.stringArray(forKey: "session.urls") ?? []) : []
        if restored.isEmpty {
            newTab(url: nil)
        } else {
            for s in restored.prefix(30) { newTab(url: URL(string: s), select: false) }
            currentIndex = 0
        }
        Task { await applyContentRules() }
        startRestTimer()
    }

    // MARK: Tabs

    func newTab(url: URL?, isPrivate: Bool = false, select: Bool = true) {
        let tab = BrowserTab(isPrivate: isPrivate, delegate: self)
        tabs.append(tab)
        if select { currentIndex = tabs.count - 1 }
        if let url { tab.webView.load(URLRequest(url: url)) }
        Task { await applyContentRules() }
        saveSession()
    }

    func closeTab(at index: Int) {
        guard tabs.indices.contains(index) else { return }
        tabs[index].webView.stopLoading()
        tabs.remove(at: index)
        if tabs.isEmpty { newTab(url: nil); return }
        currentIndex = min(currentIndex, tabs.count - 1)
        saveSession()
    }

    func load(_ raw: String) {
        guard let tab = current,
              var url = AddressInput.resolve(raw, engine: settings.engine) else { return }
        if settings.shield.enabled { url = SafeShield.safeSearchURL(url) }
        tab.webView.load(URLRequest(url: url))
    }

    func goHome() { current?.webView.load(URLRequest(url: URL(string: "about:blank")!)) }

    private func saveSession() {
        let urls = tabs.filter { !$0.isPrivate }.map { $0.urlString }.filter { !$0.isEmpty }
        UserDefaults.standard.set(urls, forKey: "session.urls")
    }

    // MARK: Content rules (ad/tracker blocking)

    func applyContentRules() async {
        let list = settings.adBlock ? await ContentBlocker.compile() : nil
        await MainActor.run {
            for tab in tabs {
                tab.webView.configuration.userContentController.removeAllContentRuleLists()
                if let list {
                    tab.webView.configuration.userContentController.add(list)
                }
            }
        }
    }

    // MARK: History / bookmarks (local files only, private tabs excluded)

    private func recordHistory(tab: BrowserTab) {
        guard !tab.isPrivate, let url = tab.webView.url,
              ["http", "https"].contains(url.scheme ?? "") else { return }
        history.removeAll { $0.url == url.absoluteString }
        history.insert(HistoryItem(title: tab.title, url: url.absoluteString, date: Date()), at: 0)
        history = Array(history.prefix(500))
        Self.saveJSON(history, "history.json")
    }

    var currentIsBookmarked: Bool {
        guard let url = current?.webView.url?.absoluteString else { return false }
        return bookmarks.contains { $0.url == url }
    }

    func toggleBookmark() {
        guard let tab = current, !tab.isPrivate,
              let url = tab.webView.url?.absoluteString else { return }
        if let i = bookmarks.firstIndex(where: { $0.url == url }) {
            bookmarks.remove(at: i)
        } else {
            bookmarks.insert(HistoryItem(title: tab.title, url: url, date: Date()), at: 0)
        }
        Self.saveJSON(bookmarks, "bookmarks.json")
    }

    func clearBrowsingData() {
        history = []
        Self.saveJSON(history, "history.json")
        let types = WKWebsiteDataStore.allWebsiteDataTypes()
        WKWebsiteDataStore.default().removeData(ofTypes: types,
                                                modifiedSince: .distantPast) { [weak self] in
            DispatchQueue.main.async { self?.toast = self?.t("clearDataDone") }
        }
    }

    // MARK: Page tools

    func pageText() async -> String {
        guard let tab = current else { return "" }
        let result = try? await tab.webView.evaluateJavaScript(
            "document.body ? document.body.innerText.slice(0, 12000) : ''")
        return result as? String ?? ""
    }

    func selectedText() async -> String {
        guard let tab = current else { return "" }
        let result = try? await tab.webView.evaluateJavaScript(
            "window.getSelection ? window.getSelection().toString() : ''")
        return result as? String ?? ""
    }

    func findInPage(_ text: String) async -> Bool {
        guard let tab = current, !text.isEmpty else { return false }
        let config = WKFindConfiguration()
        config.wraps = true
        let result = try? await tab.webView.find(text, configuration: config)
        return result?.matchFound ?? false
    }

    func screenshot() async {
        guard let tab = current else { return }
        if let image = try? await tab.webView.takeSnapshot(configuration: nil) {
            await MainActor.run { shareItems = [image] }
        }
    }

    // MARK: Rest reminder (local timer only, no data collection)

    private func startRestTimer() {
        restTimer?.invalidate()
        guard settings.restMinutes > 0 else { return }
        let interval = TimeInterval(settings.restMinutes * 60)
        restTimer = Timer.scheduledTimer(withTimeInterval: interval, repeats: true) { [weak self] _ in
            guard let self else { return }
            self.toast = self.t("restMessage")
            let content = UNMutableNotificationContent()
            content.title = "SF Surf"
            content.body = self.t("restMessage")
            let request = UNNotificationRequest(identifier: UUID().uuidString,
                                                content: content, trigger: nil)
            UNUserNotificationCenter.current().add(request)
        }
    }

    func settingsChanged() {
        Task { await applyContentRules() }
        startRestTimer()
    }

    // MARK: Persistence helpers

    private func loadSettings() {
        if let data = UserDefaults.standard.data(forKey: "settings.json"),
           let decoded = try? JSONDecoder().decode(Settings.self, from: data) {
            settings = decoded
        }
    }

    private func saveSettings() {
        if let data = try? JSONEncoder().encode(settings) {
            UserDefaults.standard.set(data, forKey: "settings.json")
        }
    }

    private static func fileURL(_ name: String) -> URL {
        let dir = FileManager.default.urls(for: .applicationSupportDirectory,
                                           in: .userDomainMask)[0]
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent(name)
    }

    private static func loadJSON<T: Decodable>(_ name: String) -> T? {
        guard let data = try? Data(contentsOf: fileURL(name)) else { return nil }
        return try? JSONDecoder().decode(T.self, from: data)
    }

    private static func saveJSON<T: Encodable>(_ value: T, _ name: String) {
        if let data = try? JSONEncoder().encode(value) {
            try? data.write(to: fileURL(name), options: .atomic)
        }
    }
}

// MARK: - Navigation policy: Safe Shield, ad hosts, HTTP warning, downloads

extension BrowserModel: WKNavigationDelegate {
    func webView(_ webView: WKWebView,
                 decidePolicyFor navigationAction: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard let url = navigationAction.request.url else {
            decisionHandler(.allow); return
        }
        if let scheme = url.scheme?.lowercased(),
           !["http", "https", "about", "data", "blob"].contains(scheme) {
            // tel:, mailto:, app links — hand to iOS, never load silently.
            UIApplication.shared.open(url)
            decisionHandler(.cancel)
            return
        }
        if settings.shield.enabled,
           SafeShield.shouldBlock(url: url, config: settings.shield) {
            toast = t("blockedByShield")
            decisionHandler(.cancel)
            return
        }
        if settings.adBlock, navigationAction.targetFrame?.isMainFrame == true,
           let host = url.host, ContentBlocker.isBlockedHost(host) {
            blockedMainFrameCount += 1
            decisionHandler(.cancel)
            return
        }
        if navigationAction.shouldPerformDownload {
            decisionHandler(.download)
            return
        }
        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView,
                 decidePolicyFor navigationResponse: WKNavigationResponse,
                 decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
        if !navigationResponse.canShowMIMEType {
            decisionHandler(.download)
        } else {
            decisionHandler(.allow)
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        httpWarning = webView.url?.scheme?.lowercased() == "http"
        if let tab = tabs.first(where: { $0.webView === webView }) {
            recordHistory(tab: tab)
        }
        saveSession()
    }

    func webView(_ webView: WKWebView,
                 didReceive challenge: URLAuthenticationChallenge,
                 completionHandler: @escaping (URLSession.AuthChallengeDisposition, URLCredential?) -> Void) {
        // Never bypass TLS errors. Default handling = cancel on bad certs.
        completionHandler(.performDefaultHandling, nil)
    }

    // Downloads: WKDownload (iOS 14.5+). Honest limit: no professional
    // pause/resume manager like a desktop browser; files land in the app's
    // Documents/Downloads and are offered through the share sheet.
    func webView(_ webView: WKWebView, navigationAction: WKNavigationAction,
                 didBecome download: WKDownload) {
        download.delegate = self
    }

    func webView(_ webView: WKWebView, navigationResponse: WKNavigationResponse,
                 didBecome download: WKDownload) {
        download.delegate = self
    }
}

extension BrowserModel: WKDownloadDelegate {
    func download(_ download: WKDownload,
                  decideDestinationUsing response: URLResponse,
                  suggestedFilename: String,
                  completionHandler: @escaping (URL?) -> Void) {
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let dir = docs.appendingPathComponent("Downloads", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        var dest = dir.appendingPathComponent(suggestedFilename)
        var counter = 1
        while FileManager.default.fileExists(atPath: dest.path) {
            let base = (suggestedFilename as NSString).deletingPathExtension
            let ext = (suggestedFilename as NSString).pathExtension
            dest = dir.appendingPathComponent(ext.isEmpty ? "\(base)-\(counter)"
                                                           : "\(base)-\(counter).\(ext)")
            counter += 1
        }
        downloadDestinations[ObjectIdentifier(download)] = dest
        completionHandler(dest)
    }

    func downloadDidFinish(_ download: WKDownload) {
        toast = t("downloadDone")
        if let dest = downloadDestinations.removeValue(forKey: ObjectIdentifier(download)) { shareItems = [dest] }
    }

    func download(_ download: WKDownload, didFailWithError error: Error,
                  resumeData: Data?) {
        toast = t("downloadFailed")
    }
}

// MARK: - UI delegate: new windows, JS panels, media permission (deny default)

extension BrowserModel: WKUIDelegate {
    func webView(_ webView: WKWebView,
                 createWebViewWith configuration: WKWebViewConfiguration,
                 for navigationAction: WKNavigationAction,
                 windowFeatures: WKWindowFeatures) -> WKWebView? {
        // target=_blank opens a real new SF Surf tab (private stays private).
        let isPrivate = tabs.first(where: { $0.webView === webView })?.isPrivate ?? false
        newTab(url: navigationAction.request.url, isPrivate: isPrivate)
        return nil
    }

    func webView(_ webView: WKWebView, runJavaScriptAlertPanelWithMessage message: String,
                 initiatedByFrame frame: WKFrameInfo,
                 completionHandler: @escaping () -> Void) {
        jsAlert = (message, completionHandler)
    }

    func webView(_ webView: WKWebView,
                 requestMediaCapturePermissionFor origin: WKSecurityOrigin,
                 initiatedByFrame frame: WKFrameInfo,
                 type: WKMediaCaptureType,
                 decisionHandler: @escaping (WKPermissionDecision) -> Void) {
        // Deny by default; ask the user once, like درع on Windows.
        mediaPermission = (origin.host) { allowed in
            decisionHandler(allowed ? .grant : .deny)
        }
    }
}
