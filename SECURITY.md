# SF Surf security policy / سياسة الأمان

## Reporting a vulnerability
Please report security problems privately first — do not open a public
issue with exploit details. Use GitHub's private vulnerability reporting
on this repository if available (Security tab → Report a vulnerability),
or contact the maintainer through the repository owner
(github.com/epayalgeri-code). Include: version, Windows version, steps to
reproduce, and impact. We will acknowledge, investigate, and credit
reporters who want credit once a fix is released.

## Supported versions
Only the latest release is supported. SF Surf updates in-browser after
your approval; please stay on the latest version.

## Honest scope
SF Surf is an early, non-profit browser built on Microsoft Edge WebView2.
It does not yet provide a real encrypted session vault, password manager,
or anti-phishing engine — features labelled as simulations in the UI are
simulations. The ad/tracker blocker is a light domain/cosmetic filter, not
a guarantee. Your API key (if you add one) is stored in local storage on
your device; protect your Windows account. See `PRIVACY.md`.

## العربية
أبلغ عن الثغرات سراً أولاً (تبويب Security في GitHub إن توفر، أو عبر صاحب
المستودع)، مع رقم النسخة وخطوات إعادة الإنتاج والأثر، ولا تنشر تفاصيل
الاستغلال علناً قبل الإصلاح. الدعم لآخر إصدار فقط. بصدق: SF Surf مبكر
ومبني على WebView2؛ الخزنة المشفرة ومدير كلمات المرور ومكافحة التصيد ليست
حقيقية بعد وما هو موسوم كمحاكاة هو محاكاة. مفتاح API الخاص بك محفوظ
محلياً على جهازك، فاحمِ حساب Windows الخاص بك.
