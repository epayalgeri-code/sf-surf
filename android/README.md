# SF Surf for Android — prototype (0.1.1)

<p align="center"><a href="https://raw.githubusercontent.com/epayalgeri-code/sf-surf/main/android/SF-Surf-Android-0.1.0.apk"><img src="../assets/platforms/sf-surf-android.svg" alt="SF Surf for Android — prototype 0.1.1, APK 0.1.0 to test now (illustration, not a screenshot)" width="520"></a></p>

Authorized by Fouad on 2026-12-25 ("أيا ديري… ابداي"). iOS later.
Separate folder: Windows/WebView2 app and the GitHub release workflow are untouched.

## Honest state
- Engine: **Android WebView** (system Chromium). Not GeckoView, not a Chromium fork,
  not SF Quantum Engine. Small APK, but weaker control than desktop WebView2.
- Pure Java, **no AndroidX**, no Gradle. Permissions: INTERNET + network state +
  REQUEST_INSTALL_PACKAGES (only to install SF Surf's own verified update,
  after the user OKs download, install, and Android's own confirmation).
- Tabs on top (chips + ✕ + ＋), address/search bar, back/forward/reload, progress bar.
- Ad/tracker blocking: small curated host list in `shouldInterceptRequest`,
  toggle + blocked counter in ⋮ menu. Host-based only — **not 100%**, no cosmetic
  filtering, YouTube in-app ads not promised.
- 7 languages (ar RTL / fr / en / zh-CN / es / de / tr), instant switch in ⋮ → Language.
- White/green/red identity, adaptive launcher icon (green S, red F).
- Safety: Safe Browsing on, mixed content blocked, SSL errors cancel the page,
  camera/mic/geolocation denied by default, third-party cookies off,
  file/content access off, downloads via Android DownloadManager.
- Automatic updates (0.1.1): on launch (throttled to once per 6h) and via
  ⋮ → Check for updates, the app fetches the tiny `update.json` manifest from
  this repo over HTTPS. If a newer version exists it **asks first**; on OK it
  downloads the APK with Android DownloadManager, verifies its SHA-256 against
  the manifest **and** that the package name + signing certificate match the
  installed app, asks again, then installs via PackageInstaller (Android shows
  its own confirmation; the user must allow "install unknown apps" for
  SF Surf once). A failed check deletes the file and installs nothing.
  Note: 0.1.0 had no updater, so installing 0.1.1 once by hand is required;
  later versions then update in-app. Manifest/APK URLs are pinned to
  `raw.githubusercontent.com/epayalgeri-code/sf-surf/main/android/`.
- Home page with DuckDuckGo search. Share / copy link. About credits Fouad,
  Algerian developer, non-profit, no ads/tracking/data sale.
- NOT yet: private mode (WebView cookies are shared — not faked), history,
  bookmarks, find-in-page, assistant, Safe Shield, sync, default-browser role,
  Play Store listing. Nothing is "working" until Fouad tests on a real phone.

## Build
Needs JDK 17 and Android SDK (platform 34, build-tools 34.0.0) in `~/android-sdk`:

    ./build-apk.sh

Produces `SF-Surf-Android-0.1.1.apk` (versionCode 2). Signing uses a private keystore supplied
through `SF_ANDROID_KEYSTORE`, `SF_ANDROID_KS_PASS` and optionally
`SF_ANDROID_KEY_PASS` environment variables. **Keep that keystore private**:
Android updates must be signed with the same key. Never publish the keystore
or its passwords. This is sideload signing, not
Play Store signing; nothing was published or paid.

## Fouad phone test (0.1.1 update)
1. Install `SF-Surf-Android-0.1.1.apk` once by hand over 0.1.0 (0.1.0 cannot
   update itself). Allow "install unknown apps" for the file manager if asked.
2. Open SF Surf, ⋮ → Check for updates: pass = "SF Surf is up to date (0.1.1)".
3. When 0.1.2 is published: open SF Surf → update dialog appears → tap Later
   (no download), then ⋮ → Check for updates → Download → after download an
   install dialog → Install → allow unknown apps for SF Surf if asked →
   Android confirmation → app reopens as the new version.
4. Report: phone model, Android version, RAM if known, speed feeling, any crash.

## Fouad phone test (0.1.0 basics, still pending)
1. Copy the APK to an Android phone, tap it, allow "install unknown apps" for
   the file manager if asked (normal for sideload, not Play Store).
2. Open SF Surf: home page, search something, open a site from the address bar.
3. Open 3 tabs with ＋, switch, close with ✕. Back/forward/reload.
4. ⋮ menu: language العربية (RTL) then Français; ad-block toggle; blocked counter
   after visiting a news site; About text.
5. YouTube in browser: does video play? Note ads honestly.
6. Report: phone model, Android version, RAM if known, speed feeling, any crash.
