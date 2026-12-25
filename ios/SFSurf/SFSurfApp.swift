import SwiftUI

/// SF Surf for iOS — first source prototype (0.1.0).
/// Developed by Fouad, an Algerian developer. Non-profit.
/// Engine: Apple WKWebView (WebKit) — iOS allows no other browser engine.
/// NOT yet compiled/tested on a real iPhone and NOT on the App Store:
/// that needs a Mac with Xcode and an Apple Developer account.
@main
struct SFSurfApp: App {
    @StateObject private var model = BrowserModel()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(model)
        }
    }
}
