import Foundation
import CryptoKit

/// Safe Shield — parent-controlled child protection, first slice like
/// Windows 0.1.42. Honest limits, shown in the UI: NOT 100% protection,
/// local lists cannot know every site, a child can use another browser,
/// full protection also needs family DNS / Screen Time controls.
/// PIN is stored as a salted SHA-256 hash in the Keychain — a deterrent,
/// not encryption of browsing data.
struct SafeShieldConfig: Codable {
    var enabled = false
    var allowlistOnly = false
    var allowlist: [String] = []          // e.g. ["wikipedia.org"]
    var timeLimitMinutes: Int = 60        // 0 = no limit
    var deadlineEpoch: Double = 0         // persisted so restart keeps the limit
}

enum SafeShield {
    private static let pinKey = "safeshield.pin.hash"

    static func hashPIN(_ pin: String) -> String {
        let digest = SHA256.hash(data: Data("sf-surf-shield:\(pin)".utf8))
        return digest.map { String(format: "%02x", $0) }.joined()
    }

    static func setPIN(_ pin: String) { Keychain.set(hashPIN(pin), for: pinKey) }
    static var hasPIN: Bool { Keychain.get(pinKey) != nil }
    static func checkPIN(_ pin: String) -> Bool {
        guard let stored = Keychain.get(pinKey) else { return false }
        return stored == hashPIN(pin)
    }

    /// Small local category list (host keywords). Deliberately modest and
    /// labelled as such — not a maintained commercial filter database.
    static let categoryKeywords = [
        "porn", "xxx", "adult", "sex", "casino", "betting", "poker", "gambling",
    ]
    static let categoryHosts = [
        "pornhub.com", "xvideos.com", "xnxx.com", "redtube.com", "youporn.com",
        "bet365.com", "1xbet.com", "stake.com", "pokerstars.com",
    ]

    static func hostMatches(_ host: String, _ list: [String]) -> Bool {
        let h = host.lowercased()
        return list.contains { h == $0 || h.hasSuffix("." + $0) }
    }

    /// Returns true when navigation to `url` must be stopped before load.
    static func shouldBlock(url: URL, config: SafeShieldConfig, now: Date = Date()) -> Bool {
        guard config.enabled, let host = url.host?.lowercased() else { return false }
        if config.timeLimitMinutes > 0, config.deadlineEpoch > 0,
           now.timeIntervalSince1970 > config.deadlineEpoch {
            return true // time up: everything blocked until parent re-enables
        }
        if hostMatches(host, config.allowlist) { return false }
        if config.allowlistOnly {
            let searchHosts = ["duckduckgo.com", "google.com", "bing.com"]
            return !hostMatches(host, searchHosts)
        }
        if hostMatches(host, categoryHosts) { return true }
        return categoryKeywords.contains { host.contains($0) }
    }

    /// Force safe search on the big engines, like Windows Safe Shield.
    static func safeSearchURL(_ url: URL) -> URL {
        guard var comps = URLComponents(url: url, resolvingAgainstBaseURL: false),
              let host = comps.host?.lowercased() else { return url }
        var items = comps.queryItems ?? []
        func set(_ name: String, _ value: String) {
            items.removeAll { $0.name == name }
            items.append(URLQueryItem(name: name, value: value))
        }
        if host.contains("google.") { set("safe", "active") }
        else if host.contains("bing.com") { set("adlt", "strict") }
        else if host.contains("duckduckgo.com") { set("kp", "1") }
        else { return url }
        comps.queryItems = items
        return comps.url ?? url
    }
}
