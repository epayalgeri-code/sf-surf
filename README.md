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
- Local assistant that answers about lightness/security and opens sites by command
  (e.g. «افتح يوتيوب»). مساعد محلي يجاوب ويفتح المواقع بأوامر نصية.
- Tiny footprint: the Windows .exe is about 630 KB. حجم صغير: حوالي 630KB.

### Honest status / بصدق

This is an early build. Browsing, tabs, homepage, menu, panels, PiP and the local
assistant are real. The **encrypted session vault and actually ending sessions are
still labelled simulations** inside the browser, Lightness Lab module costs are
estimates (not measurements), and there is no ad blocker or Chromium/CEF engine yet.

هذه نسخة مبكرة. التصفح والتبويبات والصفحة الرئيسية والقائمة واللوحات والفيديو
العائم والمساعد المحلي حقيقيون. أما **الخزنة المشفرة وإنهاء الجلسات فعلياً فما زالا
محاكاة موسومة** داخل المتصفح، وتكاليف مختبر الخفة تقديرات لا قياسات، ولا يوجد
حاجب إعلانات ولا محرك Chromium/CEF بعد.

## Run / التشغيل (Windows 10/11 x64)

1. Download the release zip and extract it. حمّل ملف الإصدار وفك ضغطه.
2. Keep `SF-Surf.exe` and `WebView2Loader.dll` in the same folder.
   خلي `SF-Surf.exe` و`WebView2Loader.dll` في نفس المجلد.
3. Open `SF-Surf.exe`. افتح `SF-Surf.exe`.

The Microsoft Edge WebView2 Runtime is required (already present with Edge / Windows 11).
The .exe is not code-signed yet, so Windows SmartScreen may warn:
choose **More info → Run anyway**.

يلزم Microsoft Edge WebView2 Runtime (موجود مع Edge / Windows 11).
الملف غير موقّع رقمياً بعد، فقد يحذّر SmartScreen: اختر **More info → Run anyway**.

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
