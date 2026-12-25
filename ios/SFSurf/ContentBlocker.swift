import Foundation
import WebKit

/// Ad/tracker blocking on iOS = WKContentRuleList (Apple's content-blocker
/// rules). Honest limits: host-based only, not 100%, no YouTube-ad promise,
/// and WebKit does NOT report how many subresources a rule blocked — so
/// SF Surf only counts main-frame navigations it stops itself.
enum ContentBlocker {
    /// Same curated host list as Android 0.1.1 (suffix match there,
    /// url-filter regex here).
    static let blockHosts: [String] = [
        "doubleclick.net", "googlesyndication.com", "googleadservices.com",
        "google-analytics.com", "googletagmanager.com", "adservice.google.com",
        "facebook.net", "connect.facebook.net", "analytics.twitter.com",
        "ads.twitter.com", "amazon-adsystem.com", "adnxs.com", "adsrvr.org",
        "criteo.com", "criteo.net", "taboola.com", "outbrain.com",
        "scorecardresearch.com", "quantserve.com", "hotjar.com",
        "mixpanel.com", "segment.io", "amplitude.com", "fullstory.com",
        "moatads.com", "rubiconproject.com", "pubmatic.com", "openx.net",
        "casalemedia.com", "smartadserver.com", "teads.tv", "yieldmo.com",
        "sharethrough.com", "media.net", "zedo.com", "adcolony.com",
        "applovin.com", "unityads.unity3d.com", "vungle.com", "chartbeat.com",
        "newrelic.com", "nr-data.net", "sentry.io", "bugsnag.com",
        "mc.yandex.ru", "clarity.ms", "bat.bing.com",
        "ads.linkedin.com", "snap.licdn.com", "analytics.tiktok.com",
        "ads.tiktok.com", "ct.pinterest.com",
    ]

    static func isBlockedHost(_ host: String) -> Bool {
        let h = host.lowercased()
        return blockHosts.contains { h == $0 || h.hasSuffix("." + $0) }
    }

    /// WebKit content-rule JSON. Kept pure so it can be unit-tested
    /// without a device.
    static func rulesJSON(hosts: [String] = blockHosts) -> String {
        let rules: [[String: Any]] = hosts.map { host in
            let escaped = host.replacingOccurrences(of: ".", with: "\\.")
            return [
                "trigger": [
                    "url-filter": "^https?://([^/]+\\.)?\(escaped)([:/]|$)",
                    "load-type": ["third-party"],
                ],
                "action": ["type": "block"],
            ]
        }
        let data = (try? JSONSerialization.data(withJSONObject: rules)) ?? Data("[]".utf8)
        return String(data: data, encoding: .utf8) ?? "[]"
    }

    private static var cached: WKContentRuleList?

    static func compile() async -> WKContentRuleList? {
        if let cached { return cached }
        let list = try? await WKContentRuleListStore.default()
            .compileContentRuleList(forIdentifier: "sf-surf-ads-v1",
                                    encodedContentRuleList: rulesJSON())
        cached = list
        return list
    }
}
