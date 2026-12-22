# SF Surf on the Microsoft Store — free signing path

Why: the GitHub `.exe` is unsigned, so SmartScreen says "unknown publisher".
A Microsoft Store (MSIX) install is **signed by Microsoft** with the publisher
identity — no certificate to buy, no SmartScreen warning for Store installs,
plus Store hosting and updates. The GitHub zip stays unsigned; we say so
honestly and never fake a signature.

## Steps (Fouad, once)

1. Register as a developer (free for individuals):
   <https://storedeveloper.microsoft.com> — identity verification required.
2. Reserve the app name **SF Surf** in Partner Center.
3. Open *Product identity* and copy the three exact values into
   `msix/AppxManifest.xml`: Package/Identity/Name, Publisher, and
   PublisherDisplayName (replace the `REPLACE_WITH_*` placeholders).
4. On Windows with the Windows SDK installed, put `SF-Surf.exe` +
   `WebView2Loader.dll` beside `msix/` and run
   `powershell -ExecutionPolicy Bypass -File msix\build-msix.ps1`.
5. Upload `SF-Surf.msix` in Partner Center, fill the listing (description,
   screenshots, age rating, privacy policy URL — `PRIVACY.md` in this repo),
   and submit for certification.
6. After certification, link the Store page from the README and the browser;
   keep GitHub releases for people who prefer the zip.

Notes: MSIX version is four-part (`0.1.32.0`) and must increase every
submission. WebView2 Runtime is already on Windows 11 / with Edge; declare it
in the listing notes. In-app self-update must be disabled or defer to the
Store for Store installs (Store policy) — decide before submitting.
