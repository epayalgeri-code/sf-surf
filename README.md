# SF Surf

<p align="center"><img src="assets/logo.svg" alt="SF Surf" width="420"></p>

**متصفح خفيف · آمن · غير ربحي** — A light, safe, non-profit browser.

**طوّره فؤاد، من الجزائر** — Developed by Fouad, from Algeria.

SF Surf is a free, non-profit Windows browser built in Rust (tao + wry / WebView2),
with a white / green / red identity. It aims to be lighter and safer than the big
browsers, without ads, tracking, or selling user data — ever.

متصفح ويندوز مجاني وغير ربحي، مبني بـ Rust، بهوية بيضاء وخضراء وحمراء.
الهدف: أخف وأأمن من المتصفحات الكبيرة، بلا إعلانات، بلا تتبّع، وبلا بيع لبيانات المستخدمين — أبداً.

## Platforms / المنصات

<p align="center">
  <a href="https://apps.microsoft.com/detail/9PDLX70G5S5Z"><img src="assets/platforms/sf-surf-windows.svg" alt="SF Surf for Windows — get it on Microsoft Store (illustration, not a screenshot)" width="24%"></a>
  <a href="https://raw.githubusercontent.com/epayalgeri-code/sf-surf/main/android/SF-Surf-Android-0.1.0.apk"><img src="assets/platforms/sf-surf-android.svg" alt="SF Surf for Android — prototype 0.1.1, APK 0.1.0 to test now (illustration, not a screenshot)" width="24%"></a>
  <a href="ios/README.md"><img src="assets/platforms/sf-surf-ios.svg" alt="SF Surf for iOS — source prototype 0.1.0, not on the App Store yet (illustration, not a screenshot)" width="24%"></a>
  <a href="https://epayalgeri-code.github.io/sf-surf/pwa/"><img src="assets/platforms/sf-surf-pwa.svg" alt="SF Surf PWA — Try PWA now / جرّب PWA دروك (illustration, not a screenshot)" width="24%"></a>
</p>

