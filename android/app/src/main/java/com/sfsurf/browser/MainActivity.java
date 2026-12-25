package com.sfsurf.browser;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.graphics.Color;
import android.net.Uri;
import android.net.http.SslError;
import android.os.Bundle;
import android.os.Environment;
import android.text.InputType;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.webkit.CookieManager;
import android.webkit.DownloadListener;
import android.webkit.PermissionRequest;
import android.webkit.SslErrorHandler;
import android.webkit.URLUtil;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.PopupMenu;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import java.io.ByteArrayInputStream;
import java.net.URLEncoder;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * SF Surf for Android — first prototype (جوال).
 * Honest engine: Android WebView. No AndroidX, no ads, no tracking,
 * only INTERNET permission. Ad/tracker blocking is host-based (not 100%).
 * Non-profit. Built by Fouad, an Algerian developer.
 */
public class MainActivity extends Activity {

    private static final int GREEN = 0xFF0E7A3D;
    private static final int RED = 0xFFD7263D;
    private static final String HOME = "about:sfhome";
    private static final String[] LANGS = {"ar", "fr", "en", "zh", "es", "de", "tr"};
    private static final String[] LANG_NAMES = {
            "العربية", "Français", "English", "简体中文", "Español", "Deutsch", "Türkçe"};

    // Small curated ad/tracker host list (suffix match). Host-based only.
    private static final String[] BLOCK_HOSTS = {
            "doubleclick.net", "googlesyndication.com", "googleadservices.com",
            "google-analytics.com", "googletagmanager.com", "adservice.google.com",
            "facebook.net", "connect.facebook.net", "analytics.twitter.com",
            "ads.twitter.com", "amazon-adsystem.com", "adnxs.com", "adsrvr.org",
            "criteo.com", "criteo.net", "taboola.com", "outbrain.com",
            "scorecardresearch.com", "quantserve.com", "hotjar.com",
            "mixpanel.com", "segment.io", "amplitude.com", "fullstory.com",
            "moatads.com", "rubiconproject.com", "pubmatic.com", "openx.net",
            "casalemedia.com", "smartadserver.com", "teads.tv", "yieldmo.com",
            "sharethrough.com", "media.net", "zedo.com", "adcolony.com",
            "applovin.com", "unityads.unity3d.com", "vungle.com", "chartbeat.com",
            "newrelic.com", "nr-data.net", "sentry.io", "bugsnag.com",
            "yandex.ru", "mc.yandex.ru", "clarity.ms", "bat.bing.com",
            "ads.linkedin.com", "snap.licdn.com", "analytics.tiktok.com",
            "ads.tiktok.com", "pinterest.com", "ct.pinterest.com"
    };

    private static class Tab {
        WebView web;
        String title = "SF Surf";
        String url = HOME;
    }

    private final List<Tab> tabs = new ArrayList<>();
    private int current = -1;
    private int blockedCount = 0;
    private boolean adBlock = true;

    private FrameLayout container;
    private LinearLayout tabStrip;
    private EditText address;
    private ProgressBar progress;
    private Button backBtn, fwdBtn, reloadBtn;
    private SharedPreferences prefs;

    @Override
    protected void attachBaseContext(Context base) {
        SharedPreferences p = base.getSharedPreferences("sf", MODE_PRIVATE);
        String lang = p.getString("lang", null);
        if (lang != null) {
            Locale loc = "zh".equals(lang) ? Locale.SIMPLIFIED_CHINESE : new Locale(lang);
            Locale.setDefault(loc);
            Configuration c = new Configuration(base.getResources().getConfiguration());
            c.setLocale(loc);
            c.setLayoutDirection(loc);
            super.attachBaseContext(base.createConfigurationContext(c));
        } else {
            super.attachBaseContext(base);
        }
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        prefs = getSharedPreferences("sf", MODE_PRIVATE);
        adBlock = prefs.getBoolean("adblock", true);
        buildUi();
        String start = null;
        if (getIntent() != null && Intent.ACTION_VIEW.equals(getIntent().getAction())
                && getIntent().getData() != null) {
            start = getIntent().getDataString();
        }
        newTab(start);
    }

