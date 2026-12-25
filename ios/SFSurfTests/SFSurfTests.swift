import XCTest
@testable import SFSurf

final class SFSurfTests: XCTestCase {
    func testAddressResolve() {
        XCTAssertEqual(AddressInput.resolve("example.com", engine: .duckduckgo)?.absoluteString,
                       "https://example.com")
        XCTAssertEqual(AddressInput.resolve("https://ornbuzz.com", engine: .duckduckgo)?.absoluteString,
                       "https://ornbuzz.com")
        let search = AddressInput.resolve("sf surf browser", engine: .duckduckgo)
        XCTAssertTrue(search?.absoluteString.contains("duckduckgo.com") == true)
    }

    func testContentRulesJSONIsValid() throws {
        let json = ContentBlocker.rulesJSON()
        let parsed = try JSONSerialization.jsonObject(with: Data(json.utf8)) as? [[String: Any]]
        XCTAssertEqual(parsed?.count, ContentBlocker.blockHosts.count)
        XCTAssertTrue(ContentBlocker.isBlockedHost("ads.doubleclick.net"))
        XCTAssertFalse(ContentBlocker.isBlockedHost("wikipedia.org"))
    }

    func testSafeShield() {
        var config = SafeShieldConfig()
        config.enabled = true
        XCTAssertTrue(SafeShield.shouldBlock(url: URL(string: "https://www.pornhub.com")!,
                                             config: config))
        XCTAssertFalse(SafeShield.shouldBlock(url: URL(string: "https://www.wikipedia.org")!,
                                              config: config))
        config.allowlistOnly = true
        config.allowlist = ["wikipedia.org"]
        XCTAssertFalse(SafeShield.shouldBlock(url: URL(string: "https://fr.wikipedia.org")!,
                                              config: config))
        XCTAssertTrue(SafeShield.shouldBlock(url: URL(string: "https://example.com")!,
                                             config: config))
        XCTAssertNotEqual(SafeShield.hashPIN("1234"), SafeShield.hashPIN("1235"))
    }

    func testSafeSearchRewrite() {
        let url = SafeShield.safeSearchURL(URL(string: "https://www.google.com/search?q=test")!)
        XCTAssertTrue(url.absoluteString.contains("safe=active"))
    }

    func testLanguageParity() {
        let reference = Set((L10n.table[.en] ?? [:]).keys)
        for lang in Lang.allCases {
            XCTAssertEqual(Set((L10n.table[lang] ?? [:]).keys), reference,
                           "Missing keys for \(lang.rawValue)")
        }
    }
}
