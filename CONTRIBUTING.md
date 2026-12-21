# Contributing to SF Surf / المساهمة

Thanks for helping a light, safe, non-profit browser. By contributing you
agree to the SF Surf Non-Profit License (`LICENSE`): contributions are
licensed under the same non-commercial, anti-exploitation terms, and the
SF Surf name/logo stay protected (`TRADEMARK.md`).

## Developer Certificate of Origin (DCO)
Every commit must be signed off, certifying you wrote the contribution or
have the right to submit it under the project license:

```
Signed-off-by: Your Name <your@email.example>
```

Use `git commit -s`. By signing off you agree to the DCO 1.1
(developercertificate.org). Contributions without sign-off may be asked to
amend before merging. Do not contribute code you do not have rights to,
and never commit secrets, API keys or personal data.

## Ground rules
- **Lightness first**: every feature is judged against the lightness
  budget (fast start, low RAM, small installer). Prefer lazy/optional
  modules over always-on weight.
- **No exploitation**: no ads, tracking, telemetry, data sale, dark
  patterns, or paid placement — in code or in proposals.
- **Honesty**: label simulations as simulations; never claim a security
  feature works before it does. Update `README.md`, `PRIVACY.md` and
  `THIRD_PARTY_NOTICES.md` when behaviour or dependencies change.
- **Tabs on top**, floating ⋮ menu, panels hidden by default; white /
  green / red identity; Arabic/French/English (and the other UI languages)
  kept in sync where you touch strings.
- Keep changes focused; explain what you tested (Windows version, steps).
  Security issues go through `SECURITY.md`, not public issues.
- Be respectful: see `CODE_OF_CONDUCT.md`.

## العربية
بمساهمتك توافق على رخصة SF Surf غير الربحية وعلى حماية الاسم والشعار.
كل commit لازم يكون موقّعاً بـ `Signed-off-by: اسمك <بريدك>` (`git commit -s`)
وفق DCO 1.1، شهادة بأنك صاحب المساهمة أو لك حق تقديمها. لا تساهم بكود لا
تملك حقوقه، ولا ترفع أسراراً أو مفاتيح API أو بيانات شخصية. القواعد: الخفة
أولاً، لا إعلانات ولا تتبّع ولا بيع بيانات، الصدق في وسم المحاكاة، تحديث
الوثائق عند تغيير السلوك أو التبعيات، والاحترام المتبادل.