    private int dp(int v) {
        return (int) (v * getResources().getDisplayMetrics().density + 0.5f);
    }

    private Button iconBtn(String text, String desc) {
        Button b = new Button(this);
        b.setText(text);
        b.setTextSize(18);
        b.setTextColor(Color.DKGRAY);
        b.setBackgroundColor(Color.TRANSPARENT);
        b.setContentDescription(desc);
        b.setPadding(dp(6), 0, dp(6), 0);
        b.setMinWidth(dp(44));
        b.setMinimumWidth(dp(44));
        return b;
    }

    private void buildUi() {
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.WHITE);

        // Tab strip (top, like desktop)
        HorizontalScrollView stripScroll = new HorizontalScrollView(this);
        stripScroll.setHorizontalScrollBarEnabled(false);
        stripScroll.setBackgroundColor(0xFFF2F2F2);
        tabStrip = new LinearLayout(this);
        tabStrip.setOrientation(LinearLayout.HORIZONTAL);
        tabStrip.setPadding(dp(4), dp(4), dp(4), dp(4));
        stripScroll.addView(tabStrip);
        root.addView(stripScroll, new LinearLayout.LayoutParams(-1, dp(44)));

        // Address bar row
        LinearLayout bar = new LinearLayout(this);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        bar.setGravity(Gravity.CENTER_VERTICAL);
        bar.setPadding(dp(2), dp(2), dp(2), dp(2));

        backBtn = iconBtn("‹", getString(R.string.back));
        fwdBtn = iconBtn("›", getString(R.string.forward));
        reloadBtn = iconBtn("⟳", getString(R.string.reload));
        backBtn.setOnClickListener(v -> { if (cur() != null && cur().web.canGoBack()) cur().web.goBack(); });
        fwdBtn.setOnClickListener(v -> { if (cur() != null && cur().web.canGoForward()) cur().web.goForward(); });
        reloadBtn.setOnClickListener(v -> { if (cur() != null) cur().web.reload(); });

        address = new EditText(this);
        address.setHint(R.string.hint);
        address.setSingleLine(true);
        address.setTextSize(15);
        address.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        address.setImeOptions(EditorInfo.IME_ACTION_GO);
        address.setSelectAllOnFocus(true);
        address.setBackgroundColor(0xFFF2F2F2);
        address.setPadding(dp(12), dp(8), dp(12), dp(8));
        address.setOnEditorActionListener((v, actionId, ev) -> {
            if (actionId == EditorInfo.IME_ACTION_GO
                    || (ev != null && ev.getKeyCode() == KeyEvent.KEYCODE_ENTER)) {
                navigate(address.getText().toString().trim());
                return true;
            }
            return false;
        });

        Button menuBtn = iconBtn("⋮", getString(R.string.menu));
        menuBtn.setOnClickListener(this::showMenu);

        bar.addView(backBtn);
        bar.addView(fwdBtn);
        bar.addView(reloadBtn);
        bar.addView(address, new LinearLayout.LayoutParams(0, -2, 1f));
        bar.addView(menuBtn);
        root.addView(bar);

        progress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        progress.getProgressDrawable().setColorFilter(GREEN, android.graphics.PorterDuff.Mode.SRC_IN);
        progress.setMax(100);
        progress.setVisibility(View.GONE);
        root.addView(progress, new LinearLayout.LayoutParams(-1, dp(3)));

        container = new FrameLayout(this);
        root.addView(container, new LinearLayout.LayoutParams(-1, 0, 1f));

