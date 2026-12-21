# SF Surf

**متصفح خفيف ⚖ آمن 🛡 غير ربحي ❤** — A light, safe, non-profit browser.

SF Surf is a free, non-profit Windows browser built in Rust (tao + wry / WebView2),
with a white / green / red identity. It aims to be lighter and safer than the big
browsers, without ads, tracking, or selling user data — ever.

متصفح ويندوز مجاني وغير ربحي، مبني بـ Rust، بهوية بيضاء وخضراء وحمراء.
الهدف: أخف وأأمن من المتصفحات الكبيرة، بلا إعلانات، بلا تتبّع، وبلا بيع لبيانات المستخدمين — أبداً.

## Features today / المزايا الحالية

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
  domains at the WebView2 resource level, hides common ad slots (incl.
  YouTube overlays/banners), auto-clicks YouTube skip buttons, shows a
  blocked counter, with a toggle and per-site whitelist. Honest limit: some
  in-stream/server-side YouTube ads may remain; playback/login untouched.
  **حاجب إعلانات** خفيف مفعّل افتراضياً مع عدّاد وقائمة بيضاء لكل موقع؛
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
  Current version: 0.1.5 (startup-hang fix: 0.1.4 could freeze on open — a double mutex lock in tab creation deadlocked the UI thread; adblock filtering now never blocks WebView2's resource thread, blocked-event notifications are throttled, and lightweight events no longer trigger full re-renders. Light ad/tracker blocking — WebView2 resource filtering, cosmetic hiding, YouTube skip, counter, toggle + per-site whitelist; real downloads to the Downloads folder with a
  completion toast — open file / show in folder — plus a local History list
  in the ⋮ menu: search, open, delete, clear all, today/earlier; ⋮ menu fix
  from 0.1.3 kept). Note: updating *to* 0.1.5 from an older build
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

### Windows SmartScreen — « Éditeur inconnu » / الناشر غير معروف

**Français :** Au premier lancement, Windows peut afficher « Windows a protégé
votre ordinateur » et, dans *Informations complémentaires*, « Éditeur :
inconnu ». C'est normal pour l'instant : le fichier `SF-Surf.exe` n'est **pas
encore signé numériquement** (pas de certificat de signature de code). Les
informations du fichier (produit « SF Surf », société « ORNBUZZ / Leonardo »,
version) sont bien intégrées, mais elles ne remplacent pas une signature.
Si vous avez téléchargé SF Surf depuis le dépôt officiel
(github.com/epayalgeri-code/sf-surf), cliquez **Informations complémentaires →
Exécuter quand même** (*More info → Run anyway*).
La vraie correction, plus tard : un certificat de signature de code
(OV, EV ou Azure Trusted Signing) au nom de l'éditeur ; la réputation
SmartScreen se construit ensuite avec les téléchargements. Aucun certificat
n'est disponible pour le moment, et nous ne simulons pas de signature.

**العربية:** عند أول تشغيل قد يعرض Windows رسالة «Windows a protégé votre
ordinateur» وفي *Informations complémentaires* يظهر «Éditeur : inconnu»
(الناشر غير معروف). هذا عادي حالياً: ملف `SF-Surf.exe` **غير موقّع رقمياً
بعد** (لا توجد شهادة توقيع كود). معلومات الملف (المنتج «SF Surf»، الشركة
«ORNBUZZ / Leonardo»، رقم النسخة) مضمّنة فيه، لكنها لا تعوّض التوقيع.
إذا حمّلت SF Surf من المستودع الرسمي (github.com/epayalgeri-code/sf-surf)
اضغط **Informations complémentaires ← Exécuter quand même**
(*More info → Run anyway*).
الحل الحقيقي لاحقاً: شهادة توقيع كود (OV أو EV أو Azure Trusted Signing)
باسم الناشر، وسمعة SmartScreen تُبنى بعدها مع التحميلات. لا توجد شهادة
حالياً، ولا نمثّل أي توقيع وهمي.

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
- Optional transparent donations only; they never unlock security or core features.
  تبرعات اختيارية شفافة فقط، ولا تفتح أبداً الأمان أو المزايا الأساسية.
- Data stays on your device. البيانات تبقى على جهازك.
- See [LICENSE](LICENSE) for the anti-exploitation terms.
  شوف [LICENSE](LICENSE) لشروط منع الاستغلال.

## License / الترخيص

SF Surf Non-Profit License — free for personal, non-commercial use.
See [LICENSE](LICENSE). رخصة SF Surf غير الربحية — مجاني للاستعمال الشخصي غير التجاري.
