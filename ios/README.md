# SF Surf for iOS — source prototype 0.1.0

**طوّره فؤاد، من الجزائر** — Developed by Fouad, from Algeria.
Non-profit: no ads, no tracking, no data selling. Security and core
features are always free — **الأمان والوظائف الأساسية مجانية دائماً**.

> ⚠️ **Honest status:** this is **source code only**. It has **not** been
> compiled, signed, or tested on a real iPhone yet, and it is **not on the
> App Store**. That requires a Mac with Xcode and an Apple Developer
> account ($99/year — not paid, nothing submitted). Do not call any
> feature below "working" until Fouad tests it on a real iPhone.

Engine: **Apple WKWebView (WebKit)** — iOS allows no other browser engine
for App Store browsers (no Chromium, no Gecko, no SF Quantum Engine inside
an iOS app). SwiftUI interface, white/green/red identity, top tabs.

## Features in the source (all of them, as far as iOS honestly allows)

| Feature | iOS source | Honest limit |
|---|---|---|
| Top tabs (new/close/switch), session restore | ✅ | Tab sleeping/memory is managed by WebKit, not us |
| Private tabs | ✅ non-persistent data store | Private ≠ anonymity (labelled) |
| Address/search bar, back/forward/reload, gestures | ✅ | — |
| History, bookmarks (local files only) | ✅ | No sync yet (same as Windows/Android) |
| Find in page, zoom 25%–500% | ✅ | — |
| Ad/tracker blocking | ✅ `WKContentRuleList`, same host list as Android | Host-based, **not 100%**, no YouTube-ad promise; WebKit does not report subresource block counts, only main-frame stops are counted |
| Safe Shield (PIN, allowlist, categories, safe search, time limit) | ✅ | **Not 100%**; local lists; another browser bypasses it; needs Screen Time/family DNS too. PIN = salted hash in Keychain, a deterrent |
| Assistant BYOK (Claude/Gemini/ChatGPT/custom) | ✅ key in iOS Keychain, header-only | User's own key and bill; nothing sent without pressing send |
| Translation | ✅ free MyMemory on press (selection or page text) | No live subtitle overlay like Windows; MyMemory limits/quality |
| Reader mode | ✅ extracted page text | Simple text extraction, not a full readability engine |
| Screenshot | ✅ `takeSnapshot` + share sheet | Visible part only |
| Share / copy link | ✅ | — |
| Downloads | ✅ `WKDownload` → Documents/Downloads + share | **No pause/resume manager**; iOS background download guarantees are limited |
| Speed test | ✅ on press vs speed.cloudflare.com, data use disclosed; Fast.com external link | Fast.com has no public API — link only, never faked |
| Rest reminder | ✅ local timer + local notification | Counts app-open time, not whole-phone use |
| Night mode, settings, clear data | ✅ | — |
| Permissions (camera/mic) | ✅ deny-by-default prompt per site request | Location goes through iOS system permission; notifications need user opt-in |
| HTTP warning banner | ✅ | Warning only, page still loads |
| 7 languages ar(RTL)/fr/en/zh/es/de/tr | ✅ instant switch, key parity unit-tested | — |
| Donation | ❌ **no button in-app** | App Store rules restrict external payments/donations in-app; adding the Stripe coffee link risks rejection. Decide with Apple guideline 3.1.1 / nonprofit fundraising rules before any submission |
| Extensions | ❌ | Chrome extensions impossible on iOS. Safari Web Extensions are a separate target for Safari, not this browser — not included |
| Default browser | ❌ not included | Needs Apple's `com.apple.developer.web-browser` entitlement approval |
| Built-in VPN | ❌ not included, never faked | Needs NetworkExtension entitlement + real servers/provider |
| Self-updates | ❌ | App Store only; in-app binary updates are forbidden by Apple |
| Background browsing | ❌ | iOS suspends apps; no background tabs/downloads promise |
| Assistant CMD/console flash | n/a | Nothing of the sort exists on iOS |

## Build it (needs a Mac)

1. Install Xcode 16+ from the Mac App Store (free).
2. Open `ios/SFSurf.xcodeproj`.
3. Select the **SFSurf** target → Signing & Capabilities → choose your
   Apple ID team (a free personal team runs on your own iPhone for 7 days;
   App Store/TestFlight distribution needs the paid Developer Program).
4. Add the app icon PNGs into `SFSurf/Assets.xcassets/AppIcon.appiconset`
   (slots are declared; the SF green/red icon art must be dropped in —
   binary PNGs are not pushed through the GitHub connector).
5. Run on a real iPhone, then run the unit tests (`SFSurfTests`):
   address resolution, content-rule JSON, Safe Shield, safe-search
   rewrite, 7-language key parity.

Minimum iOS: **16.0**. Bundle ID: `com.sfsurf.browser` (same as Android
package name, by design).

## App Store path (later, Fouad's decision — nothing paid/submitted)

- Apple Developer Program: **$99/year**; fee waiver only for a recognized
  legal non-profit entity that sells no digital goods.
- Age rating: declare unrestricted web access honestly (browser) — expect
  the highest rating, like Microsoft Store. IARC Global Rating ID only if
  Apple asks as an IARC-licensed storefront.
- Privacy: `PrivacyInfo.xcprivacy` declares no tracking, no collected
  data; a public privacy-policy URL is still required for submission.
- Review risks to check before submitting: donation/external-payment
  rules, default-browser entitlement, background modes, content-blocker
  claims (never claim 100%).