- **Windows:** [Get SF Surf on Microsoft Store](https://apps.microsoft.com/detail/9PDLX70G5S5Z) — Store installs are signed by Microsoft. The GitHub build below remains unsigned.
- **Android:** prototype **0.1.1** (source in [`android/`](android/README.md)); the APK you can test now is **0.1.0**: [download SF-Surf-Android-0.1.0.apk](https://raw.githubusercontent.com/epayalgeri-code/sf-surf/main/android/SF-Surf-Android-0.1.0.apk). The 0.1.1 APK upload is still pending; 0.1.0 has no updater, so 0.1.1 will need one manual install over it.
- **iOS:** first **source prototype 0.1.0** in [`ios/`](ios/README.md) (Swift + WKWebView, all features as far as iOS honestly allows) — **not compiled/tested on a real iPhone and not on the App Store yet**; that needs a Mac/Xcode and an Apple Developer account.
- **PWA — [Try PWA now / جرّب PWA دروك](https://epayalgeri-code.github.io/sf-surf/pwa/):** live now; open it in Safari on iPhone and install it (Share → Add to Home Screen). Source and honest limits in [`pwa/`](pwa/README.md): a PWA is not a full iOS app and cannot show every site inside itself (many block embedding), so sites open in Safari.

الصور رسوم توضيحية، ماشي لقطات شاشة. ويندوز متوفر في Microsoft Store، أندرويد نسخة تجريبية للتجربة، وiOS عندها أول نموذج مصدري 0.1.0 في مجلد ios — ما زال ما تجربش على iPhone وما كانش في App Store. والـPWA خدامة دروك: جرّبها من Safari وزيدها للشاشة الرئيسية.

## Features today / المزايا الحالية

- **Lightness measured + tab sleeping — الخفة المقاسة ونوم التبويبات**
  (Settings/⋮ → Lightness Lab, moon icon, 7 languages/257 keys): real
  numbers measured on your device at that moment — memory in use by
  SF Surf + its WebView2 processes (process tree), private memory,
  process count, .exe size, startup time until the interface, open and
  sleeping tabs, blocked ad/tracker items — with a re-measure button.
  The optional-module figures below remain labeled estimates. Tabs you
  are not using fall asleep by themselves (default after 15 minutes;
  5/15/30/60 or off, saved locally in `sleep.txt`): WebView2 TrySuspend
  freezes them and frees memory, background tabs also get a low memory
  target, a moon mark shows on sleeping tabs, and clicking one wakes it
  in the same place — no reload, no lost work. The active tab, settings,
  homepage and loading tabs never sleep, and WebView2 itself refuses to
  suspend a tab playing sound/video (it retries later). "Sleep inactive
  tabs now" button included. **الخفة بالأرقام**: ذاكرة مقاسة حقيقية على
  جهازك، والتبويبات الخاملة ترقد وحدها وتستيقظ في نفس البلاصة.

- **Permissions — الأذونات** (⋮ menu + Settings → Permissions, key icon,
  7 languages): deny by default. When a site asks for camera, microphone,
  location, clipboard (or files/sensors/MIDI/fonts/window/downloads),
  SF Surf asks you first: **once only / always / deny** — the request
  waits for your answer. Notifications are off by default with no prompt;
  you can allow a site from the Permissions list. Decisions are stored
  only on your device (`permissions.txt`), never in the WebView2 profile,
  and can be revoked or cleared anytime. **الأذونات**: الرفض افتراضياً؛
  كي موقع يطلب الكاميرا/الميكروفون/الموقع/الحافظة نسقسيوك: مرة وحدة
  برك، دايماً، ولا رفض. الإشعارات مطفية افتراضياً، وكلش على جهازك فقط.

- **Human rest reminder — راحة الإنسان** (Settings → Appearance, leaf
  icon, 7 languages): after long continuous use (default 4 hours) SF Surf
  gently says you have used the computer a lot and it is time to rest a
  little from the internet and live your life. Entirely optional, never
  forced: snooze 30 minutes, dismiss, choose the interval (1/5/30 min,
  1/2/4/7 hours) or turn it off. Local timer only (`rest.txt` on your
  device), no data collection, nothing leaves the device. Honest limit:
  it counts continuous time since SF Surf opened / last dismissal, not
  whole-computer usage. **إشعار راحة الإنسان**: بعد استعمال متواصل
  (الافتراضي 4 سوايع) يقولك بلطف بلي استخدمت الحاسوب بزاف ويليق تريح
  وتعيش حياتك؛ تأجيل 30 دقيقة أو إغلاق أو اختيار المدة أو الإيقاف،
  مؤقّت محلي فقط وبلا جمع بيانات.

- **Night mode** (⋮ menu + Settings → Appearance, moon icon, 7 languages):
  a dark look applied to the toolbar, homepage, settings page and ⋮ menu,
  saved on your device. Web pages that support `prefers-color-scheme`
  follow via WebView2's preferred color scheme — no forced heavy filter.
  **الوضع الليلي** في قائمة ⋮ والإعدادات: مظهر داكن للواجهة والصفحة
  الرئيسية والإعدادات والقائمة، يُحفظ على جهازك، والمواقع الداعمة تتبع.
- **Favorites + session restore** (star in the toolbar, Settings →
  Favorites, 7 languages): save sites locally only; open tabs come back
  when you reopen SF Surf (optional toggle in Settings → Appearance).
  **المفضلة + استرجاع الجلسة**: النجمة تحفظ الموقع محلياً، والتبويبات
  ترجع عند إعادة الفتح (اختياري).
- Real native WebView2 tabs on top, Chrome-style (no iframe, no space-eating sidebar).
  تبويبات حقيقية في الأعلى كيما Chrome، بلا شريط جانبي يأكل المساحة.
- Arabic homepage with search and shortcuts (Google, YouTube, Bing, Wikipedia, ORNBUZZ).
  صفحة رئيسية عربية مع بحث واختصارات.
- A floating ⋮ menu (Chrome-style) that opens over the page without moving it:
  Security, Lightness Lab, Assistant, and non-profit Transparency panels.
  قائمة ⋮ عائمة فوق الصفحة دون تحريكها: الأمان، مختبر الخفة، المساعد، الشفافية.
- Picture-in-Picture: float the playing video in a small always-on-top window.
  فيديو عائم: الفيديو المشغّل يولي نافذة صغيرة فوق كل شيء.
- Loading indicator and live tab counter. مؤشر تحميل وعداد تبويبات حي.
- Smart assistant with a professional chat UI (bubbles, typing indicator,
  quick suggestions): summarizes the current page from its real text,
  translates/explains selected text, opens sites and searches from natural
  Arabic/French/English commands, and answers about SF Surf.
- **Freedom to choose your assistant** — no provider is imposed. A simple
  in-browser setup wizard lets you pick **Muse (Anthropic)**, **Gemini
  (Google)**, **ChatGPT (OpenAI)**, or a custom OpenAI-compatible provider,
  explains step by step how to create your API key at each provider
  (console.anthropic.com, aistudio.google.com/apikey,
  platform.openai.com/api-keys), and stores the key **only on your device**
  — never uploaded, never in this repo. Choose the model, test the
  connection, switch or delete anytime. Without a key, only the local
  assistant runs, and the UI says so honestly.
  **حرية اختيار المساعد**: حتى مزود ما يُفرض عليك. معالج إعداد بسيط
  يخليك تختار Muse أو Gemini أو ChatGPT أو مزوداً مخصصاً، يشرح خطوة
  بخطوة كيف تنشئ مفتاحك، ويُحفظ على جهازك فقط — لا يُرفع أبداً.
  اختيار النموذج، اختبار الاتصال، التبديل أو الحذف في أي وقت.
  بلا مفتاح يعمل المساعد المحلي فقط، والواجهة تقول ذلك بصراحة.
  مساعد ذكي بواجهة محادثة محترفة: يلخّص الصفحة الحالية من نصها الحقيقي،
  يترجم/يشرح النص المحدد، يفتح المواقع ويبحث بأوامر طبيعية عربي/فرنسي/إنجليزي.
- **Seven UI languages** in the ⋮ menu (🌐 اللغات): Arabic (RTL), French,
  English, Simplified Chinese, Spanish, German and Turkish. The top bar,
  homepage, ⋮ menu and panel headings/buttons switch live, no restart, and
  the choice is saved on your device. Deeper panel text is still being
  translated. **سبع لغات** في قائمة ⋮: العربية، الفرنسية، الإنجليزية،
  الصينية المبسطة، الإسبانية، الألمانية، التركية — تبديل مباشر بلا إعادة
  تشغيل، ويُحفظ الاختيار على جهازك.
- **SF Surf icon**: green S + red F over a surf wave (white/green/red),
  shown at the top of the browser and on the homepage, embedded in the
  Windows .exe, sources in `assets/` (SVG/PNG/ICO). أيقونة SF Surf:
  S خضراء وF حمراء فوق موجة، في الأعلى والصفحة الرئيسية وداخل الـexe.
- Tiny footprint: the Windows .exe stays well under 1 MB. حجم صغير: أقل من 1MB.
- **Ad blocker** (⋮, on by default, 7 languages): blocks known ad/tracker
  domains at the WebView2 resource level before load, hides common ad slots,
  shows a blocked counter, with a toggle and per-site whitelist.
  **YouTube ad blocking has its own switch** (⋮ → Ad blocker → "Block YouTube
  ads", professional SVG icon, on by default, your choice saved locally in
  `youtube.txt`): blocks known YouTube ad/tracking request paths before load
  (never the normal video stream or player API), strips ad placements from
  the player response, hides overlays/banners/feed ads and the anti-adblock
  enforcement dialog, auto-clicks skip buttons, and mutes + fast-forwards
  unskippable in-stream ads, restoring your sound/speed afterwards. Honest
  limits: not 100% — some server-side/stream-stitched (SSAI/SABR) in-stream
  YouTube ads may remain, YouTube may detect blocking and change its player,
  and ad blocking may violate YouTube's terms of service (the toggle is the
  one-click allow/kill-switch; no Premium spoofing or DRM bypass), and turning the switch off leaves
  YouTube ads untouched; playback/login otherwise untouched.
  **حاجب إعلانات** خفيف مفعّل افتراضياً مع عدّاد وقائمة بيضاء لكل موقع، و**خوارزمية تعلّم محلية** (نقاط اشتباه + قواعد نطاقات متعلّمة على الجهاز فقط مع اضمحلال، زر «هذا إعلان — علّمه»، إحصائيات/مسح/إيقاف التعلّم؛ heuristic بلا سحابة وبلا ML ثقيل، والقائمة البيضاء دائماً تربح)؛
  بعض إعلانات يوتيوب داخل الفيديو قد تبقى.
- **Downloads & History** (⋮ menu, 7 languages): downloads save to your
  Downloads folder (unique names) with a start/complete toast and buttons to
  open the file, show it in the folder, or open the Downloads folder.
  History records title/URL/time **locally only** (history.json on your
  device), with search, click-to-open, delete and clear-all. No private mode
  yet, so history is recorded until you clear it.
  **التحميلات والسجل**: التحميل يروح لمجلد التحميل مع إشعار وأزرار فتح
  الملف/إظهاره في المجلد/فتح المجلد، والسجل محلي فقط مع بحث ومسح.
- **In-browser automatic updates** (never sends you to GitHub): on startup
  SF Surf quietly checks once; if a newer release exists it asks simply
  «كاين تحديث جديد vX — تدير التحديث؟» with **موافق / لاحقاً** (localized
  in all seven languages). On approve it downloads `SF-Surf-Windows.zip`
  in the background with progress, verifies its size, extracts the exe/DLL,
  replaces the current files safely (old renamed, rollback on failure) and
  restarts into the new version. On decline it dismisses and checks again
  next launch. The ⋮ menu «التحقق من التحديثات» runs the same flow.
  Current version: 0.1.48 (history/downloads keys, light: Ctrl+H opens History and Ctrl+J opens Downloads — the existing settings panels, from the page or the toolbar, no new interface and no new text to translate. Before: 0.1.47 (back/forward keys, light: Alt+Left goes back and Alt+Right goes forward — the same actions as the toolbar arrows — from the page or the toolbar, no new interface and no new text to translate. 0.1.46 was never published: it was an archived local experiment, skipped so versions never confuse. Before: 0.1.45 (keyboard basics, light: Ctrl+R / F5 reloads the page, Ctrl+Tab and Ctrl+PageDown go to the next tab, Ctrl+Shift+Tab and Ctrl+PageUp go to the previous tab, Ctrl+1..8 jump straight to that tab and Ctrl+9 to the last tab — from the page or the toolbar, wrapping at both ends, no new interface and no new text to translate. Before: 0.1.44 (signing card now first and prominent in both Transparency views — Settings page and ⋮ popup — after Fouad could not find it in Settings, with the security/core-free line repeated in the card, 7 languages. Before: 0.1.43 (honest signing wording everywhere: SF Surf is available in the Microsoft Store and Store installs are signed by Microsoft; the GitHub exe remains unsigned and SmartScreen may ask once — stated in README, in the browser Transparency panel in 7 languages, and prepared for the Store description at the next submission. Before: 0.1.42 (Safe Shield child protection, first honest slice: parent PIN (local deterrent hash, not encryption) in ⋮ → Security & privacy, optional strict allowlist (only listed sites + search engines), local category blocklist for known adult/gambling hosts and host keywords, forced safe search on Google/Bing/DuckDuckGo, persisted time limit that survives restart, ad blocking already on; no surveillance and no data sale, everything local, 7 languages. Honest limits: not 100%, local lists cannot know every site, and a child can use another browser — full protection also needs family DNS/OS controls. Before: 0.1.41 (YouTube lightness fix from Fouad's report that YouTube felt heavy: the ad script no longer reads/copies every youtubei fetch response body before YouTube sees it (pruning stays in JSON.parse/Response.json/XHR), JSON pruning skips huge non-ad subtrees with a node budget, expensive CSS :has selectors removed, YouTube tick 1000ms idle / 250ms only while an ad shows, and video/image segment requests (googlevideo/ytimg/ggpht) take a native fast path with no scoring/learning/cookie work. New built-in internet speed test in ⋮ → Page tools: ping/download/upload measured only on press against speed.cloudflare.com (about 25 MB down / 5 MB up, disclosed in-panel, no data collected by SF Surf); Netflix Fast.com has no official embedding API, so a clearly labelled button opens fast.com in a new tab instead of scraping its backend. Before: 0.1.40 (download safety: when a finished download is an executable or script file (exe/msi/bat/cmd/ps1/scr/com/hta/vbs/js/jar/lnk/reg/dll/appx/msix and similar, trailing dots/spaces ignored as Windows does), the completion toast warns in 7 languages to only open it if the source is trusted, shows a shield icon, and hides the one-click Open button — Show in folder stays, nothing is blocked or deleted, and ordinary downloads are unchanged. Before: 0.1.39 (no CMD window ever: native provider calls — assistant chat, Test connection, AI translation — run with CREATE_NO_WINDOW, all background work invisible, after Fouad's Gemini verdict that every send flashed a console window (key connected, requests reaching Google). The 0.1.38 release asset was built minutes before this fix landed, so it ships as 0.1.39 to actually reach users via in-app update. Before: 0.1.38 (lightness fix from Fouad's report that browsing became slower after 0.1.37: the cosmetic ad scan no longer forces layout on every iframe every 700ms — cheap keyword/host checks first, standard-size check only for suspects, hidden pages skipped, 1500ms cadence (YouTube 250ms, skip-button scans only while an ad is actually showing); the native resource filter uses one lock with same-host early exit; the event loop no longer re-sets every tab's bounds, rewrites the session file, or re-renders the toolbar when nothing changed. Assistant black-surface/key/Gemini fixes from 0.1.35-0.1.37 unchanged, and native provider calls (assistant chat, Test connection, AI translation) now run with CREATE_NO_WINDOW — no CMD/console window ever flashes; update curl/PowerShell already hidden, Explorer/relaunch are intentional visible GUI only. Before: 0.1.37 (assistant model fix from Fouad's Gemini test: Test connection returned HTTP 404 because the default Gemini model gemini-2.0-flash is retired — 404 means wrong/retired model or endpoint, not key or credit. Defaults updated to current models (Claude claude-sonnet-5-5, Gemini gemini-3.5-flash-lite, ChatGPT gpt-5.4-mini), already-saved retired default models are migrated automatically while preserving the saved key, the assistant status line shows provider + model + masked key + connected state, and HTTP errors are distinct: 404 model/endpoint, 401/403 key refused, 429 credit/rate limit, in 7 languages. Gemini endpoint/header verified: v1beta/models/{model}:generateContent with x-goog-api-key header, key never in URL. Before: 0.1.36 (assistant reopen fix from Fouad's retest: browser turned black when he went to the assistant, repeatedly, the saved key was not found on re-entry, and Test connection worked once then not again. The ⋮ menu popup is now opaque with an explicit background colour instead of a transparent window/WebView2 surface that can composite black on Windows, theme state is forced on every menu open, tab visibility only changes on actual switch, and the assistant shows a visible status line outside the collapsed key box (provider, masked key or no key, connected state, local-storage OK/problem in 7 languages) with the key box open by default. assistant.json writes are atomic and verified by re-reading before 'saved' is shown; read/write failures are reported, never silent; a pre-0.1.35 localStorage key is migrated once if present and no native key exists. Test connection has a watchdog so the button always recovers with feedback on repeat clicks. Before: 0.1.35 (assistant API-key fix from Fouad's test: pressing Test connection did nothing and a pasted key was not saved, because keys were stored in localStorage of the settings page loaded as opaque-origin HTML. Keys for Muse/Gemini/ChatGPT/custom are now stored natively only in assistant.json in the SF Surf data folder, requests run in Rust via Windows curl.exe with the key passed on stdin (never in page JavaScript, command line, or logs), and the assistant panel lists every provider with key saved (masked ••••last4) or no key plus connected / not connected / not tested / error state. Save and Test always show immediate feedback in 7 languages, including HTTP/network errors. Bookmarks made obvious in the same update (favorites existed since 0.1.15): star by the address bar fills red when saved, Ctrl+D works from page or toolbar, add/remove/private-tab feedback toast in 7 languages, list/open/delete in ⋮ → Favorites, persisted locally across restart, never saved from private tabs or other profiles. Before: 0.1.34 (Settings smoothness fix from Fouad's test: scrolling Settings felt heavy, so the long settings page no longer repaints a full-page gradient and a 44px-blur shadow on every scroll frame — solid background, small shadow, off-screen cards skipped with content-visibility; opening Settings also reuses the prebuilt settings document and no longer attaches the web ad/cookie resource filter to the trusted local settings page). Before: 0.1.33 (optional Buy us a coffee/donation button now opens Fouad's Stripe donation link — the donor chooses the amount, one-time only, no subscription and no perks, and no bank details are shown in SF Surf). Before: 0.1.32 (instant translation UX from Fouad's test: ⋮ → Translation now opens a floating panel over the page — no settings tab, no page navigation — and choosing it (or choosing provider/language) starts video subtitle translation immediately, overlay over the video. YouTube: captions are auto-enabled and the visible caption line is translated live line-by-line over the video via MyMemory free only, honestly because the user's API key must never reach page JavaScript; choosing AI provider on YouTube shows that limit and asks for MyMemory. Zoom +/-/percent is now one smooth rounded pill group with hover/press/focus states. 7 languages/364 keys. Before: 0.1.31 (live translation, written + voice, page + video: ⋮ → Translation panel. Provider is the user's explicit choice — own AI assistant API key (best quality), MyMemory free service (no account, medium quality, daily limit), or Google Translate external page (selection/manual only). Text leaves the device only to the chosen provider and only on the user's press; no silent sending, API key never reaches page JavaScript. Translate selected text, whole page in place (visible text, restore original), or video subtitles from the caption track with an overlay over the video; honest limit: videos without a readable subtitle track (e.g. YouTube hides it) cannot be audio-transcribed locally while staying light, and the panel says so. Voice: speak the translation / speak translated subtitles aloud (speechSynthesis), voice input into the text box when WebView2 supports recognition, honest message when it does not. 7 languages/363 keys. Before: 0.1.30 (fixes from Fouad's Windows test: Profiles and Built-in extensions panels were unreachable — the panel router did not know 'prof'/'ext', so menu clicks were silently ignored; now routed, with settings nav entries, and panel replies also reach the open menu. Screenshot: feedback toast moved into the visible top bar (it was hidden under the page), saves to the real Windows Pictures folder via known-folder lookup (OneDrive-safe), captures the last real web tab instead of settings, retries once on capture failure, and says so when there is no web tab. New smooth zoom SVG icon. Before: 0.1.29 (screenshot: ⋮ Page tools Screenshot + Copy screenshot, Ctrl+Shift+S, CapturePreview PNG of the visible part only, saved to Pictures/Downloads with timestamp name, clipboard PNG, toast with show/open buttons. 7 languages/330 keys. Before: 0.1.28 (controlled built-in extensions, Fouad approved extensions after study: WebView2 does not support Chrome extensions and external extensions can collect data, so no blind Chrome store — instead curated built-in modules in ⋮ → Built-in extensions, each declaring permissions (page access, no network, no data collection), off by default, toggle stored locally in ext.txt, applied live to open tabs: Clean links (strips utm/fbclid/gclid tracking parameters), Block autoplay (pauses self-starting media until interaction), No images (hides images/video to save data). 7 languages/323 keys. Before: 0.1.27 (profiles: create another profile from ⋮ → Profiles, open several profiles at the same time in separate tabs — each profile has isolated persistent cookies/storage/cache (WebView2 multi-profile), tab shows its profile badge, popups/search/duplicate stay in the same profile, history/favorites/session stay main-profile only, removing from the list does not erase device data; menu positioning clamped fully inside the window so it is never cut off. 7 languages/312 keys. Before: 0.1.26 (organized ⋮ menu: items grouped — Browsing / Page tools / Security & privacy / SF Surf — with smooth scroll up/down inside the floating menu, max height capped so it never overflows the screen, thin scrollbar, scroll resets on open; group titles in 7 languages/302 keys. Before: 0.1.25 (private mode: real WebView2 InPrivate tabs from the ⋮ menu or Ctrl+Shift+N — isolated profile (own cookies/storage/cache, erased when the last private tab closes), never written to history, session restore, favorites, reopen-closed, permission rules or ad-learning; private home page in 7 languages explains honestly that private is not anonymity (sites/ISP still see you, downloads stay in Downloads, real masking needs a VPN); dark tab with mask SVG icon; popups/search/duplicate/translate from a private tab stay private. 7 languages/298 keys. Before: 0.1.24 (forgotten basics: find-in-page Ctrl+F floating bar over the top bar — never pushes the page — with local count capped 999+, next/previous and Escape; per-tab zoom Ctrl +/−/0 and ⋮ menu row, native WebView2 zoom 25%–500%, percent pill in the top bar when not 100%, click resets; complete error page in 7 languages when navigation truly fails — DNS/certificate/timeout/connection explained honestly, retry + home buttons, HTTP error answers from the server stay untouched, cancelled navigations show no error. 7 languages/293 keys. Before: 0.1.23 (VPN, temporary and honest: new ⋮ → VPN page in 7 languages/276 keys. Proton VPN Free is an external official service — SF Surf has no VPN servers and no hidden Proton partnership, and does not use Proton's servers by itself; buttons open the official Proton Free page and official Windows app download (protonvpn.com), where the free plan needs a free account and picks the country automatically. Real light integration now: your own VPN/proxy endpoint (SOCKS5 or HTTP, e.g. a local proxy your running VPN exposes) saved locally in vpn.txt, strictly validated (scheme/host/port only, no credentials), applied via WebView2 proxy config to every webview from startup; changing it needs a browser restart, and the page shows saved vs active state. WireGuard keys are deliberately NOT stored: the tunnel itself needs a driver, encrypted storage and a measured kill-switch, not ready yet and not faked. If the proxy stops, pages are expected to fail instead of going out exposed — to confirm in Fouad's Windows test. Before: 0.1.22 (lightness measurement + tab sleeping: Lightness Lab shows real measured memory of SF Surf + WebView2 process tree, private memory, process count, exe size, startup ms, tabs/sleeping/blocked with re-measure; inactive tabs TrySuspend after 15 min default (5/15/30/60/off, sleep.txt), low memory target for background, moon mark, wake in place no reload, active/settings/home/loading never sleep, audible tabs refused by WebView2 and retried; 7 languages/257 keys. Before: 0.1.21 (درع password/payment warning «الضمير الرقمي»: local-only check at the moment you focus a password/card field — unencrypted HTTP, brand-imitating or punycode domain, public-IP host, suspicious domain ending, form sending to another site, urgency/scare text, strange long domain; strong signs count 2, weak signs 1, gentle warning with reasons only at 2+ to avoid false alarms, never blocks, user chooses continue or leave, reads no field values, sends nothing, no timers/observers, toggle in Settings → Security saved locally as guard.txt, warning + settings in 7 languages/244 keys. Before: 0.1.20 (درع permissions: native WebView2 PermissionRequested handler, deny by default; camera/microphone/location/clipboard/file/sensors/midi/fonts/window/downloads prompt once-only/always/deny, notifications off by default with no prompt, decisions local in permissions.txt, settings permissions page, 7 languages. Before: 0.1.19 (YouTube ads still appeared for Fouad on 0.1.18, so JSON surgery widened: all /youtubei/v1/* plus SPA /watch, /playlist, /shorts, /results and reel_watch_sequence fetch+XHR responses pruned/renamed before the player reads them, lazy XHR response getters so page handlers cannot read ad fields first, Response.json/text and playerResponse/ytplayer traps, deeper iterative pruning incl. Shorts isAd, no generic bait selectors on YouTube, 100ms mute/skip/fast-forward fallback; honest limits unchanged: SSAI/SABR stream-stitched ads may remain and YouTube changes its player in an update war. Before: 0.1.18 (YouTube fix after Leonardo's test — first video clean, ad on the next: SPA navigation responses from /youtubei/v1/player and /next (fetch + XHR) are now pruned of adPlacements/playerAds/adSlots before the player reads them, deeper cosmetic hiding, faster mute/fast-forward/skip fallback; honest warning in UI: not 100%, stream-stitched SSAI ads may remain, blocking may violate YouTube terms, toggle is one-click allow/kill-switch, no Premium spoofing/DRM bypass. Before: 0.1.17 (stronger YouTube ad blocking with its own SVG-icon toggle in ⋮ → Ad blocker, on by default, choice saved locally, 7 languages/220 keys; honest limits above. Before: 0.1.16 (credit added: developed by Fouad, from Algeria — طوّره فؤاد، من الجزائر — in README and Settings → Transparency in all 7 languages; human rest reminder راحة الإنسان: gentle dismissible/snoozable notification after continuous use, default 4 hours, interval choice or off in Settings → Appearance, 7 languages, local timer only, no data collection; counts time since SF Surf opened/last dismissal, not whole-computer usage. Before: 0.1.15 (night mode + favorites + session restore, 7 languages. Before: 0.1.14 (optional cookie protection in Security settings, 7 languages, SVG cookie icon: block third-party/tracking cookies toggle — Cookie header is stripped from third-party requests so they are never sent, whitelist site always wins; clear cookies on close toggle, optional and saved, default off; clear now via WebView2 CookieManager DeleteAllCookies; honest limit: clearing deletes all cookies including whitelisted, and a third-party cookie may be stored but never sent. Before: 0.1.13 (professional icon system: every emoji UI icon replaced by clean inline SVG icons in one consistent stroke style with green/red accents — menu, settings page, toolbar, homepage shortcuts, panels, assistant chips, toasts; no emoji as UI icons. Also the test release for fully automatic publishing on version bump. Before: 0.1.12 (settings as a full responsive page in its own tab, like chrome://settings — security, lightness, assistant, transparency, updates, adblock, history, downloads and languages open full-page from the ⋮ menu, text no longer overflows the screen, 7 languages/RTL; the ⋮ menu stays as the entry point. Before: 0.1.11 (tiny test release to verify in-app auto-update from 0.1.10; no feature changes. Before: 0.1.10 (polished app icon: dark-green rounded square, larger bolder SF symbol, clear at 16/32px in Explorer/taskbar; playful optional 'Buy us a coffee' button in the transparency panel in 7 languages — disabled 'coming soon' until Leonardo provides his Buy Me a Coffee link, no invented account, no perks. Plus update download fix: the JS fetch() of the GitHub release asset died at 0% because GitHub's 302 redirect to release-assets.githubusercontent.com sends no CORS header, so WebView2 blocked it; updates now download natively with Windows curl.exe following redirects, PowerShell Invoke-WebRequest fallback, Expand-Archive extraction, size verification and real error details. Plus update-from-archive fix: running SF Surf from inside a zip/RAR without extracting puts the exe in a temporary folder that the archiver cleans up, so in-place updates could not stick and failed silently; SF Surf now detects temp/archive or non-writable folders, explains in all 7 languages to extract to a normal folder, offers one-click 'install properly' to %LOCALAPPDATA%\SF Surf with relaunch, applies updates directly into that proper folder when needed, and shows the real error reason instead of failing silently. Before: 0.1.9 (local ad-learning algorithm: heuristic suspicion scoring of requests/elements, locally learned domain rules with decay, 'this is an ad' report button that learns current-page ad domains, learned-rules stats/reset/learning toggle in the adblock panel, whitelist always wins, no cloud/no heavy ML — heuristic, not magic, may need tuning. Before: 0.1.8 (Leonardo's chosen logo integrated in three variants: rounded-square app icon for exe/taskbar/window, color symbol + wordmark on homepage/top/README, monochrome in the transparency panel; clean vector recreation of the chosen raster. Before: 0.1.7 full 7-language UI: every panel, assistant, toast, placeholder and tooltip switches live, RTL only for Arabic; legal pack: LICENSE/TRADEMARK/PRIVACY/SECURITY/CONTRIBUTING/THIRD_PARTY_NOTICES. Before: 0.1.6 publisher metadata; 0.1.5 startup-hang fix: 0.1.4 could freeze on open — a double mutex lock in tab creation deadlocked the UI thread; adblock filtering now never blocks WebView2's resource thread, blocked-event notifications are throttled, and lightweight events no longer trigger full re-renders. Light ad/tracker blocking — WebView2 resource filtering, cosmetic hiding, YouTube skip, counter, toggle + per-site whitelist; real downloads to the Downloads folder with a
  completion toast — open file / show in folder — plus a local History list
  in the ⋮ menu: search, open, delete, clear all, today/earlier; ⋮ menu fix
  from 0.1.3 kept). Note: updating *to* 0.1.8 from an older build
  still uses the old flow; in-browser updates apply from 0.1.2 onward, and
  the Windows behaviour is to be confirmed on a real PC.
  **تحديث تلقائي داخل المتصفح** بلا GitHub: يسألك «كاين تحديث جديد —
  تدير التحديث؟» موافق/لاحقاً، يحمّل في الخلفية مع التقدم، يتحقق من
  الحجم، يستبدل بأمان مع رجوع عند الفشل، ويعاود التشغيل بالنسخة الجديدة.

### Honest status / بصدق

This is an early build. Browsing, tabs, homepage, menu, panels, PiP and the local
assistant (local page summary, selection translation,
natural open/search commands; real AI only with your own API key) are real. The **encrypted session vault and actually ending sessions are
still labelled simulations** inside the browser, Lightness Lab module costs are
estimates (not measurements), and there is no Chromium/CEF engine yet (a light built-in ad/tracker blocker exists since 0.1.4; some in-stream YouTube ads may remain).

هذه نسخة مبكرة. التصفح والتبويبات والصفحة الرئيسية والقائمة واللوحات والفيديو
العائم والمساعد المحلي حقيقيون. أما **الخزنة المشفرة وإنهاء الجلسات فعلياً فما زالا
محاكاة موسومة** داخل المتصفح، وتكاليف مختبر الخفة تقديرات لا قياسات، ولا يوجد
محرك Chromium/CEF بعد (حاجب إعلانات خفيف موجود منذ 0.1.4، وبعض إعلانات يوتيوب داخل الفيديو قد تبقى).

## Run / التشغيل (Windows 10/11 x64)

1. Download the release zip and extract it. حمّل ملف الإصدار وفك ضغطه.
2. Keep `SF-Surf.exe` and `WebView2Loader.dll` in the same folder.
   خلي `SF-Surf.exe` و`WebView2Loader.dll` في نفس المجلد.
3. Open `SF-Surf.exe`. افتح `SF-Surf.exe`.

The Microsoft Edge WebView2 Runtime is required (already present with Edge / Windows 11).

### Premier lancement / أول تشغيل — une petite étape normale

**Français :** Au premier lancement, Windows demande une petite confirmation
(SmartScreen) : c'est le comportement normal de Windows pour un nouveau
logiciel gratuit qui n'a pas encore de certificat de signature — ce n'est pas
un virus, et le code source complet est public ici même pour le vérifier.
Si vous avez téléchargé SF Surf depuis le dépôt officiel
(github.com/epayalgeri-code/sf-surf), cliquez simplement
**Informations complémentaires → Exécuter quand même** (*More info → Run
anyway*), une seule fois. SF Surf est disponible sur le Microsoft Store : l'installation depuis le
Store est signée par Microsoft et cette étape n'y apparaît pas. La version
GitHub ci-dessus reste, elle, non signée — nous ne simulons aucune signature.

**العربية:** عند أول تشغيل يطلب Windows تأكيداً صغيراً (SmartScreen): هذا
سلوك عادي من Windows مع أي برنامج مجاني جديد ما عندوش شهادة توقيع بعد —
ماشي فيروس، والكود المصدري كامل وعلني هنا باش تتحقق بنفسك. إذا حمّلت
SF Surf من المستودع الرسمي (github.com/epayalgeri-code/sf-surf) اضغط برك
**Informations complémentaires ← Exécuter quand même** (*More info → Run
anyway*)، مرة وحدة. SF Surf متوفر في Microsoft Store: التثبيت من المتجر موقّع من Microsoft
وهذه الخطوة ما تظهرش تما. نسخة GitHub هادي تبقى بلا توقيع — ما نمثّلو
حتى توقيع وهمي.

يلزم Microsoft Edge WebView2 Runtime (موجود مع Edge / Windows 11).

## Build / البناء

Requirements: Rust toolchain and the Windows GNU target
(`rustup target add x86_64-pc-windows-gnu`), plus a MinGW linker for cross-compiling
from Linux.

```sh
./build.sh
# cargo build --release --target x86_64-pc-windows-gnu
```

The binary is produced under `target/x86_64-pc-windows-gnu/release/`.
`WebView2Loader.dll` (from the WebView2 SDK / wry) must sit next to the .exe.

## Automatic updates & releasing / التحديثات التلقائية والإصدار

Every update pushed to this repo reaches people automatically:
كل تحديث يُرفع لهذا الريبو يظهر عند الناس تلقائياً:

1. Bump `version` in `Cargo.toml` (e.g. `0.2.0`). حدّث رقم النسخة في `Cargo.toml`.
2. Push the code to `main`. ارفع الكود إلى `main`.
3. Push a tag `vX.Y.Z` (e.g. `git tag v0.2.0 && git push origin v0.2.0`),
   or run the **Release SF Surf** workflow manually with that tag.
   ادفع tag بصيغة `vX.Y.Z` أو شغّل workflow يدوياً بنفس الـtag.
4. GitHub Actions (`.github/workflows/release.yml`) builds on Windows
   (Rust stable, `x86_64-pc-windows-msvc`), packages `SF-Surf-Windows.zip`
   (`SF-Surf.exe` + `WebView2Loader.dll` from the official
   Microsoft.Web.WebView2 NuGet package + README) and publishes a GitHub
   Release automatically. Users then get the in-browser update notice.
   يبني GitHub Actions على Windows وينشر Release بالـzip تلقائياً،
   فيصل إشعار التحديث للمستخدمين داخل المتصفح.

## Non-profit & privacy / غير ربحي والخصوصية

- No ads, no tracking, no data sale, no dark patterns, no paid placement.
  لا إعلانات، لا تتبّع، لا بيع بيانات، لا خدع تصميم، لا مواضع مدفوعة.
- Optional transparent donations only; they never unlock security or core features. ☕ [Buy us a coffee / donate](https://buy.stripe.com/7sY14pfrBbzf70A2ALgnK00) — optional, donor-chosen amount, one-time, no perks.
  تبرعات اختيارية شفافة فقط، ولا تفتح أبداً الأمان أو المزايا الأساسية.
- Data stays on your device. البيانات تبقى على جهازك.
- See [LICENSE](LICENSE) for the anti-exploitation terms.
  شوف [LICENSE](LICENSE) لشروط منع الاستغلال.

## License / الترخيص

SF Surf Non-Profit License — free for personal, non-commercial use.
See [LICENSE](LICENSE). رخصة SF Surf غير الربحية — مجاني للاستعمال الشخصي غير التجاري.

## Legal / قانوني / Légal

**English.** SF Surf is © Leonardo / ORNBUZZ and contributors, under the
[SF Surf Non-Profit License](LICENSE): free for personal, non-commercial
use; selling it or using it in a commercial product/paid service is not
allowed (only the original project may offer it commercially); no ads,
tracking, data sale, malware bundling, phishing or session stealing; the
SF Surf name/logo are protected with **no trademark grant** — forks must
rename/rebrand, keep the non-profit commitments and credit the original;
contributions are under the same terms with a DCO sign-off
([CONTRIBUTING.md](CONTRIBUTING.md)); violating the license ends permission
automatically. Third-party components stay under their own licenses — see
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (83 crates in the Windows
build, all permissive MIT/Apache-2.0/Unicode-3.0 etc., no copyleft;
Microsoft Edge WebView2 is a Microsoft proprietary runtime under Microsoft
terms). See also [TRADEMARK.md](TRADEMARK.md), [PRIVACY.md](PRIVACY.md),
[SECURITY.md](SECURITY.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

**العربية.** SF Surf © Leonardo / ORNBUZZ والمساهمين، تحت
[رخصة SF Surf غير الربحية](LICENSE): مجاني للاستعمال الشخصي غير التجاري؛
ممنوع بيعه أو استعماله في منتج تجاري أو خدمة مدفوعة (البيع التجاري حق
المشروع الأصلي فقط)؛ ممنوع الإعلانات والتتبّع وبيع البيانات والبرمجيات
الخبيثة والتصيّد وسرقة الجلسات؛ اسم SF Surf وشعاره محميان و**لا تُمنح أي
حقوق علامة تجارية** — النسخ المعدّلة تغيّر الاسم والشعار وتحافظ على
الالتزامات غير الربحية وتذكر المشروع الأصلي؛ المساهمات بنفس الشروط مع توقيع
DCO؛ مخالفة الرخصة تُنهي الإذن تلقائياً. المكونات الخارجية تبقى تحت رخصها —
انظر [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (83 مكتبة في بناء
Windows، كلها رخص متساهلة MIT/Apache/Unicode بلا copyleft؛ وWebView2 مكوّن
Microsoft الاحتكاري بشروط Microsoft). انظر أيضاً
[TRADEMARK.md](TRADEMARK.md) و[PRIVACY.md](PRIVACY.md) و
[SECURITY.md](SECURITY.md) و[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

**Français.** SF Surf © Leonardo / ORNBUZZ et contributeurs, sous la
[licence non lucrative SF Surf](LICENSE) : gratuit pour un usage personnel
et non commercial ; la vente ou l'usage dans un produit commercial / service
payant est interdit (seul le projet d'origine peut l'offrir
commercialement) ; pas de pubs, tracking, vente de données, malwares,
phishing ni vol de sessions ; le nom/logo SF Surf sont protégés **sans
concession de marque** — les forks doivent changer de nom/logo, garder les
engagements non lucratifs et créditer l'original ; les contributions sont
sous les mêmes termes avec sign-off DCO ; toute violation met fin à
l'autorisation automatiquement. Les composants tiers restent sous leurs
licences — voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (83 crates
dans le build Windows, toutes permissives MIT/Apache-2.0/Unicode-3.0, aucun
copyleft ; WebView2 est un runtime propriétaire Microsoft). Voir aussi
[TRADEMARK.md](TRADEMARK.md), [PRIVACY.md](PRIVACY.md),
[SECURITY.md](SECURITY.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

### Checklist to be 100% legal / قائمة «قانوني 100%» / Checklist 100 % légal

Honest status: the documents above make the project much stronger, but
they are **not lawyer-approved** and do not by themselves make it "100%
legal". بصدق: هذه الوثائق تقوّي المشروع كثيراً لكنها **ليست معتمدة من
محامٍ** ولا تجعله وحدها «قانونياً 100%». En toute honnêteté : ces documents
renforcent fortement le projet mais ne sont **pas validés par un avocat**.

- [ ] Algerian lawyer review of LICENSE/TRADEMARK/PRIVACY (enforceability
      of non-commercial terms, consumer law, Arabic/French versions).
      مراجعة محامٍ جزائري للرخصة والعلامة والخصوصية.
- [ ] INAPI trademark filing for the SF Surf name + logo (Algeria first;
      then other countries if distribution grows). تسجيل العلامة لدى INAPI.
- [ ] Decide the legal owner/entity: Leonardo personally vs ORNBUZZ
      business registration; keep copyright/trademark ownership consistent
      everywhere. تحديد المالك القانوني: شخصياً أم عبر ORNBUZZ.
- [ ] Register/protect the domain (e.g. sfsurf.*) and official accounts;
      keep proof of first use (dated releases, commits).
- [ ] Microsoft Store: developer account identity, Store policies,
      age rating, privacy declarations, MSIX packaging terms.
- [ ] Privacy compliance beyond Algeria if users grow: GDPR (EU),
      Algerian data-protection law; update PRIVACY.md before adding any
      account, sync, telemetry or donations.
- [ ] Donations/tax: legal form for receiving donations, receipts,
      transparency reporting, tax treatment in Algeria.
- [ ] Code signing certificate (OV) or Microsoft Store signing so
      SmartScreen shows a known publisher; keep THIRD_PARTY_NOTICES.md
      regenerated on every dependency change.

### Roadmap / خارطة الطريق

Windows first, until the experience and options are complete and solid.
Then, gradually: macOS, iPhone and Android versions, and later an
ecosystem between devices (notifications and continuity between your
SF Surf devices), always light, safe and non-profit. No dates promised:
each step ships only when it is ready and tested.

ويندوز أولاً، حتى تكتمل التجربة والخيارات وتولي قوية. من بعد، بالتدريج:
نسخ macOS وiPhone وAndroid، ومن بعد منظومة بين الأجهزة (إشعارات
واستمرارية بين أجهزة SF Surf تاعك)، دايماً خفيف وآمن وغير ربحي.
بلا وعود بتواريخ: كل خطوة تخرج غير كي تجهز وتتجرب.