        setContentView(root);
    }

    private Tab cur() {
        return (current >= 0 && current < tabs.size()) ? tabs.get(current) : null;
    }

    private WebView makeWebView(final Tab tab) {
        WebView w = new WebView(this);
        WebSettings s = w.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setLoadWithOverviewMode(true);
        s.setUseWideViewPort(true);
        s.setBuiltInZoomControls(true);
        s.setDisplayZoomControls(false);
        s.setSupportZoom(true);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        s.setGeolocationEnabled(false);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        s.setSafeBrowsingEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(true);
        CookieManager.getInstance().setAcceptThirdPartyCookies(w, false);

        w.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest req) {
                if (adBlock && req.getUrl() != null) {
                    String host = req.getUrl().getHost();
                    if (host != null && isBlocked(host.toLowerCase(Locale.ROOT))) {
                        blockedCount++;
                        return new WebResourceResponse("text/plain", "utf-8",
                                new ByteArrayInputStream(new byte[0]));
                    }
                }
                return super.shouldInterceptRequest(view, req);
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest req) {
                String u = req.getUrl() == null ? "" : req.getUrl().toString();
                if (u.startsWith("http://") || u.startsWith("https://") || u.startsWith("about:")) {
                    return false;
                }
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(u)));
                } catch (Exception ignored) { }
                return true;
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                tab.url = url;
                if (tab == cur()) refreshChrome();
                refreshTabs();
            }

            @Override
            public void onReceivedSslError(WebView view, SslErrorHandler handler, SslError error) {
                handler.cancel();
                Toast.makeText(MainActivity.this, R.string.ssl_error, Toast.LENGTH_LONG).show();
            }
        });

        w.setWebChromeClient(new WebChromeClient() {
            @Override
            public void onProgressChanged(WebView view, int p) {
                if (tab != cur()) return;
                progress.setProgress(p);
                progress.setVisibility(p >= 100 ? View.GONE : View.VISIBLE);
            }

            @Override
            public void onReceivedTitle(WebView view, String title) {
                if (title != null && !title.isEmpty()) tab.title = title;
                refreshTabs();
            }

            @Override
            public void onPermissionRequest(PermissionRequest request) {
                // Deny camera/mic/etc by default (درع rule).
                request.deny();
            }
        });

        w.setDownloadListener(new DownloadListener() {
            @Override
            public void onDownloadStart(String url, String ua, String cd, String mime, long len) {
                try {
                    DownloadManager.Request r = new DownloadManager.Request(Uri.parse(url));
                    r.setMimeType(mime);
                    r.addRequestHeader("User-Agent", ua);
                    String name = URLUtil.guessFileName(url, cd, mime);
                    r.setTitle(name);
                    r.setNotificationVisibility(
                            DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
                    r.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name);
                    DownloadManager dm = (DownloadManager) getSystemService(DOWNLOAD_SERVICE);
                    dm.enqueue(r);
                    Toast.makeText(MainActivity.this, R.string.download_started, Toast.LENGTH_SHORT).show();
                } catch (Exception ignored) { }
            }
        });
        return w;
    }

    private boolean isBlocked(String host) {
        for (String b : BLOCK_HOSTS) {
            if (host.equals(b) || host.endsWith("." + b)) return true;
        }
        return false;
    }

    private String homeHtml() {
        String welcome = getString(R.string.welcome);
        String sub = getString(R.string.welcome_sub);
        String hint = getString(R.string.search_hint);
        boolean rtl = "ar".equals(Locale.getDefault().getLanguage());
        return "<!doctype html><html dir='" + (rtl ? "rtl" : "ltr") + "'><head>"
                + "<meta name='viewport' content='width=device-width,initial-scale=1'>"
                + "<style>body{font-family:sans-serif;background:#fff;color:#222;text-align:center;"
                + "padding:12vh 24px}h1{font-size:34px;margin:0}.s{color:#0e7a3d}.f{color:#d7263d}"
                + "p{color:#666}form{margin-top:32px}input{width:100%;max-width:480px;padding:14px 18px;"
                + "font-size:17px;border:2px solid #0e7a3d;border-radius:28px;outline:none;box-sizing:border-box}"
                + "</style></head><body>"
                + "<h1><span class='s'>SF</span> <span class='f'>Surf</span></h1>"
                + "<p>" + welcome + "<br>" + sub + "</p>"
                + "<form action='https://duckduckgo.com/' method='get'>"
                + "<input name='q' placeholder='" + hint + "' autocomplete='off'></form>"
                + "</body></html>";
    }

    private void loadHome(Tab tab) {
        tab.url = HOME;
        tab.title = "SF Surf";
        tab.web.loadDataWithBaseURL("about:sfhome", homeHtml(), "text/html", "utf-8", null);
    }

    private void newTab(String url) {
        Tab tab = new Tab();
        tab.web = makeWebView(tab);
        tabs.add(tab);
        container.addView(tab.web, new FrameLayout.LayoutParams(-1, -1));
        selectTab(tabs.size() - 1);
        if (url == null || url.isEmpty()) loadHome(tab);
        else tab.web.loadUrl(url);
        refreshTabs();
        refreshChrome();
    }

    private void closeTab(int idx) {
        if (idx < 0 || idx >= tabs.size()) return;
        Tab t = tabs.remove(idx);
        container.removeView(t.web);
        t.web.destroy();
        if (tabs.isEmpty()) {
            current = -1;
            newTab(null);
            return;
        }
        selectTab(Math.min(idx, tabs.size() - 1));
        refreshTabs();
        refreshChrome();
    }

    private void selectTab(int idx) {
        current = idx;
        for (int i = 0; i < tabs.size(); i++) {
            tabs.get(i).web.setVisibility(i == idx ? View.VISIBLE : View.GONE);
        }
        refreshTabs();
        refreshChrome();
    }

    private void refreshTabs() {
        tabStrip.removeAllViews();
        for (int i = 0; i < tabs.size(); i++) {
            final int idx = i;
            Tab t = tabs.get(i);
            LinearLayout chip = new LinearLayout(this);
            chip.setOrientation(LinearLayout.HORIZONTAL);
            chip.setGravity(Gravity.CENTER_VERTICAL);
            chip.setPadding(dp(10), dp(5), dp(4), dp(5));
            chip.setBackgroundColor(i == current ? Color.WHITE : 0xFFE4E4E4);
            TextView label = new TextView(this);
            String title = t.title == null ? "SF Surf" : t.title;
            if (title.length() > 18) title = title.substring(0, 18) + "…";
            label.setText(title);
            label.setTextSize(13);
            label.setTextColor(i == current ? GREEN : Color.DKGRAY);
            label.setMaxLines(1);
            Button x = new Button(this);
            x.setText("✕");
            x.setTextSize(11);
            x.setTextColor(RED);
            x.setBackgroundColor(Color.TRANSPARENT);
            x.setPadding(dp(6), 0, dp(6), 0);
            x.setMinWidth(dp(32));
            x.setMinimumWidth(dp(32));
            x.setContentDescription(getString(R.string.close_tab));
            x.setOnClickListener(v -> closeTab(idx));
            chip.addView(label);
            chip.addView(x);
            chip.setOnClickListener(v -> selectTab(idx));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-2, -2);
            lp.setMargins(dp(2), 0, dp(2), 0);
            tabStrip.addView(chip, lp);
        }
        Button plus = new Button(this);
        plus.setText("+");
        plus.setTextSize(18);
        plus.setTextColor(GREEN);
        plus.setBackgroundColor(Color.TRANSPARENT);
        plus.setContentDescription(getString(R.string.new_tab));
        plus.setOnClickListener(v -> newTab(null));
        tabStrip.addView(plus);
    }

    private void refreshChrome() {
        Tab t = cur();
        if (t == null) return;
        String url = t.web.getUrl();
        if (url == null) url = t.url;
        if (HOME.equals(url) || url.startsWith("about:sfhome")) address.setText("");
        else if (!address.isFocused()) address.setText(url);
        backBtn.setEnabled(t.web.canGoBack());
        fwdBtn.setEnabled(t.web.canGoForward());
        backBtn.setAlpha(t.web.canGoBack() ? 1f : 0.35f);
        fwdBtn.setAlpha(t.web.canGoForward() ? 1f : 0.35f);
    }

    private void navigate(String input) {
        Tab t = cur();
        if (t == null || input.isEmpty()) return;
        String url;
        if (input.startsWith("http://") || input.startsWith("https://")) {
            url = input;
        } else if (input.contains(".") && !input.contains(" ")) {
            url = "https://" + input;
        } else {
            try {
                url = "https://duckduckgo.com/?q=" + URLEncoder.encode(input, "UTF-8");
            } catch (Exception e) {
                url = "https://duckduckgo.com/";
            }
        }
        t.web.loadUrl(url);
        address.clearFocus();
    }

    private void showMenu(View anchor) {
        PopupMenu menu = new PopupMenu(this, anchor);
        menu.getMenu().add(0, 1, 0, R.string.new_tab);
        menu.getMenu().add(0, 2, 1, R.string.home);
        menu.getMenu().add(0, 3, 2, adBlock ? R.string.adblock_on : R.string.adblock_off);
        menu.getMenu().add(0, 4, 3, getString(R.string.blocked_count, blockedCount));
        menu.getMenu().add(0, 5, 4, R.string.language);
        menu.getMenu().add(0, 6, 5, R.string.share);
        menu.getMenu().add(0, 7, 6, R.string.copy_link);
        menu.getMenu().add(0, 8, 7, R.string.about);
        menu.setOnMenuItemClickListener(item -> {
            Tab t = cur();
            switch (item.getItemId()) {
                case 1: newTab(null); return true;
                case 2: if (t != null) { loadHome(t); refreshChrome(); refreshTabs(); } return true;
                case 3:
                    adBlock = !adBlock;
                    prefs.edit().putBoolean("adblock", adBlock).apply();
                    Toast.makeText(this, adBlock ? R.string.adblock_on : R.string.adblock_off,
                            Toast.LENGTH_SHORT).show();
                    if (t != null) t.web.reload();
                    return true;
                case 5: pickLanguage(); return true;
                case 6:
                    if (t != null && t.web.getUrl() != null) {
                        Intent send = new Intent(Intent.ACTION_SEND);
                        send.setType("text/plain");
                        send.putExtra(Intent.EXTRA_TEXT, t.web.getUrl());
                        startActivity(Intent.createChooser(send, getString(R.string.share)));
                    }
                    return true;
                case 7:
                    if (t != null && t.web.getUrl() != null) {
                        ClipboardManager cm = (ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
                        cm.setPrimaryClip(ClipData.newPlainText("url", t.web.getUrl()));
                        Toast.makeText(this, R.string.copied, Toast.LENGTH_SHORT).show();
                    }
                    return true;
                case 8:
                    new AlertDialog.Builder(this)
                            .setTitle(R.string.about)
                            .setMessage(R.string.about_text)
                            .setPositiveButton(android.R.string.ok, null)
                            .show();
                    return true;
                default: return false;
            }
        });
        menu.show();
    }

    private void pickLanguage() {
        new AlertDialog.Builder(this)
                .setTitle(R.string.language)
                .setItems(LANG_NAMES, (d, which) -> {
                    prefs.edit().putString("lang", LANGS[which]).apply();
                    recreate();
                })
                .show();
    }

    @Override
    public void onBackPressed() {
        Tab t = cur();
        if (t != null && t.web.canGoBack()) t.web.goBack();
        else super.onBackPressed();
    }

    @Override
    protected void onDestroy() {
        for (Tab t : tabs) t.web.destroy();
        super.onDestroy();
    }
}
