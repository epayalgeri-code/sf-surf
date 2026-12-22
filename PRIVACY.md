# SF Surf privacy / الخصوصية

Last updated: 2026-12-22. Plain-language summary of what the current build
actually does. If the code and this file ever disagree, the code wins and
this file must be fixed — please report it (see `SECURITY.md`).

## What SF Surf does NOT do
- No ads, no tracking, no analytics, no telemetry, no sale of user data.
- No account, no sign-up, no cloud sync operated by SF Surf.
- Nothing is sent to Leonardo / ORNBUZZ by the browser.

## Data that stays on your device
Stored locally in your SF Surf profile folder (`%LOCALAPPDATA%\SFSurf` on
Windows) and in the browser's local storage:
- Browsing history (title, URL, time; last 500 entries) — view, search,
  delete one or clear all in the ⋮ menu. Private tabs are excluded from
  history/session restore and their isolated profile is erased when the
  last private tab closes. Additional profiles keep separate cookies/
  storage/cache on your device.
- Language choice, ad-blocker on/off and per-site whitelist, lightness
  module switches.
- Downloads go to your Windows Downloads folder.
- Cookies and site data are managed by the Microsoft Edge WebView2 engine
  in the local profile, like in other browsers. Websites you visit can see
  your IP address and whatever you give them; their own privacy policies
  apply. SF Surf's ad/tracker blocker reduces known ad/tracker requests
  but cannot make browsing anonymous.

## Assistant and your API key
- Without a key, the assistant runs locally (page summary from the page's
  own text, selection explanation, open/search commands).
- If you add your own API key (Muse / Gemini / ChatGPT / OpenAI-compatible),
  the key is stored **only on your device** (local storage), never in this
  repository and never sent anywhere except directly to the provider you
  chose, over HTTPS, when you use the assistant. The text you ask it to
  summarize/translate/answer is sent to that provider under **their** terms
  and privacy policy. You can switch provider or delete the key anytime in
  the assistant panel; deleting removes it from local storage.
- Never share your API key. Anyone with the key can spend your quota.

## Translation (your choice)
Translation sends only the text you choose, only when you press translate,
only to the provider you selected: your own AI assistant provider, MyMemory
free service, or Google Translate (external page, selection/manual text).
YouTube live caption translation uses MyMemory only, because your API key
must never reach page JavaScript. No silent sending.

## Update check (GitHub)
On startup, and when you tap "check for updates", SF Surf makes one HTTPS
request to `api.github.com` to read the latest release of
`epayalgeri-code/sf-surf`, and — only if you approve an update — downloads
the release zip from GitHub. GitHub sees your IP address and standard
request metadata, under GitHub's privacy policy. No identifier, history or
personal data is sent by SF Surf in that request.

## Children, donations
SF Surf is a general-purpose browser, not directed at children. Optional
donations are handled by Stripe under its terms when you press the coffee
button; SF Surf itself does not process or store card data, and no bank
account details are shown in the app.

## العربية
SF Surf بلا إعلانات، بلا تتبّع، بلا تحليلات، بلا بيع بيانات، وبلا حساب.
لا شيء يُرسَل إلى Leonardo / ORNBUZZ. السجل (العنوان والرابط والوقت، آخر
500) واللغة وإعدادات حاجب الإعلانات تبقى على جهازك فقط، ويمكنك مسح السجل
من قائمة ⋮. التبويبات الخاصة ما تدخلش السجل وبروفايلها المعزول يتمسح كي تسكر آخر تبويب خاص. التحميلات تروح لمجلد Downloads. الكوكيز
يديرها محرك WebView2 محلياً، والمواقع التي تزورها ترى عنوان IP الخاص بك
وتخضع لسياساتها هي. المساعد بلا مفتاح يعمل محلياً؛ وإذا أضفت مفتاح API
الخاص بك (Muse أو Gemini أو ChatGPT أو مزود متوافق) يُحفظ على جهازك فقط،
ولا يُرسَل إلا مباشرة إلى المزود الذي اخترته عند الاستعمال، والنص الذي
تطلب تلخيصه أو ترجمته يذهب لذلك المزود بشروطه هو. يمكنك حذف المفتاح في أي
وقت، ولا تشاركه مع أحد. عند التشغيل يتحقق SF Surf مرة واحدة من آخر إصدار
عبر `api.github.com`، ولا يحمّل التحديث إلا بموافقتك؛ GitHub يرى عنوان IP
وفق سياسته، ولا نرسل أي بيانات شخصية في ذلك الطلب.
