#![windows_subsystem = "windows"]
use serde_json::json;
use tao::{dpi::{LogicalPosition, LogicalSize, PhysicalPosition}, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy}, platform::windows::WindowBuilderExtWindows, window::{Window, WindowBuilder}};
use wry::{NewWindowResponse, PageLoadEvent, ProxyConfig, ProxyEndpoint, Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

const VERSION: &str = env!("CARGO_PKG_VERSION");
enum Ev { Cmd(String), Open(u32, String), Title(u32, String), Load(u32, bool, String), Page(String), DlStart(String), DlDone(String, bool), Blocked, UpdProgress(u32), UpdDone(Result<std::path::PathBuf, String>), Perm(u64, String, String), PermSaved, Slept(u32, bool), NavErr(u32, i32), FindRes(String), Shot(String, bool, bool), ApiDone(String), SafeBlocked(bool) }
struct Tab { id: u32, view: WebView, title: String, loading: bool, home: bool, settings: bool, panel: String, last: std::time::Instant, sleeping: bool, mem_low: bool, zoom: f64, err_url: String, private: bool, profile: String, shown: bool }
const PANELS: &[&str] = &["sec","perm","vpn","lite","bot","open","upd","ad","hist","dl","lang","look","fav","prof","ext","tr"];

// ---- الترجمة الحية (0.1.31) ----
// النص يخرج غير للمزوّد اللي يختارو المستخدم وبضغطتو (المنطق في
// settings.html). هنا غير جمع النص من الصفحة/الفيديو وتطبيق الترجمة
// في بلاصتها. مفتاح API ما يوصلش أبداً لJavaScript تاع الصفحة.
// الفيديو: مسار الترجمة المكتوبة برك؛ بلا subtitles ما كانش تزييف
// سماع صوت محلي.
const TR_PAGE_JS: &str = r#"(()=>{try{
if(window.__sfTrRestore)__sfTrRestore();
const nodes=[];let total=0;
const w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT,{acceptNode(n){
const p=n.parentElement;if(!p)return 2;
if(['SCRIPT','STYLE','NOSCRIPT','TEXTAREA','INPUT','CODE','PRE','SELECT','OPTION'].includes(p.tagName))return 2;
if(p.closest('[contenteditable="true"]'))return 2;
const t=n.nodeValue.trim();if(t.length<2)return 2;
if(!/[^\d\s\p{P}\p{S}]/u.test(t))return 2;
const r=p.getBoundingClientRect();if(r.width==0||r.height==0)return 2;
return 1}});
let n;while((n=w.nextNode())&&nodes.length<250&&total<12000){nodes.push(n);total+=n.nodeValue.trim().length}
window.__sfTrOrig=nodes.map(x=>x.nodeValue);
window.__sfTrApply=a=>{nodes.forEach((x,i)=>{if(a[i]){const l=x.nodeValue.match(/^\s*/)[0],t=x.nodeValue.match(/\s*$/)[0];x.nodeValue=l+a[i]+t}});return nodes.length};
window.__sfTrRestore=()=>{nodes.forEach((x,i)=>x.nodeValue=window.__sfTrOrig[i])};
return {kind:'page',title:document.title,limited:total>=12000||nodes.length>=250,segs:nodes.map(x=>x.nodeValue.trim())};
}catch(e){return {kind:'page',segs:[],err:String(e)}}})()"#;
const TR_VIDEO_JS: &str = r#"(()=>{try{
const vids=[...document.querySelectorAll('video')];let best=null;
for(const v of vids){for(const tr of v.textTracks||[]){
if((tr.kind=='subtitles'||tr.kind=='captions')&&tr.cues&&tr.cues.length){best={v,tr};break}}if(best)break}
if(!best){const yt=/(^|\.)youtube\.com$/.test(location.hostname);
if(yt&&vids.length){const btn=document.querySelector('.ytp-subtitles-button');
if(btn&&btn.getAttribute('aria-pressed')!='true')btn.click();
return {kind:'video',segs:[],yt:true,hasVideo:true}}
return {kind:'video',segs:[],nocap:true,hasVideo:vids.length>0}}
const v=best.v,tr=best.tr;tr.mode='hidden';
const cues=[...tr.cues].slice(0,600);
window.__sfTrVidApply=(a,speak,lang)=>{
let ov=document.getElementById('sf-tr-ov');
if(!ov){ov=document.createElement('div');ov.id='sf-tr-ov';
ov.style.cssText='position:fixed;left:50%;transform:translateX(-50%);bottom:9%;z-index:2147483647;max-width:min(860px,94vw);background:rgba(10,18,14,.88);color:#fff;font:600 clamp(17px,2.6vw,26px)/1.45 system-ui,sans-serif;text-align:center;padding:10px 18px;border-radius:14px;pointer-events:none;display:none';
document.body.append(ov)}
const show=()=>{const act=[...tr.activeCues||[]];
if(!act.length){ov.style.display='none';return}
const txt=act.map(c=>a[cues.indexOf(c)]||'').filter(Boolean).join(' ');
if(txt){ov.textContent=txt;ov.style.display='block';
if(speak&&window.speechSynthesis){speechSynthesis.cancel();
const u=new SpeechSynthesisUtterance(txt);u.lang=lang;u.rate=1.05;speechSynthesis.speak(u)}}
else ov.style.display='none'};
tr.oncuechange=show;show();
window.__sfTrVidStop=()=>{tr.oncuechange=null;ov.remove();
if(window.speechSynthesis)speechSynthesis.cancel()};
return cues.length};
return {kind:'video',hasVideo:true,lang:tr.language||'',
segs:cues.map(c=>String(c.text||'').replace(/<[^>]+>/g,'').trim())};
}catch(e){return {kind:'video',segs:[],err:String(e)}}})()"#;

// يوتيوب (0.1.32): يخفي مسار الترجمة، بصح يعرضها في DOM
// (.ytp-caption-segment). نراقبوها ونترجمو كل سطر مباشرة فوق الفيديو
// بـ MyMemory برك — مفتاح API تاع المستخدم ما يوصلش أبداً للصفحة.
fn tr_live_js(lang: &str, speak: bool) -> String {
    format!(r#"(()=>{{try{{
if(window.__sfTrLiveStop)__sfTrLiveStop();
const lang={},speak={};
let ov=document.getElementById('sf-tr-ov');
if(!ov){{ov=document.createElement('div');ov.id='sf-tr-ov';document.body.append(ov)}}
ov.style.cssText='position:fixed;left:50%;transform:translateX(-50%);bottom:12%;z-index:2147483647;max-width:min(860px,94vw);background:rgba(10,18,14,.88);color:#fff;font:600 clamp(17px,2.6vw,26px)/1.45 system-ui,sans-serif;text-align:center;padding:10px 18px;border-radius:14px;pointer-events:none;display:none';
const cap=document.querySelector('.ytp-caption-window-container');
const capPrev=cap?cap.style.opacity:'';
if(cap)cap.style.opacity='0';
const cache={{}};let last='',timer=0,seq=0;
const speakTx=t=>{{if(speak&&window.speechSynthesis){{speechSynthesis.cancel();
const u=new SpeechSynthesisUtterance(t);u.lang=lang;u.rate=1.08;speechSynthesis.speak(u)}}}};
const run=async()=>{{const segs=[...document.querySelectorAll('.ytp-caption-segment')];
const txt=segs.map(s=>s.textContent.trim()).filter(Boolean).join(' ').replace(/\s+/g,' ');
if(!txt){{ov.style.display='none';last='';return}}
if(txt==last)return;last=txt;const my=++seq;
if(cache[txt]){{ov.textContent=cache[txt];ov.style.display='block';speakTx(cache[txt]);return}}
try{{const r=await fetch('https://api.mymemory.translated.net/get?q='+
encodeURIComponent(txt.slice(0,500))+'&langpair='+encodeURIComponent('autodetect|'+lang));
const j=await r.json();const out=j&&j.responseData&&j.responseData.translatedText;
if(my!=seq||!out||/QUERY LENGTH LIMIT|INVALID|MYMEMORY WARNING/i.test(out))return;
cache[txt]=out;ov.textContent=out;ov.style.display='block';speakTx(out)}}catch(e){{}}}};
const obs=new MutationObserver(()=>{{clearTimeout(timer);timer=setTimeout(run,180)}});
obs.observe(document.body,{{childList:true,subtree:true,characterData:true}});
run();
window.__sfTrLiveStop=()=>{{obs.disconnect();clearTimeout(timer);ov.remove();
if(cap)cap.style.opacity=capPrev;if(window.speechSynthesis)speechSynthesis.cancel()}};
window.__sfTrVidStop=window.__sfTrLiveStop;
return true}}catch(e){{return false}}}})()"#, json!(lang), speak)
}

fn settings_panel(url: &str) -> Option<&str> { url.strip_prefix("sf://settings/").filter(|p| PANELS.contains(p)) }
// ---- VPN (0.1.23, مؤقت وبصدق) ----
// Proton Free خدمة خارجية رسمية: SF Surf ما يستعملش سيرفرات Proton وما
// عندوش شراكة مخفية — غير زر للصفحة/التطبيق الرسمي. الدمج الحقيقي الخفيف
// دروك هو بروكسي المستخدم (SOCKS5/HTTP تاع VPN خدام عندو) يتطبق من
// الإقلاع على كل WebView؛ التبديل يحتاج إعادة تشغيل. مفاتيح WireGuard
// ما تتخزنش: النفق نفسه يحتاج driver/صلاحيات وتخزين مشفر وkill-switch
// مقاس، وهادا ما كملش — ما نزيفوش.
type VpnCfg = Option<(String, String, String)>; // (scheme, host, port)
fn valid_vpn(scheme: &str, host: &str, port: &str) -> VpnCfg {
    if !["socks5", "http"].contains(&scheme) { return None; }
    let port_n: u32 = port.parse().ok()?;
    if port_n == 0 || port_n > 65535 { return None; }
    let h = host.trim().to_lowercase();
    if h.is_empty() || h.len() > 253 || h.starts_with(['.', '-']) || h.ends_with(['.', '-'])
        || h.contains("..") || !h.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        return None;
    }
    if h.split('.').any(|l| l.is_empty() || l.len() > 63 || l.starts_with('-') || l.ends_with('-')) { return None; }
    Some((scheme.into(), h, port_n.to_string()))
}
fn parse_vpn(text: &str) -> VpnCfg {
    let f: Vec<&str> = text.trim().split('|').collect();
    if f.len() == 3 { valid_vpn(f[0], f[1], f[2]) } else { None }
}
fn vpn_proxy(cfg: &VpnCfg) -> Option<ProxyConfig> {
    cfg.as_ref().map(|(scheme, host, port)| {
        let ep = ProxyEndpoint { host: host.clone(), port: port.clone() };
        if scheme == "http" { ProxyConfig::Http(ep) } else { ProxyConfig::Socks5(ep) }
    })
}
fn vpn_js(saved: &VpnCfg, active: &VpnCfg, err: bool) -> String {
    let pack = |c: &VpnCfg| match c {
        Some((s, h, p)) => json!({"scheme": s, "host": h, "port": p}),
        None => serde_json::Value::Null,
    };
    format!("setVpn({})", json!({"saved": pack(saved), "active": pack(active), "err": err}))
}
fn home_title(lang: &str) -> &'static str { match lang { "fr" => "Page d'accueil", "en" => "Home", "zh" => "主页", "es" => "Inicio", "de" => "Startseite", "tr" => "Ana sayfa", _ => "الصفحة الرئيسية" } }
fn newtab_title(lang: &str) -> &'static str { match lang { "fr" => "Nouvel onglet", "en" => "New tab", "zh" => "新建标签页", "es" => "Nueva pestaña", "de" => "Neuer Tab", "tr" => "Yeni sekme", _ => "تبويب جديد" } }

const HOME: &str = r##"<!doctype html><meta charset=utf-8><title>الصفحة الرئيسية — SF Surf</title><style>
body{margin:0;font-family:"Segoe UI",Tahoma,sans-serif;direction:rtl;text-align:center;color:#10231a;background:linear-gradient(160deg,#fff 55%,#e4f5ec);min-height:100vh}
h1{font-size:64px;margin:10px 0 4px}h1 i{color:#d2203a;font-style:normal}
.tag{font-size:19px;color:#087a48;font-weight:600}.sub{color:#456}
form{margin:26px auto;max-width:560px;display:flex;gap:8px;padding:0 16px}
input{flex:1;font:inherit;padding:13px 18px;border-radius:999px;border:2px solid #cfe6d8}
button.go{background:#087a48;color:#fff;border:0;border-radius:999px;padding:13px 26px;font:inherit;font-weight:700;cursor:pointer}
.grid{display:flex;gap:14px;justify-content:center;flex-wrap:wrap;margin-top:34px;padding:0 16px}
.tile{width:128px;padding:20px 6px;background:#fff;border:1px solid #d8e5dd;border-radius:18px;cursor:pointer;font:inherit;box-shadow:0 4px 16px #087a4814}
.tile:hover{border-color:#087a48;transform:translateY(-3px)}.tile b{display:block;margin-bottom:8px;color:#087a48}.tile:nth-child(even) b{color:#d2203a}
.tile span{font-weight:600}html.dark body{background:linear-gradient(160deg,#0d1712 55%,#12291c)!important;color:#e8f2ec!important}html.dark .tile,html.dark input{background:#16241c!important;color:#e8f2ec!important;border-color:#2a4436!important}html.dark .sub,html.dark .foot{color:#9db8a9!important}.foot{margin-top:44px;color:#678;font-size:14px}.foot b{color:#d2203a}
</style><div style="margin-top:9vh"><svg width="230" height="115" viewBox="0 0 1000 500" aria-label="SF Surf"><path d="M380 20 C265 20 175 85 178 175 C180 255 260 305 345 335 C390 350 388 388 345 388 L165 388 L70 480 L415 480 C520 480 575 415 558 335 C543 262 462 218 398 190 C355 171 362 125 420 103 C465 86 515 80 560 84 C520 38 455 20 380 20 Z" fill="#00a667"/><path d="M775 20 L995 20 L905 150 L680 150 C638 150 632 200 678 200 L852 200 L788 322 L652 322 C660 395 618 462 528 480 C582 408 590 338 565 272 C540 205 478 160 505 95 C532 42 640 20 775 20 Z" fill="#da1946"/></svg></div><h1>SF <i>Surf</i></h1>
<div class="tag" id="tagline">متصفح خفيف آمن غير ربحي</div>
<p class="sub" id="sub">في خدمة الناس — لا إعلانات، لا تتبع، لا بيع بيانات.</p>
<form onsubmit="event.preventDefault();ipc.postMessage('search|'+q.value)"><input id=q placeholder="ابحث أو اكتب عنواناً…" autofocus><button class=go id="go">ابحث</button></form>
<div class="grid">
<button class=tile onclick="ipc.postMessage('open|https://www.google.com')"><b data-icon="search" data-size="34"></b><span>Google</span></button>
<button class=tile onclick="ipc.postMessage('open|https://www.youtube.com')"><b data-icon="play" data-size="34"></b><span>YouTube</span></button>
<button class=tile onclick="ipc.postMessage('open|https://www.bing.com')"><b data-icon="globe" data-size="34"></b><span>Bing</span></button>
<button class=tile onclick="ipc.postMessage('open|https://ar.wikipedia.org')"><b data-icon="book" data-size="34"></b><span>Wikipedia</span></button>
<button class=tile onclick="ipc.postMessage('open|https://ornbuzz.com')"><b data-icon="mega" data-size="34"></b><span>ORNBUZZ</span></button>
</div>
<p class="foot" id="foot">كل موقع يفتح داخل <b>SF Surf</b> نفسه، في تبويب حقيقي — بلا إطارات وبلا نوافذ خارجية.</p>
<script>/*__I18N__*/
function applyLang(){document.title=T.homeTitle+' — SF Surf';
document.getElementById('tagline').innerHTML=sfIcon('feather',19,'#087a48')+' '+sfIcon('shield',19,'#d2203a')+' '+sfIcon('heart',18,'#d2203a')+' '+T.tagline;sfHydrate();document.getElementById('sub').textContent=T.sub;
document.getElementById('q').placeholder=T.searchPh;document.getElementById('go').textContent=T.search;
document.getElementById('foot').textContent=T.foot}
function setLang(l){setLangBase(l);applyLang()}
if(window.__lang)setLangBase(window.__lang);applyLang();
</script>"##;

const I18N: &str = include_str!("i18n.js");
const SETTINGS: &str = include_str!("settings.html");
fn html(s: &str) -> String { s.replace("/*__I18N__*/", I18N) }
fn settings_html() -> &'static str { static H: std::sync::OnceLock<String> = std::sync::OnceLock::new(); H.get_or_init(|| html(SETTINGS)) }
// Window icon = Leonardo's chosen logo (green S + red F) drawn as polygons
// in a white rounded square; same paths as assets/icon.svg. No dependency.
fn window_icon() -> Option<tao::window::Icon> {
    const G: &[(f32, f32)] = &[(0.380,0.040),(0.315,0.055),(0.258,0.097),(0.215,0.163),(0.187,0.249),(0.178,0.350),(0.188,0.439),(0.213,0.514),(0.250,0.578),(0.295,0.629),(0.345,0.670),(0.366,0.693),(0.377,0.720),(0.377,0.747),(0.366,0.768),(0.345,0.776),(0.430,0.959),(0.484,0.937),(0.524,0.890),(0.550,0.823),(0.561,0.740),(0.555,0.649),(0.536,0.571),(0.505,0.506),(0.468,0.452),(0.428,0.407),(0.392,0.374),(0.375,0.343),(0.370,0.305),(0.378,0.265),(0.397,0.229),(0.427,0.201),(0.455,0.185),(0.483,0.173),(0.511,0.167),(0.539,0.166),(0.554,0.155),(0.526,0.109),(0.492,0.076),(0.454,0.054),(0.413,0.042),(0.380,0.040)];
    const R: &[(f32, f32)] = &[(0.775,0.040),(0.674,0.301),(0.655,0.316),(0.647,0.343),(0.648,0.372),(0.661,0.394),(0.852,0.400),(0.653,0.687),(0.646,0.770),(0.627,0.843),(0.596,0.903),(0.554,0.946),(0.543,0.917),(0.565,0.832),(0.576,0.748),(0.578,0.665),(0.571,0.584),(0.557,0.505),(0.536,0.433),(0.515,0.365),(0.501,0.298),(0.499,0.228),(0.515,0.160),(0.550,0.111),(0.600,0.075),(0.662,0.052),(0.735,0.041)];
    fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
        let mut c = false; let mut j = poly.len() - 1;
        for i in 0..poly.len() {
            let (xi, yi) = poly[i]; let (xj, yj) = poly[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi { c = !c; }
            j = i;
        } c
    }
    let n = 64usize; let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n { for x in 0..n {
        let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
        let corner = ((fx - 0.5).abs() - 0.28).max(0.0).hypot((fy - 0.5).abs() - 0.28);
        if corner > 0.22 { continue; }
        let mut c = [10, 46, 33, 255];
        // symbol box: x 0.04..0.96, y 0.27..0.73 (polished icon: dark bg, bolder symbol, clear at 16/32px)
        let (sx, sy) = ((fx - 0.04) / 0.92, (fy - 0.27) / 0.46);
        if (0.0..=1.0).contains(&sx) && (0.0..=1.0).contains(&sy) {
            if inside(G, sx, sy) { c = [18, 192, 127, 255]; }
            if inside(R, sx, sy) { c = [232, 38, 79, 255]; }
        }
        let i = (y * n + x) * 4; rgba[i..i + 4].copy_from_slice(&c);
    } }
    tao::window::Icon::from_rgba(rgba, n as u32, n as u32).ok()
}

// ---- إضافات مدمجة مراقبة (0.1.28): فؤاد سمح بالإضافات، بصح ماشي متجر
// كروم أعمى — WebView2 ما يدعمش إضافات كروم أصلاً، والإضافات الخارجية
// تقدر تجمع البيانات. الحل الصادق: وحدات مدمجة نتحكمو فيها، كل وحدة
// تعلن أذوناتها (وصول للصفحة/بلا شبكة/تخزين المفتاح محلياً برك)،
// مطفية افتراضياً، بلا جمع بيانات وبلا طلبات شبكة من عندها.
const EXT_IDS: &[&str] = &["cleanlinks", "autoplay", "noimages"];
const EXT_SCRIPT: &str = r#"
(()=>{if(window.__sfExt)return;window.__sfExt=1;const on=new Set(window.__ext||[]);
let interacted=false;addEventListener('pointerdown',()=>interacted=true,true);
addEventListener('keydown',()=>interacted=true,true);
function clean(){try{const u=new URL(location.href);let ch=false;
for(const k of[...u.searchParams.keys()])if(/^(utm_|fbclid|gclid|msclkid|mc_eid|igshid|yclid)/.test(k)){u.searchParams.delete(k);ch=true}
if(ch)history.replaceState(null,'',u)}catch(e){}}
function apply(){if(on.has('cleanlinks'))clean();
let st=document.getElementById('sf-noimg');
if(on.has('noimages')){if(!st){st=document.createElement('style');st.id='sf-noimg';
st.textContent='img,video{visibility:hidden!important}';(document.head||document.documentElement).append(st)}}
else if(st)st.remove()}
addEventListener('play',e=>{if(on.has('autoplay')&&!interacted&&e.target&&e.target.pause){try{e.target.pause()}catch(x){}}},true);
window.__extSet=(id,v)=>{v?on.add(id):on.delete(id);apply()};
if(document.readyState=='loading')addEventListener('DOMContentLoaded',apply);else apply();
})();
"#;
// 0.1.48: Ctrl+H يفتح السجل وCtrl+J يفتح التنزيلات (نفس لوحات الإعدادات
// الموجودة، بلا واجهة ولا نصوص جديدة)، من الصفحة ولا الشريط.
// 0.1.47: Alt+Left رجوع وAlt+Right تقدّم (نفس أزرار الشريط)، من الصفحة
// ولا الشريط. خفيف: بلا واجهة جديدة وبلا نصوص جديدة. (0.1.46 ما تنشرتش:
// كانت تجربة محلية مؤرشفة ما تنشرتش، تخطيناها باش ما يختلطش الأمر.)
// 0.1.45 أساسيات لوحة المفاتيح: Ctrl+R/F5 تحديث، Ctrl+Tab وCtrl+PageDown
// التبويب الجاي، Ctrl+Shift+Tab وCtrl+PageUp اللي قبلو، Ctrl+1..9 قفز
// مباشر (9 = آخر تبويب). خفيف: بلا واجهة جديدة وبلا نصوص جديدة.
const KEYS: &str = "addEventListener('keydown',e=>{if(!e.isTrusted)return;if(e.key=='F5'&&!e.altKey){e.preventDefault();window.ipc.postMessage('reload');return}if(e.altKey&&!e.ctrlKey&&(e.key=='ArrowLeft'||e.key=='ArrowRight')){e.preventDefault();window.ipc.postMessage(e.key=='ArrowLeft'?'back':'fwd');return}if(!e.ctrlKey)return;const k=e.key.toLowerCase(),c=k=='t'?(e.shiftKey?'reopen':'new'):k=='w'?'close':k=='n'&&e.shiftKey?'newpriv':k=='l'?'focus':k=='d'&&!e.shiftKey?'favtoggle':k=='f'?'findopen':k=='h'&&!e.shiftKey?'openhist':k=='j'&&!e.shiftKey?'opendl':k=='r'?'reload':k=='tab'?(e.shiftKey?'prevtab':'nexttab'):k=='pagedown'?'nexttab':k=='pageup'?'prevtab':(k>='1'&&k<='9')?'selnum|'+k:(k=='='||k=='+')?'zoomin':k=='-'?'zoomout':k=='0'?'zoomreset':null;if(c){e.preventDefault();window.ipc.postMessage(c)}},true)";

const PIP: &str = "(async()=>{try{if(document.pictureInPictureElement){await document.exitPictureInPicture();return}const vs=[...document.querySelectorAll('video')].filter(v=>v.readyState>0);vs.sort((a,b)=>((b.paused?0:1e12)+b.clientWidth*b.clientHeight)-((a.paused?0:1e12)+a.clientWidth*a.clientHeight));const v=vs[0];if(!v)return;v.removeAttribute('disablepictureinpicture');v.disablePictureInPicture=false;await v.requestPictureInPicture()}catch(e){}})()";
fn rect(w: &Window, x: f64, y: f64) -> Rect {
    let s: LogicalSize<f64> = w.inner_size().to_logical(w.scale_factor());
    Rect { position: LogicalPosition::new(x, y).into(), size: LogicalSize::new((s.width - x).max(1.0), (s.height - y).max(1.0)).into() }
}
fn address(s: &str) -> String {
    let s = s.trim();
    if s.starts_with("http://") || s.starts_with("https://") { return s.into(); }
    if !s.contains(' ') && s.contains('.') { return format!("https://{s}"); }
    let q: String = s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    format!("https://www.google.com/search?q={q}")
}
// ---- Ad/tracker blocking (light, built-in list) ----
const AD_HOSTS: &[&str] = &["doubleclick.net","googlesyndication.com","googleadservices.com","googletagmanager.com","google-analytics.com","adservice.google.","pagead2.googlesyndication.com","static.doubleclick.net","amazon-adsystem.com","ads.yahoo.com","advertising.com","adnxs.com","adsrvr.org","criteo.com","criteo.net","taboola.com","outbrain.com","pubmatic.com","rubiconproject.com","openx.net","smartadserver.com","adsafeprotected.com","moatads.com","scorecardresearch.com","quantserve.com","hotjar.com","mixpanel.com","segment.io","connect.facebook.net","ads.facebook.com","analytics.twitter.com","ads.linkedin.com","bat.bing.com","clarity.ms","mc.yandex.ru","ads.tiktok.com","analytics.tiktok.com","snap.licdn.com","fundingchoicesmessages.google.com","adtrafficquality.google","youtubei.googleapis.com/api/stats/ads","googleads.g.doubleclick.net","pubads.g.doubleclick.net","securepubads.g.doubleclick.net","tpc.googlesyndication.com","www.googleadservices.com","partner.googleadservices.com","imasdk.googleapis.com","s0.2mdn.net","video-ad-stats.googlesyndication.com"];
#[derive(Clone)]
struct Rule { score: f32, hits: u64, last: u64, reported: bool }
struct AdState { on: bool, white: std::collections::HashSet<String>, count: u64, page_host: String,
    learn: bool, rules: std::collections::HashMap<String, Rule>, learned_blocked: u64, pending_report: u64,
    ck_block: bool, ck_clear_close: bool, ck_white: std::collections::HashSet<String>, ck_stripped: u64, yt: bool, guard: bool, ext: Vec<String> }
type SharedAd = std::sync::Arc<std::sync::Mutex<AdState>>;
fn host_of(url: &str) -> String { url.split("://").nth(1).unwrap_or(url).split(['/', ':', '?', '#']).next().unwrap_or("").to_lowercase() }
fn is_ad(url: &str) -> bool { let h = host_of(url); AD_HOSTS.iter().any(|a| { let a = a.trim_end_matches('.'); h == a || (h.len() > a.len() && h.ends_with(a) && h.as_bytes()[h.len()-a.len()-1] == b'.') }) }
fn is_yt_host(h: &str) -> bool { h == "youtube.com" || h.ends_with(".youtube.com") || h == "youtube-nocookie.com" || h.ends_with(".youtube-nocookie.com") || h == "youtu.be" }
// طلبات إعلانات يوتيوب المعروفة — تُحجب قبل التحميل. لا نمسّ videoplayback
// العادي (الفيديو نفسه) ولا player API، غير مسارات الإعلان/التتبع الصريحة.
fn is_yt_ad(url: &str) -> bool {
    let h = host_of(url); let low = url;
    if is_yt_host(&h) || h == "youtubei.googleapis.com" || h == "s.youtube.com" {
        for k in ["/api/stats/ads","/pagead/","/ptracking","/get_midroll_","ad_break","/youtubei/v1/log_event","/api/stats/atr","/generate_204","/pcs/activeview","/adview","/log_interaction","/youtubei/v1/log_event"] {
            if low.contains(k) { return true; } }
    }
    // مقاطع إعلان من googlevideo تحمل علامات صريحة (oad/adformat)؛
    // الفيديو العادي بلا هذه العلامات يمرّ كما هو.
    if h.ends_with(".googlevideo.com") && low.contains("/initplayback") && low.contains("oad=") { return true; }
    if h.ends_with(".googlevideo.com") && low.contains("/videoplayback")
        && (low.contains("&oad=") || low.contains("?oad=") || low.contains("&adformat=") || low.contains("&ctier=sa")) {
        return true; }
    false
}

// ---- خوارزمية تعلّم محلية خفيفة (heuristic, بلا ML ثقيل وبلا سحابة) ----
// نقاط اشتباه لكل طلب: طرف ثالث، كلمات إعلانية في النطاق/المسار، نوع العنصر.
// عتبة محافظة للحجب الفوري، وما دونها يتعلّم: التكرار يرفع النقاط حتى يُحجب.
fn registrable(h: &str) -> String { let v: Vec<&str> = h.split('.').collect();
    if v.len() >= 2 { v[v.len()-2..].join(".") } else { h.into() } }
fn ad_score(uri: &str, page_host: &str, ctx: i32) -> f32 {
    // ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT (1=document,2=stylesheet,3=image,
    // 4=media,5=font,6=script,7=xmlhttprequest,8=fetch,9=texttrack,10=eventsource,
    // 11=websocket,12=manifest,13=signedexchange,14=ping,15=csp,16=other)
    let h = host_of(uri); if h.is_empty() || h == page_host { return 0.0; }
    let low = uri.to_lowercase();
    let mut sc = 0f32;
    if !page_host.is_empty() && registrable(&h) != registrable(page_host) { sc += 2.0; }
    // كلمات قوية في النطاق
    for k in ["doubleclick","adserver","adsystem","adservice","adnetwork","advertising","popunder","popads","propellerads","exoclick","juicyads","trafficjunky","hilltopads","clickadu","adsterra","monetag","onclickads"] {
        if h.contains(k) { sc += 4.0; } }
    // مقاطع نطاق إعلانية (بين نقاط/شرطات)
    for seg in h.split(['.','-','_']) {
        if ["ad","ads","adv","banner","sponsor","sponsored","promo","pop","click","cpm","tracking","tracker","analytics","pixel","beacon"].contains(&seg) { sc += 2.5; } }
    // أنماط مسار
    for k in ["/ads/","/ad/","/advert","/banner","/sponsor","/popunder","/popup","/promo/","/tracking/","/track/","/pixel","/beacon","/clicktrack","adserver","/pagead","/showad","/adclick","/affiliate"] {
        if low.contains(k) { sc += 3.0; } }
    for k in ["utm_","gclid=","fbclid=","msclkid="] { if low.contains(k) { sc += 0.5; } }
    match ctx { 6 => sc += 1.0,          // script طرف ثالث
                3 => sc += 0.5,          // image
                7|8 => sc += 0.5,        // xhr/fetch
                14 => sc += 2.0,         // ping (تتبع غالباً)
                _ => {} }
    sc
}
const LEARN_BLOCK: f32 = 6.0;   // نقاط قاعدة متعلّمة/مُبلَّغ عنها => حجب
const HEUR_BLOCK: f32 = 8.5;    // حجب فوري بالاشتباه وحده (محافظ)
const LEARN_MIN: f32 = 4.5;     // من هنا يبدأ التعلّم
fn learn_observe(st: &mut AdState, host: &str, score: f32) {
    if !st.learn || host.is_empty() || score < LEARN_MIN { return; }
    let now = now_secs();
    let r = st.rules.entry(host.to_string()).or_insert(Rule { score: 0.0, hits: 0, last: now, reported: false });
    // اضمحلال: النقاط القديمة تضعف مع الوقت (نصف عمر ~30 يوماً)
    let age_days = now.saturating_sub(r.last) as f32 / 86400.0;
    if age_days > 1.0 && !r.reported { r.score *= 0.5f32.powf(age_days / 30.0); }
    r.score = (r.score + (score - 3.0) * 0.6).min(20.0);
    r.hits += 1; r.last = now;
    if st.rules.len() > 2000 { // سقف خفيف: حذف الأضعف غير المُبلَّغ عنها
        let mut v: Vec<(String, f32)> = st.rules.iter().filter(|(_, r)| !r.reported).map(|(k, r)| (k.clone(), r.score)).collect();
        v.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        for (k, _) in v.into_iter().take(200) { st.rules.remove(&k); }
    }
}
fn save_learn(ad: &SharedAd, dir: &std::path::Path, file: &std::path::Path) {
    let body = { let st = ad.lock().unwrap();
        let mut out = if st.learn { "on".to_string() } else { "off".to_string() };
        for (h, r) in &st.rules { out += &format!("\n{}|{:.2}|{}|{}|{}", h, r.score, r.hits, r.last, if r.reported {1} else {0}); }
        out };
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file, body);
}
fn ad_stats_js(st: &AdState) -> String {
    format!("setAd({}, {}, {}, {}, {}, {}, {})", st.on, st.count, st.white.contains(&st.page_host),
        st.learn, st.rules.values().filter(|r| r.score >= LEARN_BLOCK).count(), st.learned_blocked, st.yt)
}
const REPORT_SCRIPT: &str = r#"
(function(){const hosts=new Set(),sizes=[[728,90],[300,250],[336,280],[160,600],[468,60],[320,50],[970,250],[300,600],[120,600],[234,60]];
const kw=/(^|[-_ ])(ad|ads|advert|advertisement|banner|sponsor|sponsored|promo|popunder)([-_ ]|$)/i;
document.querySelectorAll('iframe,ins,img,script,a,div,aside').forEach(el=>{try{
const r=el.getBoundingClientRect();if(r.width<40||r.height<20)return;
const src=el.src||el.href||'';let host='';try{host=new URL(src,location.href).hostname}catch(e){}
const cls=(el.className&&el.className.baseVal!==undefined?'':String(el.className||''))+' '+(el.id||'');
const std=sizes.some(s=>Math.abs(r.width-s[0])<8&&Math.abs(r.height-s[1])<8);
const third=host&&host!==location.hostname;
if((third&&(std||kw.test(cls)||kw.test(src)))||(kw.test(cls)&&std)){
if(host&&third)hosts.add(host);
el.style.setProperty('display','none','important');}}catch(e){}});
window.ipc.postMessage('adlearn|'+JSON.stringify([...hosts].slice(0,50)))})();
"#;
const AD_SCRIPT: &str = r#"
(function(){if(window.__sfAd)return;window.__sfAd=1;
const YT=/(^|\.)youtube(-nocookie)?\.com$/.test(location.hostname)||location.hostname=='youtu.be';
function ytOn(){return window.__ytOn!==false}
function active(){if(window.__adOn===false)return false;
if((window.__adWhite||[]).includes(location.hostname))return false;
if(YT&&!ytOn())return false;return true}
// يوتيوب: نحذف خانات الإعلان من ردّ المشغّل قبل ما يقراها (adPlacements/
// playerAds/adSlots) — خفيف، يوتيوب فقط، وكي يكون المفتاح مفعّل.
if(YT){
const ADKEYS=new Set(['adPlacements','playerAds','adSlots','adBreaks','adBreakHeartbeatParams','adSlotRenderer','inFeedAdLayoutRenderer','inStreamAdLayoutRenderer','linearAdLayoutRenderer','adLayoutRenderer','promotedSparklesWebRenderer','promotedVideoRenderer','compactPromotedVideoRenderer','displayAdRenderer','bannerPromoRenderer','searchPyvRenderer','mastheadAdV3Renderer','isAd']);
const hasAds=t=>typeof t==='string'&&(t.indexOf('adPlacements')>-1||t.indexOf('playerAds')>-1||t.indexOf('adSlots')>-1||t.indexOf('adSlotRenderer')>-1||t.indexOf('"isAd":true')>-1);
const SKIP=new Set(['streamingData','videoDetails','microformat','captions','storyboards','playbackTracking','attestation']);
const prune=function(root){try{const seen=new WeakSet(),stack=[[root,0]];let budget=30000;
while(stack.length&&budget-->0){const [o,d]=stack.pop();
if(!o||typeof o!=='object'||d>40||seen.has(o))continue;seen.add(o);
for(const k of Object.keys(o)){if(ADKEYS.has(k)){delete o[k];continue}if(SKIP.has(k))continue;
const v=o[k];
if(typeof v==='string'&&(k==='raw_player_response'||k==='player_response')&&hasAds(v)){o[k]=cleanText(v);continue}
if(v&&typeof v==='object')stack.push([v,d+1])}}}catch(e){}return root};
const cleanText=function(t){if(!hasAds(t))return t;
const tr=t.trimStart();
if(tr[0]==='{'||tr[0]==='['){try{return JSON.stringify(prune(JSON.parse(t)))}catch(e){}}
return t.replace(/"(adPlacements|playerAds|adSlots)"/g,'"no_ads"')};
const JP=JSON.parse;JSON.parse=function(t,r){const v=JP.call(this,t,r);
try{if(active()&&typeof t==='string'&&t.length>200&&hasAds(t))prune(v)}catch(e){}return v};
for(const name of['ytInitialPlayerResponse','ytInitialData','playerResponse']){try{let val;
Object.defineProperty(window,name,{configurable:true,get(){return val},
set(v){try{if(active())prune(v)}catch(e){}val=v}})}catch(e){}}
try{let yp;Object.defineProperty(window,'ytplayer',{configurable:true,get(){return yp},
set(v){try{if(active()&&v)prune(v)}catch(e){}yp=v}})}catch(e){}
// تنقّل يوتيوب الداخلي يجيب الرد عبر fetch/XHR إلى youtubei و/watch و/playlist
const YT_URL=/(\/youtubei\/v1\/|reel_watch_sequence|\/(watch|playlist|shorts|results|feed)(\?|$|\/))/;
// 0.1.41 خفة يوتيوب: بلا fetch clone().text() — كان يحبس كل رد youtubei
// حتى يتنزّل كامل ويتنسخ. التنقية تبقى في JSON.parse وResponse.json وXHR.
try{const RJ=Response.prototype.json;
Response.prototype.json=async function(){const v=await RJ.call(this);
try{if(active())prune(v)}catch(e){}return v}}catch(e){}
try{const XO=XMLHttpRequest.prototype.open,XS=XMLHttpRequest.prototype.send;
const dResp=Object.getOwnPropertyDescriptor(XMLHttpRequest.prototype,'response');
XMLHttpRequest.prototype.open=function(m,u){this.__sfUrl=String(u||'');return XO.apply(this,arguments)};
XMLHttpRequest.prototype.send=function(){const xhr=this;
try{if(YT_URL.test(String(xhr.__sfUrl||''))){
let cResp,rDone=false;
if(dResp&&dResp.get)Object.defineProperty(xhr,'response',{configurable:true,get(){
const raw=dResp.get.call(xhr);
if(!rDone&&xhr.readyState===4){rDone=true;
if(active()&&typeof raw==='string'&&hasAds(raw))cResp=cleanText(raw);
else if(active()&&raw&&typeof raw==='object')cResp=prune(raw);
else cResp=raw}
return rDone?cResp:raw}})}}catch(e){}
return XS.apply(this,arguments)}}catch(e){}
}
const css=(YT?'':'.ad-slot,.adsbygoogle,ins.adsbygoogle,[id^="google_ads"],[class*="ad-banner"],[class*="advertisement"]{display:none!important}')+'.ytp-ad-module,.ytp-ad-overlay-slot,.ytp-ad-image-overlay,.ytp-ad-player-overlay,.ytp-ad-text-overlay,.video-ads,#player-ads,#masthead-ad,ytd-ad-slot-renderer,ytd-banner-promo-renderer,ytd-statement-banner-renderer,ytd-in-feed-ad-layout-renderer,ytd-promoted-sparkles-web-renderer,ytd-promoted-video-renderer,ytd-compact-promoted-video-renderer,ytd-display-ad-renderer,ytd-search-pyv-renderer,ytd-masthead-ad-v3-renderer,ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"],.ytp-ad-player-overlay-layout,.ytp-ad-action-interstitial,.ytp-ad-survey,.ytp-ad-feedback-dialog-renderer{display:none!important}';
let saved=null;
function ytTick(){const player=document.querySelector('#movie_player,.html5-video-player');
const v=player?player.querySelector('video'):document.querySelector('video');
let adState0=false;try{adState0=!!player&&typeof player.getAdState==='function'&&player.getAdState()===1}catch(e){}
const adNow=player&&(adState0||player.classList.contains('ad-showing')||player.classList.contains('ad-interrupting'));
if(adNow)document.querySelectorAll('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-ad-skip-button-slot button,button[class*="ytp-ad-skip"],[id^="skip-button"],.ytp-ad-skip-button-container button').forEach(b=>{
try{if(!b.disabled)b.click()}catch(e){}});
if(adNow)document.querySelectorAll('.ytp-ad-overlay-close-button,.ytp-ad-overlay-close-container button').forEach(b=>{try{b.click()}catch(e){}});
// نافذة "مانع الإعلانات" تاع يوتيوب: نخفيها ونعاودو التشغيل
document.querySelectorAll('ytd-enforcement-message-view-model').forEach(el=>{
try{const d=el.closest('tp-yt-paper-dialog')||el;d.style.setProperty('display','none','important');
const bd=document.querySelector('tp-yt-iron-overlay-backdrop');if(bd)bd.style.setProperty('display','none','important');
if(v&&v.paused)v.play().catch(()=>{})}catch(e){}});
let adState=false;try{adState=!!player&&typeof player.getAdState==='function'&&player.getAdState()===1}catch(e){}
const adShowing=player&&(adState||player.classList.contains('ad-showing')||player.classList.contains('ad-interrupting'));window.__sfAdShowing=!!adShowing;
if(adShowing&&v){if(!saved)saved={muted:v.muted,rate:v.playbackRate,vol:v.volume};try{if(player.mute)player.mute();if(player.setVolume)player.setVolume(0)}catch(e){}
try{v.muted=true;if(v.playbackRate<16)v.playbackRate=16;
if(isFinite(v.duration)&&v.duration>0&&v.currentTime<v.duration-0.3)v.currentTime=v.duration-0.2}catch(e){}}
else if(saved&&v){try{v.muted=saved.muted;v.volume=saved.vol;v.playbackRate=saved.rate||1;if(player&&player.setVolume)player.setVolume(Math.round((saved.vol||1)*100));if(player&&!saved.muted&&player.unMute)player.unMute()}catch(e){}saved=null}}
function tick(){if(document.hidden||!active())return;
try{if(!document.getElementById('sf-ad-css')){const st=document.createElement('style');st.id='sf-ad-css';st.textContent=css;(document.head||document.documentElement).appendChild(st)}}catch(e){}
if(YT){try{ytTick()}catch(e){}return}
try{const kw=/(^|[-_ ])(ad|ads|advert|advertisement|sponsor|sponsored|popunder)([-_ ]|$)/i;
const sizes=[[728,90],[300,250],[336,280],[160,600],[468,60],[320,50],[970,250]];
let n=0;document.querySelectorAll('iframe,ins').forEach(el=>{if(n++>120)return;
if(el.dataset.sfAdDone)return;
const hint=String(el.className||'')+' '+(el.id||'')+' '+(el.src||'');
if(!kw.test(hint))return;
let host='';try{host=new URL(el.src||'',location.href).hostname}catch(e){}
if(!host||host===location.hostname)return;
const r=el.getBoundingClientRect();
const std=sizes.some(s=>Math.abs(r.width-s[0])<8&&Math.abs(r.height-s[1])<8);
if(std){el.dataset.sfAdDone='1';el.style.setProperty('display','none','important')}})}catch(e){}}
(function loop(){tick();setTimeout(loop,YT?(window.__sfAdShowing?250:1000):1500)})();document.addEventListener('DOMContentLoaded',tick)})();
"#;
fn attach_adblock(view: &WebView, proxy: &EventLoopProxy<Ev>, ad: SharedAd, private: bool) {
    use webview2_com::{Microsoft::Web::WebView2::Win32::*, WebResourceRequestedEventHandler, take_pwstr};
    use windows_core::PWSTR;
    use wry::WebViewExtWindows;
    let env = view.environment(); let wv = view.webview(); let p = proxy.clone();
    unsafe {
        let _ = wv.AddWebResourceRequestedFilter(&windows_core::HSTRING::from("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let mut token = Default::default();
        let _ = wv.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let uri = { let mut u = PWSTR::null(); args.Request()?.Uri(&mut u)?; take_pwstr(u) };
            let ctx = { let mut c = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
                let _ = args.ResourceContext(&mut c); c.0 };
            // قفل واحد وفحص مبكر (0.1.38 خفة): طلبات الصفحة نفسها تمر
            // بلا حسابات، والكوكي/الحجب في نفس القفل بلا host مكرر.
            let (strip, blocked) = match ad.try_lock() { Ok(mut st) => {
                if !st.on && !st.ck_block { (false, false) } else {
                let host = host_of(&uri);
                // مسار سريع لمقاطع الفيديو/الصور (0.1.41): بلا تسجيل/تعلم/كوكي،
                // غير علامات إعلان صريحة في googlevideo.
                if host.ends_with(".googlevideo.com") || host.ends_with(".ytimg.com") || host.ends_with(".ggpht.com") {
                    let blocked = st.on && st.yt && is_yt_host(&st.page_host)
                        && !st.white.contains(&st.page_host)
                        && (uri.contains("&oad=") || uri.contains("?oad=") || uri.contains("&adformat=") || uri.contains("&ctier=sa"));
                    if blocked { st.count += 1; }
                    (false, blocked)
                } else {
                let same = host.is_empty() || host == st.page_host;
                let strip = st.ck_block && ctx != 1 && !same && !st.page_host.is_empty()
                    && registrable(&host) != registrable(&st.page_host)
                    && !st.ck_white.contains(&st.page_host) && !st.ck_white.contains(&host);
                if strip { st.ck_stripped += 1; }
                let blocked = if !st.on || st.white.contains(&st.page_host) { false }
                else if is_yt_host(&st.page_host) && !st.yt { false }
                else if is_ad(&uri) || (st.yt && is_yt_ad(&uri)) { st.count += 1; true }
                else if ctx == 1 || ctx == 4 || same { false }
                else {
                    let learned = st.rules.get(&host).map(|r| r.score >= LEARN_BLOCK).unwrap_or(false);
                    if learned { st.count += 1; st.learned_blocked += 1; true }
                    else {
                        let sc = ad_score(&uri, &st.page_host.clone(), ctx);
                        if sc >= HEUR_BLOCK { st.count += 1; if !private { learn_observe(&mut st, &host, sc); } true }
                        else { if !private { learn_observe(&mut st, &host, sc); } false }
                    }
                };
                (strip, blocked) } }
            }, Err(_) => (false, false) };
            if strip {
                if let Ok(req) = args.Request() {
                    if let Ok(headers) = req.Headers() {
                        let _ = headers.RemoveHeader(&windows_core::HSTRING::from("Cookie"));
                    }
                }
            }
            if blocked {
                if let Ok(resp) = env.CreateWebResourceResponse(None, 403, &windows_core::HSTRING::from("Blocked"), &windows_core::HSTRING::from("")) {
                    let _ = args.SetResponse(&resp);
                }
                // Au plus un événement/seconde : éviter d'inonder la boucle UI.
                static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let now = now_secs();
                if LAST.swap(now, std::sync::atomic::Ordering::Relaxed) != now { let _ = p.send_event(Ev::Blocked); }
            }
            Ok(())
        })), &mut token);
    }
}


// ---- درع: تحذير كلمة السر/الدفع (0.1.21) «الضمير الرقمي» ----
// فحص محلي 100%، يخدم غير في لحظة التركيز على حقل كلمة سر/بطاقة،
// ما يقرا حتى قيمة، ما يبعث حتى معلومة، بلا مؤقّت ولا مراقب صفحة.
// النقاط: علامة قوية (http / تقليد علامة / punycode) = 2، علامة ضعيفة = 1،
// والتحذير يظهر غير عند >=2 (اتفاق الاجتماع: بلا إنذارات كاذبة).
// ما يحبسش المستخدم: يشرح الأسباب والمستخدم يقرر يكمل ولا يغادر.
const GUARD_SCRIPT: &str = r##"
(function(){if(window.__sfGuard)return;window.__sfGuard=1;
const L={ar:['انتبه قبل ما تكتب كلمة السر','انتبه قبل ما تدخل بيانات الدفع','الموقع هذا فيه علامات مشبوهة:','فهمت، نكمل','نغادر','الاتصال ماشي مشفّر (HTTP)','الدومين يقلّد علامة معروفة','الدومين فيه حروف مخفية (punycode)','الموقع عنوان IP ماشي اسم دومين','نهاية دومين مشبوهة','النموذج يبعث لجهة أخرى','الصفحة تستعجلك وتخوّفك','اسم الدومين غريب وطويل'],
fr:['Attention avant de saisir le mot de passe','Attention avant de payer','Ce site montre des signes suspects :','Compris, continuer','Quitter','Connexion non chiffrée (HTTP)','Le domaine imite une marque connue','Le domaine contient des caractères cachés (punycode)','Le site est une adresse IP, pas un domaine','Extension de domaine suspecte','Le formulaire envoie vers un autre site','La page vous presse et vous fait peur','Nom de domaine étrange et long'],
en:['Careful before typing your password','Careful before entering payment details','This site shows suspicious signs:','I understand, continue','Leave','Connection is not encrypted (HTTP)','Domain imitates a known brand','Domain hides characters (punycode)','Site is an IP address, not a domain name','Suspicious domain ending','Form sends to a different site','Page pressures and scares you','Strange, long domain name'],
zh:['输入密码前请注意','输入付款信息前请注意','此网站有可疑迹象：','我明白，继续','离开','连接未加密 (HTTP)','域名模仿知名品牌','域名隐藏字符 (punycode)','网站是 IP 地址，不是域名','可疑的域名后缀','表单发送到其他网站','页面催促并恐吓你','域名奇怪且很长'],
es:['Cuidado antes de escribir tu contraseña','Cuidado antes de pagar','Este sitio muestra señales sospechosas:','Entiendo, continuar','Salir','Conexión sin cifrar (HTTP)','El dominio imita una marca conocida','El dominio oculta caracteres (punycode)','El sitio es una IP, no un dominio','Terminación de dominio sospechosa','El formulario envía a otro sitio','La página te presiona y asusta','Dominio extraño y largo'],
de:['Vorsicht vor der Passworteingabe','Vorsicht vor der Zahlung','Diese Seite zeigt verdächtige Zeichen:','Verstanden, weiter','Verlassen','Verbindung nicht verschlüsselt (HTTP)','Domain imitiert eine bekannte Marke','Domain versteckt Zeichen (Punycode)','Seite ist eine IP-Adresse, kein Domainname','Verdächtige Domainendung','Formular sendet an eine andere Seite','Seite drängt und ängstigt dich','Seltsamer, langer Domainname'],
tr:['Şifreni yazmadan önce dikkat','Ödeme bilgisi girmeden önce dikkat','Bu site şüpheli işaretler gösteriyor:','Anladım, devam et','Ayrıl','Bağlantı şifreli değil (HTTP)','Alan adı bilinen bir markayı taklit ediyor','Alan adı karakter gizliyor (punycode)','Site bir alan adı değil, IP adresi','Şüpheli alan adı uzantısı','Form başka bir siteye gönderiyor','Sayfa seni acele ettirip korkutuyor','Garip, uzun alan adı']};
const T=L[window.__lang]||L.ar;
const BRANDS=[['paypal',['paypal.com']],['google',['google.com','google.fr','google.dz','google.co.uk','google.de','google.es','google.com.tr','gmail.com']],['youtube',['youtube.com','youtu.be']],['facebook',['facebook.com','fb.com']],['instagram',['instagram.com']],['microsoft',['microsoft.com','live.com','outlook.com','office.com']],['apple',['apple.com','icloud.com']],['amazon',['amazon.com','amazon.fr','amazon.de','amazon.co.uk','amazon.es','amazon.com.tr']],['netflix',['netflix.com']],['binance',['binance.com']],['github',['github.com']],['whatsapp',['whatsapp.com']],['telegram',['telegram.org','t.me']],['twitter',['twitter.com','x.com']],['linkedin',['linkedin.com']],['tiktok',['tiktok.com']],['snapchat',['snapchat.com']],['steampowered',['steampowered.com','steamcommunity.com']],['epicgames',['epicgames.com']],['paysera',['paysera.com']],['wise',['wise.com']],['revolut',['revolut.com']],['stripe',['stripe.com']],['shopify',['shopify.com']],['ebay',['ebay.com','ebay.fr','ebay.de','ebay.co.uk','ebay.es']],['aliexpress',['aliexpress.com']],['booking',['booking.com']],['airbnb',['airbnb.com','airbnb.fr']],['yahoo',['yahoo.com','yahoo.fr']],['proton',['proton.me','protonmail.com']],['discord',['discord.com','discord.gg']],['twitch',['twitch.tv']],['spotify',['spotify.com']],['adobe',['adobe.com']],['samsung',['samsung.com']],['djezzy',['djezzy.dz']],['mobilis',['mobilis.dz']],['ooredoo',['ooredoo.dz','ooredoo.com']],['baridimob',['baridimob.dz','poste.dz']]];
let dismissed=false,shown=false;
function localHost(h){return h=='localhost'||h.endsWith('.local')||/^127\./.test(h)||/^10\./.test(h)||/^192\.168\./.test(h)||/^172\.(1[6-9]|2\d|3[01])\./.test(h)||h=='::1'}
function assess(field){const h=(location.hostname||'').toLowerCase();if(!h||localHost(h))return null;
const reasons=[];let score=0;const add=(p,i)=>{score+=p;reasons.push(T[i])};
if(location.protocol=='http:')add(2,5);
if(h.indexOf('xn--')>-1)add(2,7);
const isIp=/^\d{1,3}(\.\d{1,3}){3}$/.test(h);if(isIp)add(1,8);
const norm=h.replace(/[-.]/g,'').replace(/0/g,'o').replace(/1/g,'l').replace(/3/g,'e').replace(/4/g,'a').replace(/5/g,'s').replace(/7/g,'t').replace(/rn/g,'m').replace(/vv/g,'w');
const title=(document.title||'').toLowerCase();
for(const [brand,official] of BRANDS){const ok=official.some(d=>h==d||h.endsWith('.'+d));
if(!ok&&(norm.indexOf(brand)>-1)) {add(2,6);break}
if(!ok&&title.indexOf(brand)>-1&&score<2){add(1,6);break}}
const tld=h.split('.').pop();
if(['zip','mov','top','xyz','click','loan','work','support','icu','buzz','quest','cfd','sbs','rest','fun'].indexOf(tld)>-1)add(1,9);
try{const a=field&&field.form&&field.form.action;if(a){const u=new URL(a,location.href);
if(u.hostname&&u.hostname!=h)add(1,10);else if(u.protocol=='http:'&&location.protocol=='https:')add(2,10)}}catch(e){}
try{const head=(document.title+' '+((document.querySelector('h1,h2')||{}).textContent||'')).slice(0,500);
if(/urgent|verify now|account (suspended|locked|closed)|immediately|expires? (today|soon)|تحقق الآن|عاجل|تم تعليق|سيتم إغلاق|vérifiez|urgent|suspendu|verifica ahora|suspendida|gesperrt|sofort|hemen doğrula|askıya/i.test(head))add(1,11)}catch(e){}
const labels=h.split('.');const main=labels.length>1?labels[labels.length-2]:h;
if(labels.length>=5||(h.match(/-/g)||[]).length>=3||(main.match(/\d/g)||[]).length>=4||main.length>=25)add(1,12);
return score>=2?reasons:null}
function sensitive(el){if(!el||el.tagName!='INPUT')return 0;
const type=(el.type||'').toLowerCase(),ac=(el.autocomplete||'').toLowerCase();
if(type=='password'||ac.indexOf('password')>-1)return 1;
if(ac.indexOf('cc-')==0)return 2;
const hint=((el.name||'')+' '+(el.id||'')+' '+(el.placeholder||'')).toLowerCase();
if(/card|ccnum|cvv|cvc|iban|carte|بطاقة|رقم البطاقة/.test(hint))return 2;return 0}
function show(kind,reasons){if(shown||dismissed)return;shown=true;
const dark=window.__dark;const d=document.createElement('div');d.id='sf-guard';d.setAttribute('role','alert');
d.dir=window.__lang=='ar'?'rtl':'ltr';
d.style.cssText='position:fixed;top:14px;left:50%;transform:translateX(-50%);z-index:2147483647;max-width:min(540px,92vw);background:'+(dark?'#17211b':'#ffffff')+';color:'+(dark?'#eef5f0':'#14201a')+';border:2px solid #d92323;border-radius:16px;padding:16px 18px;font:15px/1.6 system-ui,sans-serif;box-shadow:0 12px 40px rgba(0,0,0,.28)';
const title=document.createElement('div');title.style.cssText='font-weight:700;font-size:17px;display:flex;gap:9px;align-items:center';
title.innerHTML='<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#d92323" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l7 3v5c0 4.6-3 8.4-7 10-4-1.6-7-5.4-7-10V6z"/><path d="M12 8v5M12 16.5v.1"/></svg>';
const tt=document.createElement('span');tt.textContent=kind==2?T[1]:T[0];title.append(tt);
const host=document.createElement('div');host.dir='ltr';host.style.cssText='font-weight:700;color:#d92323;margin-top:4px;word-break:break-all';host.textContent=location.hostname;
const why=document.createElement('div');why.textContent=T[2];
const ul=document.createElement('ul');ul.style.cssText='margin:4px 0 10px;padding-inline-start:20px';
reasons.forEach(r=>{const li=document.createElement('li');li.textContent=r;ul.append(li)});
const row=document.createElement('div');row.style.cssText='display:flex;gap:8px;flex-wrap:wrap';
const cont=document.createElement('button');cont.type='button';cont.textContent=T[3];
cont.style.cssText='background:#087a48;color:#fff;border:0;border-radius:999px;padding:9px 18px;font:inherit;font-weight:700;cursor:pointer';
cont.onclick=()=>{dismissed=true;d.remove()};
const leave=document.createElement('button');leave.type='button';leave.textContent=T[4];
leave.style.cssText='background:transparent;color:inherit;border:1.5px solid #d92323;border-radius:999px;padding:9px 18px;font:inherit;font-weight:700;cursor:pointer';
leave.onclick=()=>{if(history.length>1)history.back();else location.href='about:blank'};
row.append(cont,leave);d.append(title,host,why,ul,row);
(document.body||document.documentElement).append(d)}
function check(e){if(window.__guardOn===false||dismissed||shown)return;
if(location.protocol!='http:'&&location.protocol!='https:')return;
const kind=sensitive(e.target);if(!kind)return;
try{const r=assess(e.target);if(r)show(kind,r)}catch(err){}}
addEventListener('focusin',check,true);addEventListener('input',check,true);
})();
"##;

// ---- درع: الأذونات (0.1.20) ----
// الرفض افتراضياً. كاميرا/ميكروفون/موقع/حافظة/ملفات...: نسقسيو المستخدم
// (مرة وحدة برك / دايماً / رفض) عبر Deferral تاع WebView2، والطلب يبقى
// معلّق حتى يجاوب. الإشعارات مطفية افتراضياً بلا سؤال (إساءة معروفة)،
// والمستخدم يقدر يسمح لموقع من صفحة الأذونات. القرارات المحفوظة عندنا
// في permissions.txt على الجهاز فقط؛ SavesInProfile=false دايماً باش
// تبقى قائمتنا هي المرجع الوحيد وتقدر تلغي في أي وقت.
const PERM_KINDS: &[&str] = &["camera","microphone","geolocation","notifications","clipboard","file","sensors","midi","fonts","window","downloads"];
struct PendingPerm { host: String, kind: String, private: bool,
    args: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2PermissionRequestedEventArgs,
    deferral: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral }
struct PermState { rules: std::collections::HashMap<(String, String), bool>,
    pending: std::collections::HashMap<u64, PendingPerm>,
    queue: std::collections::VecDeque<u64>, showing: Option<u64>, next: u64 }
type SharedPerm = std::sync::Arc<std::sync::Mutex<PermState>>;
fn perm_kind_name(k: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PERMISSION_KIND) -> Option<&'static str> {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    match k {
        COREWEBVIEW2_PERMISSION_KIND_CAMERA => Some("camera"),
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => Some("microphone"),
        COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => Some("geolocation"),
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => Some("notifications"),
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ => Some("clipboard"),
        COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE => Some("file"),
        COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS => Some("sensors"),
        COREWEBVIEW2_PERMISSION_KIND_MIDI_SYSTEM_EXCLUSIVE_MESSAGES => Some("midi"),
        COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS => Some("fonts"),
        COREWEBVIEW2_PERMISSION_KIND_WINDOW_MANAGEMENT => Some("window"),
        COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS => Some("downloads"),
        _ => None, // autoplay/unknown: سلوك WebView2 الافتراضي، بلا إزعاج
    }
}
fn perm_apply(args: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2PermissionRequestedEventArgs, allow: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    unsafe {
        if let Ok(a3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
            let _ = a3.SetSavesInProfile(false);
        }
        let _ = args.SetState(if allow { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY });
    }
}
fn attach_permissions(view: &WebView, proxy: &EventLoopProxy<Ev>, perm: SharedPerm, private: bool) {
    use webview2_com::{Microsoft::Web::WebView2::Win32::*, PermissionRequestedEventHandler, take_pwstr};
    use windows_core::PWSTR;
    use wry::WebViewExtWindows;
    let wv = view.webview(); let p = proxy.clone();
    unsafe {
        let mut token = Default::default();
        let _ = wv.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
            if args.PermissionKind(&mut kind).is_err() { return Ok(()); }
            let Some(kind) = perm_kind_name(kind) else { return Ok(()) };
            let uri = { let mut u = PWSTR::null();
                if args.Uri(&mut u).is_err() { String::new() } else { take_pwstr(u) } };
            let host = host_of(&uri);
            if host.is_empty() || !(uri.starts_with("https://") || uri.starts_with("http://")) {
                perm_apply(&args, false); return Ok(());
            }
            // قرار فوري: قاعدة محفوظة، ولا إشعارات (مطفية افتراضياً).
            let mut ask: Option<u64> = None;
            let decision: Option<bool> = {
                let mut st = perm.lock().unwrap();
                // خاص: القواعد المحفوظة ما تتطبقش وما تتكتبش (قرار مرة وحدة برك).
                if !private {
                    if let Some(&allow) = st.rules.get(&(host.clone(), kind.to_string())) { Some(allow) }
                    else if kind == "notifications" {
                        st.rules.insert((host.clone(), kind.to_string()), false);
                        let _ = p.send_event(Ev::PermSaved);
                        Some(false)
                    } else { None }
                } else if kind == "notifications" { Some(false)
                } else { None }
            };
            if let Some(allow) = decision { perm_apply(&args, allow); return Ok(()); }
            // نسقسيو المستخدم: الطلب يبقى معلّق بالـ Deferral حتى يجاوب.
            match args.GetDeferral() {
                Ok(deferral) => {
                    let mut st = perm.lock().unwrap();
                    let id = st.next; st.next += 1;
                    st.pending.insert(id, PendingPerm { host: host.clone(), kind: kind.to_string(), private, args: args.clone(), deferral });
                    st.queue.push_back(id);
                    if st.showing.is_none() { st.showing = Some(id); ask = Some(id); }
                }
                Err(_) => { perm_apply(&args, false); return Ok(()); }
            }
            if let Some(id) = ask { let _ = p.send_event(Ev::Perm(id, host, kind.to_string())); }
            Ok(())
        })), &mut token);
    }
}
fn save_perm(perm: &SharedPerm, dir: &std::path::Path, file: &std::path::Path) {
    let body = { let st = perm.lock().unwrap();
        let mut v: Vec<String> = st.rules.iter()
            .map(|((h, k), a)| format!("{h}|{k}|{}", if *a { "allow" } else { "deny" })).collect();
        v.sort(); v.join("\n") };
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file, body);
}
fn perm_list_js(perm: &SharedPerm) -> String {
    let list: Vec<serde_json::Value> = { let st = perm.lock().unwrap();
        let mut v: Vec<((String, String), bool)> = st.rules.iter().map(|(k, a)| (k.clone(), *a)).collect();
        v.sort();
        v.into_iter().map(|((h, k), a)| json!({"host": h, "kind": k, "allow": a})).collect() };
    format!("setPerms({})", json!(list))
}
// بعد جواب المستخدم: نكملو الطلب المعلّق ونعرضو اللي بعده في الصف.
fn perm_finish(perm: &SharedPerm, ui: &WebView) {
    let next = { let mut st = perm.lock().unwrap();
        st.showing = None;
        loop {
            match st.queue.pop_front() {
                Some(id) if st.pending.contains_key(&id) => {
                    st.showing = Some(id);
                    let pp = &st.pending[&id];
                    break Some((id, pp.host.clone(), pp.kind.clone()));
                }
                Some(_) => continue,
                None => break None,
            }
        } };
    match next {
        Some((id, host, kind)) => { let _ = ui.evaluate_script(&format!("permShow({id},{},{})", json!(host), json!(kind))); }
        None => { let _ = ui.evaluate_script("permHide()"); }
    }
}
fn save_ad(ad: &SharedAd, dir: &std::path::Path, file: &std::path::Path) {
    let body = { let st = ad.lock().unwrap();
        format!("{}\n{}", if st.on { "on" } else { "off" }, st.white.iter().cloned().collect::<Vec<_>>().join("\n")) };
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file, body); }
fn save_ck(ad: &SharedAd, dir: &std::path::Path, file: &std::path::Path) {
    let body = { let st = ad.lock().unwrap();
        format!("{}\n{}\n{}", if st.ck_block {"on"} else {"off"}, if st.ck_clear_close {"on"} else {"off"},
            st.ck_white.iter().cloned().collect::<Vec<_>>().join("\n")) };
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file, body); }
fn ck_state_js(st: &AdState) -> String {
    format!("setCookies({}, {}, {}, {}, {})", st.ck_block, st.ck_clear_close,
        st.ck_white.contains(&st.page_host), st.ck_stripped,
        json!(st.ck_white.iter().cloned().collect::<Vec<_>>())) }
// مسح حقيقي عبر WebView2 CookieManager (DeleteAllCookies).
fn clear_cookies(view: &WebView) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_2;
    use windows_core::Interface;
    use wry::WebViewExtWindows;
    unsafe {
        match view.webview().cast::<ICoreWebView2_2>() {
            Ok(wv2) => wv2.CookieManager().map(|m| m.DeleteAllCookies().is_ok()).unwrap_or(false),
            Err(_) => false,
        }
    }
}
// الوضع الليلي للمواقع: نخبر WebView2 بتفضيل اللون، والمواقع اللي
// تدعم prefers-color-scheme تتبدّل وحدها. بلا فلتر قسري ثقيل.
fn apply_color_scheme(view: &WebView, dark: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    use wry::WebViewExtWindows;
    unsafe {
        if let Ok(wv) = view.webview().cast::<ICoreWebView2_13>() {
            if let Ok(profile) = wv.Profile() {
                let _ = profile.SetPreferredColorScheme(if dark {
                    COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
                } else { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT });
            }
        }
    }
}
fn bg(dark: bool) -> (u8, u8, u8, u8) { if dark { (13, 23, 18, 255) } else { (255, 255, 255, 255) } }
fn save_session(tabs: &[Tab], active: u32, dir: &std::path::Path, file: &std::path::Path, on: bool, cache: &mut String) {
    if !on { return; }
    let mut urls: Vec<String> = vec![]; let mut act = 0usize;
    for t in tabs { if t.private || !t.profile.is_empty() { continue; } if let Ok(u) = t.view.url() { if u.starts_with("http") {
        if t.id == active { act = urls.len(); } urls.push(u); } } }
    urls.truncate(30);
    let body = json!({"urls": urls, "active": act}).to_string();
    if body == *cache { return; }
    *cache = body.clone();
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file, body);
}

// ---- سكرين شوت (0.1.29): CapturePreview الأصلي تاع WebView2 ----
// يلتقط الجزء المرئي من الصفحة برك (ماشي الصفحة كاملة — بصدق، CapturePreview
// ما يعطيش full-page). الحفظ PNG في Pictures (ولا Downloads إذا ما كانش)
// باسم فيه التاريخ والوقت، ولا النسخ للحافظة بصيغة PNG. الاختصار
// Ctrl+Shift+S أصلي عبر AcceleratorKeyPressed: المواقع ما تقدرش تطلقو
// وحدها عبر ipc، غير ضغطة حقيقية من المستخدم ولا قائمة ⋮.
fn known_dir(pictures: bool) -> Option<std::path::PathBuf> {
    // المجلد الحقيقي المعروف (OneDrive يقدر يبدل بلاصة Pictures/Downloads):
    // قبل كنا نحفظو في USERPROFILE\\Pictures والمستخدم ما يلقاش الملف.
    use windows::Win32::UI::Shell::{FOLDERID_Downloads, FOLDERID_Pictures, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath};
    unsafe {
        let id = if pictures { &FOLDERID_Pictures } else { &FOLDERID_Downloads };
        let p = SHGetKnownFolderPath(id, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
        let s = s?;
        let d = std::path::PathBuf::from(s);
        if std::fs::create_dir_all(&d).is_ok() { Some(d) } else { None }
    }
}
fn pictures_dir() -> std::path::PathBuf {
    if let Some(d) = known_dir(true) { return d; }
    if let Some(h) = std::env::var_os("USERPROFILE") {
        let d = std::path::PathBuf::from(h).join("Pictures");
        if std::fs::create_dir_all(&d).is_ok() { return d; }
    }
    downloads_dir()
}
fn shot_name() -> String {
    #[repr(C)] struct SysTime { y: u16, mo: u16, dow: u16, d: u16, h: u16, mi: u16, sec: u16, ms: u16 }
    unsafe extern "system" { fn GetLocalTime(t: *mut SysTime); }
    let mut t = SysTime { y: 0, mo: 0, dow: 0, d: 0, h: 0, mi: 0, sec: 0, ms: 0 };
    unsafe { GetLocalTime(&mut t); }
    format!("SF-Surf-{:04}{:02}{:02}-{:02}{:02}{:02}.png", t.y, t.mo, t.d, t.h, t.mi, t.sec)
}
fn clipboard_png(bytes: &[u8]) -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    unsafe {
        let fmt = RegisterClipboardFormatW(windows_core::w!("PNG"));
        if fmt == 0 || OpenClipboard(None).is_err() { return false; }
        let mut ok = false;
        if EmptyClipboard().is_ok() {
            if let Ok(mem) = GlobalAlloc(GMEM_MOVEABLE, bytes.len()) {
                let ptr = GlobalLock(mem) as *mut u8;
                if !ptr.is_null() {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
                    let _ = GlobalUnlock(mem);
                    // الحافظة تولي مالكة الذاكرة كي تنجح.
                    ok = SetClipboardData(fmt, Some(HANDLE(mem.0))).is_ok();
                }
            }
        }
        let _ = CloseClipboard();
        ok
    }
}
fn capture_shot(view: &WebView, proxy: &EventLoopProxy<Ev>, copy: bool) { capture_shot_try(view, proxy, copy, 0) }
fn capture_shot_try(view: &WebView, proxy: &EventLoopProxy<Ev>, copy: bool, attempt: u32) {
    use webview2_com::{CapturePreviewCompletedHandler, Microsoft::Web::WebView2::Win32::*};
    use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
    use wry::WebViewExtWindows;
    let fail = |p: &EventLoopProxy<Ev>| { let _ = p.send_event(Ev::Shot(String::new(), false, copy)); };
    let Some(stream) = (unsafe { windows::Win32::UI::Shell::SHCreateMemStream(None) }) else { fail(proxy); return; };
    let p = proxy.clone();
    let wv_retry = view.webview().clone();
    let stream2: IStream = stream.clone();
    let handler = CapturePreviewCompletedHandler::create(Box::new(move |hr| {
        let mut result: Option<String> = None;
        if hr.is_ok() {
            unsafe {
                let _ = stream2.Seek(0, STREAM_SEEK_SET, None);
                let mut bytes: Vec<u8> = Vec::new();
                let mut buf = [0u8; 65536];
                loop {
                    let mut read = 0u32;
                    let r = stream2.Read(buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32, Some(&mut read));
                    if r.is_err() || read == 0 { break; }
                    bytes.extend_from_slice(&buf[..read as usize]);
                    if bytes.len() > 64 * 1024 * 1024 { break; }
                }
                // PNG صحيح يبدا بتوقيع معروف؛ غير هكا ما نحفظوش ملف فارغ/خاسر.
                if bytes.len() > 8 && bytes[..8] == [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a] {
                    if copy {
                        if clipboard_png(&bytes) { result = Some(String::new()); }
                    } else {
                        let path = unique_path(pictures_dir().join(shot_name()));
                        if std::fs::write(&path, &bytes).is_ok() {
                            result = Some(path.to_string_lossy().into_owned());
                        }
                    }
                }
            }
        }
        let ok = result.is_some();
        if !ok && attempt == 0 {
            // محاولة ثانية: CapturePreview يقدر يفشل كي التبويب يفيق من النوم
            // ولا القائمة تسكرت في نفس اللحظة.
            if let Some(s2) = unsafe { windows::Win32::UI::Shell::SHCreateMemStream(None) } {
                let p2 = p.clone(); let st: IStream = s2.clone();
                let h2 = CapturePreviewCompletedHandler::create(Box::new(move |hr2| {
                    let mut res: Option<String> = None;
                    if hr2.is_ok() { unsafe {
                        let _ = st.Seek(0, STREAM_SEEK_SET, None);
                        let mut bytes: Vec<u8> = Vec::new(); let mut buf = [0u8; 65536];
                        loop { let mut read = 0u32;
                            let r = st.Read(buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32, Some(&mut read));
                            if r.is_err() || read == 0 { break; }
                            bytes.extend_from_slice(&buf[..read as usize]);
                            if bytes.len() > 64 * 1024 * 1024 { break; } }
                        if bytes.len() > 8 && bytes[..8] == [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a] {
                            if copy { if clipboard_png(&bytes) { res = Some(String::new()); } }
                            else { let path = unique_path(pictures_dir().join(shot_name()));
                                if std::fs::write(&path, &bytes).is_ok() { res = Some(path.to_string_lossy().into_owned()); } }
                        } } }
                    let ok2 = res.is_some();
                    let _ = p2.send_event(Ev::Shot(res.unwrap_or_default(), ok2, copy));
                    Ok(())
                }));
                if unsafe { wv_retry.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &s2, &h2) }.is_ok() { return Ok(()); }
            }
        }
        let _ = p.send_event(Ev::Shot(result.unwrap_or_default(), ok, copy));
        Ok(())
    }));
    let r = unsafe { view.webview().CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream, &handler) };
    if r.is_err() { fail(proxy); }
}
fn attach_shot_key(view: &WebView, proxy: &EventLoopProxy<Ev>) {
    use webview2_com::{AcceleratorKeyPressedEventHandler, Microsoft::Web::WebView2::Win32::*};
    use wry::WebViewExtWindows;
    unsafe extern "system" { fn GetAsyncKeyState(vk: i32) -> i16; }
    let p = proxy.clone();
    unsafe {
        let mut token = Default::default();
        let _ = view.controller().add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                let mut vk = 0u32;
                if args.KeyEventKind(&mut kind).is_ok() && args.VirtualKey(&mut vk).is_ok()
                    && kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && vk == 0x53 // S
                    && GetAsyncKeyState(0x11) < 0 && GetAsyncKeyState(0x10) < 0 { // Ctrl+Shift
                    let _ = args.SetHandled(true);
                    let _ = p.send_event(Ev::Cmd("shot".into()));
                }
                Ok(())
            })), &mut token);
    }
}
fn downloads_dir() -> std::path::PathBuf {
    if let Some(d) = known_dir(false) { return d; }
    let d = std::env::var_os("USERPROFILE").map(|h| std::path::PathBuf::from(h).join("Downloads"))
        .unwrap_or_else(std::env::temp_dir);
    let _ = std::fs::create_dir_all(&d); d
}
fn unique_path(mut path: std::path::PathBuf) -> std::path::PathBuf {
    if !path.exists() { return path; }
    let stem = path.file_stem().and_then(|v| v.to_str()).unwrap_or("file").to_string();
    let ext = path.extension().and_then(|v| v.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    for i in 1..1000 { path.set_file_name(format!("{stem} ({i}){ext}")); if !path.exists() { break; } }
    path
}
fn now_secs() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
// ---- الأساسيات المنسية (0.1.24): بحث في الصفحة، تكبير، صفحة خطأ ----
// بحث خفيف: window.find الأصلي + عدّ محلي محدود، بلا مكتبة وبلا مؤقّت.
fn find_js(q: &str, dir: i32) -> String {
    format!("(()=>{{const q={};if(!q)return 0;const t=(document.body?document.body.innerText:'').toLowerCase(),s=q.toLowerCase();let n=0,i=0;while(n<999&&(i=t.indexOf(s,i))>=0){{n++;i+=s.length}}if({}==0){{try{{getSelection().collapse(document.body,0)}}catch(e){{}}}}window.find(q,false,{}<0,true);return n}})()",
        json!(q), dir, dir)
}
// صفحة خطأ كاملة بهوية SF Surf و7 لغات: سبب مفهوم + إعادة محاولة/رئيسية.
// تظهر غير كي التنقل يفشل فعلاً (NavigationCompleted)، ماشي على HTTP 404
// (هذاك جواب من السيرفر ويبقى كما هو).

fn priv_title(lang: &str) -> &'static str { match lang { "fr" => "Navigation privée", "en" => "Private browsing", "zh" => "无痕浏览", "es" => "Navegación privada", "de" => "Privates Surfen", "tr" => "Gizli gezinme", _ => "تصفح خاص" } }
// ---- الوضع الخاص (0.1.25): InPrivate حقيقي تاع WebView2 ----
// بروفايل معزول (كوكيز/تخزين/كاش وحدو) يتمسح كي يتسكر آخر تبويب خاص.
// ما يدخلش في السجل ولا الجلسة ولا المفضلة ولا إعادة فتح المغلق،
// والأذونات/تعلم الإعلانات ما يتحفظوش منو. بصدق: ماشي إخفاء هوية —
// الموقع ومزود الإنترنت يشوفوك عادي، والملفات المنزلة تبقى في Downloads.
const PRIV: &str = r##"<!doctype html><meta charset=utf-8><title>SF Surf</title><style>
body{margin:0;font-family:"Segoe UI",Tahoma,sans-serif;text-align:center;color:#e8f2ec;background:linear-gradient(160deg,#101c15 55%,#24121a);min-height:100vh}
h1{font-size:44px;margin:34px 0 4px}h1 i{color:#ff5c74;font-style:normal}.ic{color:#4ade9e;margin-top:44px}
.sub{color:#b9cec1;max-width:620px;margin:10px auto;line-height:1.8;padding:0 18px}
form{margin:24px auto;max-width:560px;display:flex;gap:8px;padding:0 16px}
input{flex:1;font:inherit;padding:13px 18px;border-radius:999px;border:2px solid #2a4436;background:#16241c;color:#e8f2ec}
button.go{background:#087a48;color:#fff;border:0;border-radius:999px;padding:13px 26px;font:inherit;font-weight:700;cursor:pointer}
.note{max-width:620px;margin:14px auto;color:#8fae9c;font-size:14px;line-height:1.8;padding:0 18px}
</style><div class="ic" data-icon="mask" data-size="64"></div>
<h1 id="t"></h1><p class="sub" id="b"></p>
<form id="f"><input id="q" autocomplete="off"><button class="go" id="go"></button></form>
<p class="note" id="n"></p>
<script>/*__I18N__*/
function applyLang(){document.getElementById('t').textContent=T.privTitle;document.title=T.privTitle+' — SF Surf';
document.getElementById('b').textContent=T.privBody;document.getElementById('n').textContent=T.privNote;
document.getElementById('q').placeholder=T.searchPh;document.getElementById('go').textContent=T.search;sfHydrate()}
function setLang(l){setLangBase(l);applyLang()}
document.getElementById('f').onsubmit=e=>{e.preventDefault();const q=document.getElementById('q').value.trim();if(q)ipc.postMessage('search|'+q)};
if(window.__lang)setLangBase(window.__lang);applyLang();
</script>"##;
const ERRPAGE: &str = r##"<!doctype html><meta charset=utf-8><title>SF Surf</title><style>
body{margin:0;font-family:"Segoe UI",Tahoma,sans-serif;direction:rtl;color:#10231a;background:linear-gradient(160deg,#fff 55%,#fdeef1);min-height:100vh;display:flex;align-items:center;justify-content:center}
.card{max-width:520px;padding:36px 30px;text-align:center}
.ic{color:#d2203a}h1{font-size:27px;margin:14px 0 8px}p{color:#456;line-height:1.7}
.url{direction:ltr;word-break:break-all;background:#fff;border:1px solid #e5d8dc;border-radius:12px;padding:10px 14px;font-size:13px;color:#678}
.row{display:flex;gap:10px;justify-content:center;margin-top:22px;flex-wrap:wrap}
button{font:inherit;font-weight:700;border-radius:999px;padding:11px 24px;cursor:pointer}
.go{background:#087a48;color:#fff;border:0}.ghost{background:#fff;color:#087a48;border:1.5px solid #087a48}
html.dark body{background:linear-gradient(160deg,#0d1712 55%,#29121a)!important;color:#e8f2ec!important}
html.dark p{color:#9db8a9}html.dark .url,html.dark .ghost{background:#16241c!important;border-color:#2a4436!important;color:#cfe3d8}
</style><div class="card"><div class="ic" data-icon="alert" data-size="54"></div>
<h1 id="t"></h1><p id="m"></p><div class="url" id="u"></div>
<div class="row"><button class="go" id="retry"></button><button class="ghost" id="home"></button></div></div>
<script>/*__I18N__*/
function applyLang(){const e=window.__err||{url:'',code:0};
document.getElementById('t').textContent=T.errTitle;
document.getElementById('m').textContent=e.code==13?T.errDns:[1,2,3,4,5].includes(e.code)?T.errCert:e.code==7?T.errTimeout:[6,9,10,11,12].includes(e.code)?T.errNet:T.errGeneric;
document.getElementById('u').textContent=e.url;
document.getElementById('retry').textContent=T.errRetry;
document.getElementById('home').textContent=T.errHome;sfHydrate()}
function setLang(l){setLangBase(l);applyLang()}
document.getElementById('retry').onclick=()=>ipc.postMessage('errretry');
document.getElementById('home').onclick=()=>ipc.postMessage('errhome');
if(window.__lang)setLangBase(window.__lang);applyLang();
</script>"##;

// ---- Safe Shield (0.1.42) حماية الأطفال: شريحة أولى صادقة ----
// PIN محلي (رادع، ماشي تشفير)، قائمة سماح صارمة اختيارية، حجب فئات
// بقائمة محلية صغيرة + كلمات في النطاق، بحث آمن، حد زمني محفوظ.
// ماشي 100%: القوائم المحلية ما تعرفش كل موقع، والطفل يقدر يستعمل
// متصفح آخر — الحماية الكاملة تحتاج DNS عائلي/رقابة نظام أيضاً.
#[derive(Clone, Default)]
struct SafeState { on: bool, pin_hash: String, salt: String, mins: u64, deadline: u64, allow: Vec<String> }
type SharedSafe = std::sync::Arc<std::sync::Mutex<SafeState>>;
fn pin_hash(salt: &str, pin: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for _ in 0..100_000 { for b in salt.bytes().chain(pin.bytes()) { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); } }
    format!("{h:016x}")
}
const SAFE_BLOCK_HOSTS: &[&str] = &["pornhub.com","xvideos.com","xnxx.com","xhamster.com","redtube.com","youporn.com","onlyfans.com","chaturbate.com","livejasmin.com","brazzers.com","bet365.com","pokerstars.com","888casino.com","stake.com","1xbet.com"];
fn safe_blocked(st: &SafeState, url: &str) -> Option<bool> {
    if !st.on || !url.starts_with("http") { return None; }
    if st.deadline > 0 && now_secs() >= st.deadline { return Some(true); }
    let h = host_of(url);
    let search = h.starts_with("www.google.") || h == "www.bing.com" || h == "duckduckgo.com" || h.ends_with(".duckduckgo.com");
    if !st.allow.is_empty() {
        let ok = search || st.allow.iter().any(|a| h == *a || h.ends_with(&format!(".{a}")));
        return if ok { None } else { Some(false) };
    }
    if SAFE_BLOCK_HOSTS.iter().any(|a| h == *a || h.ends_with(&format!(".{a}"))) { return Some(false); }
    let seg = h.split(['.','-','_']).any(|s| ["porn","xxx","sex","adult","casino","betting","poker","escort","hentai"].contains(&s));
    if seg { return Some(false); }
    None
}
fn safe_search_url(url: &str) -> Option<String> {
    let h = host_of(url);
    if h.starts_with("www.google.") && url.contains("/search") && !url.contains("safe=active") {
        return Some(format!("{url}{}safe=active", if url.contains('?') { "&" } else { "?" }));
    }
    if h == "www.bing.com" && url.contains("/search") && !url.contains("adlt=strict") {
        return Some(format!("{url}{}adlt=strict", if url.contains('?') { "&" } else { "?" }));
    }
    if (h == "duckduckgo.com" || h.ends_with(".duckduckgo.com")) && url.contains("q=") && !url.contains("kp=1") {
        return Some(format!("{url}{}kp=1", if url.contains('?') { "&" } else { "?" }));
    }
    None
}
fn safe_save(st: &SafeState, file: &std::path::Path) {
    let _ = std::fs::write(file, format!("{}|{}|{}|{}|{}|{}", st.on as u8, st.salt, st.pin_hash, st.mins, st.deadline, st.allow.join(",")));
}
fn safe_js(st: &SafeState) -> String {
    let rem = if st.on && st.deadline > 0 { st.deadline.saturating_sub(now_secs()) / 60 } else { 0 };
    format!("setSafe({},{},{},{})", st.on, st.mins, json!(st.allow.join(", ")), rem)
}

fn attach_nav(view: &WebView, proxy: &EventLoopProxy<Ev>, id: u32, safe: SharedSafe) {
    use webview2_com::{NavigationCompletedEventHandler, NavigationStartingEventHandler};
    use wry::WebViewExtWindows;
    let wv = view.webview(); let p = proxy.clone(); let p2 = proxy.clone(); let wv2 = wv.clone();
    unsafe {
        let mut token0 = Default::default();
        let _ = wv.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let uri = { let mut u = windows_core::PWSTR::null(); if args.Uri(&mut u).is_err() { return Ok(()); } webview2_com::take_pwstr(u) };
            let (blocked, rewrite) = { let st = safe.lock().unwrap();
                (safe_blocked(&st, &uri), if st.on { safe_search_url(&uri) } else { None }) };
            if let Some(time_up) = blocked {
                let _ = args.SetCancel(true);
                let _ = p2.send_event(Ev::SafeBlocked(time_up));
            } else if let Some(u) = rewrite {
                let _ = args.SetCancel(true);
                let _ = wv2.Navigate(&windows_core::HSTRING::from(u));
            }
            Ok(())
        })), &mut token0);
        let mut token = Default::default();
        let _ = wv.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut ok = windows_core::BOOL(0);
            if args.IsSuccess(&mut ok).is_ok() && !ok.as_bool() {
                let mut st = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_ERROR_STATUS::default();
                let _ = args.WebErrorStatus(&mut st);
                // 14 = العملية تلغات (المستخدم وقف/تنقل آخر): ماشي خطأ.
                if st.0 != 14 { let _ = p.send_event(Ev::NavErr(id, st.0)); }
            }
            Ok(())
        })), &mut token);
    }
}
fn tab(w: &Window, ctx: &mut WebContext, p: &EventLoopProxy<Ev>, id: u32, url: &str, y: f64, lang: &str, ad: SharedAd, dark: bool, perm: SharedPerm, vpn: &VpnCfg, private: bool, profile: &str, safe: SharedSafe) -> Option<Tab> {
    let (a, b, c, d, e, f) = (p.clone(), p.clone(), p.clone(), p.clone(), p.clone(), p.clone());
    // NE JAMAIS verrouiller deux fois dans la même expression : les gardes
    // temporaires vivent jusqu'à la fin de l'instruction, le second lock()
    // bloquait le thread UI pour toujours (0.1.4 : « يفتح بس يقعد معلق »).
    let (ad_on, ad_white, yt_on, guard_on, ext_on) = { let st = ad.lock().unwrap(); (st.on, st.white.iter().cloned().collect::<Vec<_>>(), st.yt, st.guard, st.ext.clone()) };
    let panel = settings_panel(url).unwrap_or("");
    let is_settings = !panel.is_empty();
    let init = format!("window.__private={private};window.__dark={dark};window.__lang='{lang}';window.__version='{VERSION}';window.__panel='{panel}';window.__adOn={ad_on};window.__ytOn={yt_on};window.__guardOn={guard_on};window.__adWhite={};window.__ext={};{KEYS}{}", json!(ad_white), json!(ext_on), if is_settings { String::new() } else { format!("{AD_SCRIPT}{GUARD_SCRIPT}{EXT_SCRIPT}") });
    let isolated = private || !profile.is_empty();
    let mut builder = WebViewBuilder::new_with_web_context(ctx)
        .with_background_color(bg(dark))
        .with_incognito(private)
        .with_bounds(rect(w, 0.0, y));
    // بروفايل مسمى: كوكيز/تخزين/كاش معزولين ومحفوظين (WebView2 multi-profile).
    if !private && !profile.is_empty() { builder = builder.with_profile_name(format!("sf-{profile}")); }
    if let Some(px) = vpn_proxy(vpn) { builder = builder.with_proxy_config(px); }
    let builder = builder
        .with_initialization_script(&init)
        // Les sites ne peuvent envoyer que ces quatre commandes.
        .with_ipc_handler(move |r| {
            // Les sites ne peuvent envoyer que ces commandes ; open/search sont
            // restreints (page d'accueil) et revalidés dans la boucle.
            let m = r.body().as_str();
            if is_settings || ["new", "newpriv", "close", "reopen", "focus", "findopen", "openhist", "opendl", "favtoggle", "zoomin", "zoomout", "zoomreset", "errretry", "errhome", "reload", "nexttab", "prevtab", "back", "fwd"].contains(&m) || m.starts_with("open|https://") || m.starts_with("search|") || m.starts_with("adlearn|") || m.starts_with("selnum|") {
                let _ = a.send_event(Ev::Cmd(r.body().clone()));
            }
        })
        .with_document_title_changed_handler(move |t| { let _ = b.send_event(Ev::Title(id, t)); })
        .with_on_page_load_handler(move |ev, u| { let _ = c.send_event(Ev::Load(id, matches!(ev, PageLoadEvent::Started), u)); })
        .with_new_window_req_handler(move |u, _| { let _ = d.send_event(Ev::Open(id, u)); NewWindowResponse::Deny })
        // Téléchargements réels : dossier Downloads, nom unique, retour UI.
        // Sans ces handlers, WebView2 ne montre rien et l'utilisateur croit
        // que « ça ne télécharge pas ».
        .with_download_started_handler(move |_url, path| {
            let name = path.file_name().and_then(|v| v.to_str()).unwrap_or("download").to_string();
            *path = unique_path(downloads_dir().join(&name));
            let _ = e.send_event(Ev::DlStart(name)); true
        })
        .with_download_completed_handler(move |_url, path, ok| {
            let name = path.as_ref().and_then(|v| v.to_str()).unwrap_or("").to_string();
            let _ = f.send_event(Ev::DlDone(name, ok));
        });
    let builder = if is_settings { builder.with_html(settings_html()) }
        else if url.is_empty() { builder.with_html(html(if private { PRIV } else { HOME })) } else { builder.with_url(url) };
    let view = builder.build_as_child(w).ok()?; if !is_settings { attach_adblock(&view, p, ad, isolated); } attach_shot_key(&view, p); if !is_settings { attach_permissions(&view, p, perm, isolated); attach_nav(&view, p, id, safe); } apply_color_scheme(&view, dark);
    Some(Tab { id, view, title: if is_settings { "SF Surf".into() } else if private && url.is_empty() { priv_title(lang).into() } else if url.is_empty() { home_title(lang).into() } else { newtab_title(lang).into() }, loading: false, home: url.is_empty(), settings: is_settings, panel: panel.into(), last: std::time::Instant::now(), sleeping: false, mem_low: false, zoom: 1.0, err_url: String::new(), private, profile: profile.into(), shown: false })
}

fn b64decode(s: &str) -> Vec<u8> {
    let val = |c: u8| -> Option<u32> { match c {
        b'A'..=b'Z' => Some((c - b'A') as u32), b'a'..=b'z' => Some((c - b'a' + 26) as u32),
        b'0'..=b'9' => Some((c - b'0' + 52) as u32), b'+' => Some(62), b'/' => Some(63), _ => None } };
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0);
    for &c in s.as_bytes() { if c == b'=' { break; }
        if let Some(v) = val(c) { acc = (acc << 6) | v; bits += 6;
            if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); } } }
    out
}
// --- Dossier d'installation propre + détection archive/temp ---
// Cause confirmée du « update shake » : lancé depuis un zip/RAR sans
// extraction, l'exe vit dans %TEMP%\Rar$EX... ; l'archiveur nettoie ce
// dossier temporaire à la fermeture, donc un remplacement sur place ne
// tient pas (et l'ancien code avalait l'erreur en silence : booléen seul,
// boutons cachés, aucun motif affiché). On détecte ce cas, on l'explique
// dans les 7 langues, et on installe/met à jour dans un vrai dossier.
fn install_dir() -> std::path::PathBuf {
    if let Some(d) = std::env::var_os("LOCALAPPDATA") { return std::path::PathBuf::from(d).join("SF Surf"); }
    if let Some(d) = std::env::var_os("USERPROFILE") { return std::path::PathBuf::from(d).join("SF Surf"); }
    std::env::temp_dir().join("SF Surf")
}
fn norm_path(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('/', "\\").to_lowercase()
}
fn is_temp_path(path: &std::path::Path) -> bool {
    let n = norm_path(path);
    for var in ["TEMP", "TMP"] {
        if let Some(t) = std::env::var_os(var) {
            let t = norm_path(std::path::Path::new(&t));
            if !t.is_empty() && n.starts_with(&t) { return true; }
        }
    }
    // WinRAR (Rar$EX/Rar$DI), 7-Zip, dossiers Temp/Tmp, INetCache.
    ["\\appdata\\local\\temp\\", "\\windows\\temp\\", "\\temp\\rar$", "\\rar$",
     "\\temp\\7z", "\\7zo", "\\inetcache\\", "\\temp\\", "\\tmp\\"]
        .iter().any(|m| n.contains(m))
}
fn dir_writable(dir: &std::path::Path) -> bool {
    let probe = dir.join(format!(".sfsurf-write-test-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"ok").is_ok();
    if ok { let _ = std::fs::remove_file(&probe); }
    ok
}
// Some("temp"|"readonly") si l'exe courant ne peut pas se mettre à jour
// sur place : dossier temporaire d'archive, ou dossier non inscriptible.
fn needs_install() -> Option<&'static str> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if norm_path(dir) == norm_path(&install_dir()) { return None; }
    if is_temp_path(&exe) { return Some("temp"); }
    if !dir_writable(dir) { return Some("readonly"); }
    None
}
fn verify_file(tmp: &std::path::Path, size: u64) -> Result<(), String> {
    let meta = std::fs::metadata(tmp).map_err(|e| format!("verify {}: {e}", tmp.display()))?;
    if meta.len() != size || size < 10_000 || size > 30_000_000 {
        return Err(format!("verify {}: size {} != {size}", tmp.display(), meta.len()));
    }
    use std::io::Read;
    let mut head = [0u8; 2];
    std::fs::File::open(tmp).and_then(|mut f| f.read_exact(&mut head))
        .map_err(|e| format!("verify {}: {e}", tmp.display()))?;
    if &head != b"MZ" { return Err(format!("verify {}: not a Windows program (MZ)", tmp.display())); }
    Ok(())
}
// Remplacement sûr dans `dir` : renommer l'ancien, poser le nouveau,
// rollback si échec. Retourne le chemin de l'exe à relancer, ou le motif
// exact de l'échec (jamais d'échec silencieux).
fn place_files(files: &[(String, std::path::PathBuf, u64)], dir: &std::path::Path)
    -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
    for (_, tmp, size) in files { verify_file(tmp, *size)?; }
    let mut done: Vec<(std::path::PathBuf, std::path::PathBuf)> = vec![]; // (cible, ancien)
    let rollback = |done: &Vec<(std::path::PathBuf, std::path::PathBuf)>| {
        for (t, o) in done.iter().rev() { let _ = std::fs::remove_file(t); let _ = std::fs::rename(o, t); }
    };
    for (name, tmp, _) in files {
        let target = dir.join(if name == "SF-Surf.exe" { "SF-Surf.exe" } else { name.as_str() });
        let old = target.with_extension(format!("{}.old", target.extension().and_then(|e| e.to_str()).unwrap_or("bin")));
        let _ = std::fs::remove_file(&old);
        if target.exists() {
            if let Err(e) = std::fs::rename(&target, &old) {
                rollback(&done);
                return Err(format!("rename {}: {e}", target.display()));
            }
        }
        if let Err(e) = std::fs::copy(tmp, &target) {
            let _ = std::fs::remove_file(&target); let _ = std::fs::rename(&old, &target);
            rollback(&done);
            return Err(format!("copy to {}: {e}", target.display()));
        }
        done.push((target, old));
    }
    Ok(dir.join("SF-Surf.exe"))
}
fn apply_update(files: &[(String, std::path::PathBuf, u64)]) -> Result<std::path::PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let parent = exe.parent().map(|d| d.to_path_buf())
        .ok_or_else(|| format!("no folder for {}", exe.display()))?;
    // Depuis une archive/temp ou un dossier non inscriptible : la nouvelle
    // version s'installe dans le dossier propre et se relance de là.
    let dir = if needs_install().is_some() { install_dir() } else { parent };
    place_files(files, &dir)
}
// « Installer proprement » en un clic : copie l'exe + la DLL courants dans
// %LOCALAPPDATA%\SF Surf et relance de là, pour que les mises à jour tiennent.
fn self_install() -> Result<std::path::PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let parent = exe.parent().map(|d| d.to_path_buf())
        .ok_or_else(|| format!("no folder for {}", exe.display()))?;
    let dir = install_dir();
    if norm_path(&parent) == norm_path(&dir) {
        return Err(format!("already installed in {}", dir.display()));
    }
    let mut files = vec![("SF-Surf.exe".to_string(), exe.clone(),
        std::fs::metadata(&exe).map(|m| m.len()).unwrap_or(0))];
    let dll = parent.join("WebView2Loader.dll");
    if dll.exists() {
        files.push(("WebView2Loader.dll".to_string(), dll.clone(),
            std::fs::metadata(&dll).map(|m| m.len()).unwrap_or(0)));
    }
    place_files(&files, &dir)
}

// --- Téléchargement de mise à jour natif (pas de fetch JS) ---
// Cause confirmée de l'échec à 0 % sur 0.1.8 : fetch() vers
// github.com/.../releases/download/... reçoit un 302 vers
// release-assets.githubusercontent.com SANS en-tête
// Access-Control-Allow-Origin, donc WebView2 bloque la réponse (CORS)
// avant le premier octet. L'API GitHub, elle, autorise CORS : le prompt
// s'affichait, puis le téléchargement mourait à 0 %. On télécharge donc
// en natif avec curl.exe (livré avec Windows, suit les redirections),
// repli PowerShell Invoke-WebRequest, extraction Expand-Archive, puis
// le même remplacement sûr. Aucune dépendance lourde ajoutée.
fn no_window(cmd: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}
fn run_polled(mut cmd: std::process::Command, zip: &std::path::Path, size: u64,
              p: &EventLoopProxy<Ev>, log: &std::path::Path) -> Result<(), String> {
    let logf = std::fs::File::create(log).map_err(|e| format!("log {}: {e}", log.display()))?;
    let logf2 = logf.try_clone().map_err(|e| format!("log: {e}"))?;
    let mut child = no_window(&mut cmd).stdout(logf).stderr(logf2).spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let mut last = u32::MAX;
    loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                if st.success() { return Ok(()); }
                let tail = std::fs::read_to_string(log).unwrap_or_default();
                let tail: String = tail.chars().rev().take(300).collect::<String>().chars().rev().collect();
                return Err(format!("exit {st}: {}", tail.trim()));
            }
            Ok(None) => {
                if size > 0 {
                    let got = std::fs::metadata(zip).map(|m| m.len()).unwrap_or(0);
                    let pct = ((got * 100) / size).min(99) as u32;
                    if pct != last { last = pct; let _ = p.send_event(Ev::UpdProgress(pct)); }
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            Err(e) => return Err(format!("wait: {e}")),
        }
    }
}
fn download_and_apply(url: String, size: u64, dir: std::path::PathBuf, p: EventLoopProxy<Ev>) {
    let result = (|| -> Result<std::path::PathBuf, String> {
        let upd = dir.join("update");
        std::fs::create_dir_all(&upd).map_err(|e| format!("mkdir {}: {e}", upd.display()))?;
        let zip = upd.join("SF-Surf-Windows.zip");
        let _ = std::fs::remove_file(&zip);
        let log = upd.join("download.log");
        // 1) curl.exe système, suit le 302 GitHub -> release-assets.
        let curl = std::env::var_os("SystemRoot")
            .map(|r| std::path::PathBuf::from(r).join("System32\\curl.exe"))
            .filter(|c| c.exists())
            .unwrap_or_else(|| std::path::PathBuf::from("curl.exe"));
        let mut cmd = std::process::Command::new(&curl);
        cmd.args(["-L", "--fail", "--retry", "2", "--connect-timeout", "15",
                  "--max-time", "300", "-o"]).arg(&zip).arg(&url);
        if let Err(curl_err) = run_polled(cmd, &zip, size, &p, &log) {
            // 2) Repli PowerShell (suit aussi les redirections).
            let _ = std::fs::remove_file(&zip);
            let ps = format!("$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}'",
                url.replace('\'', ""), zip.display().to_string().replace('\'', "''"));
            let mut cmd = std::process::Command::new("powershell.exe");
            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps]);
            run_polled(cmd, &zip, size, &p, &log)
                .map_err(|ps_err| format!("download failed (curl: {curl_err}; powershell: {ps_err})"))?;
        }
        let got = std::fs::metadata(&zip).map(|m| m.len())
            .map_err(|e| format!("downloaded file: {e}"))?;
        if size > 0 && got != size {
            return Err(format!("download size {got} != expected {size}"));
        }
        let _ = p.send_event(Ev::UpdProgress(100));
        // Extraction native, puis remplacement sûr (dossier propre si temp).
        let ext = upd.join("extracted");
        let _ = std::fs::remove_dir_all(&ext);
        let ps = format!("Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            zip.display().to_string().replace('\'', "''"),
            ext.display().to_string().replace('\'', "''"));
        let out = no_window(&mut std::process::Command::new("powershell.exe"))
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps])
            .output().map_err(|e| format!("extract spawn: {e}"))?;
        if !out.status.success() {
            return Err(format!("extract: {}", String::from_utf8_lossy(&out.stderr).trim()));
        }
        let exe = ext.join("SF-Surf.exe");
        if !exe.exists() { return Err("update package incomplete: SF-Surf.exe missing".into()); }
        let mut files = vec![("SF-Surf.exe".to_string(), exe.clone(),
            std::fs::metadata(&exe).map(|m| m.len()).unwrap_or(0))];
        let dll = ext.join("WebView2Loader.dll");
        if dll.exists() {
            files.push(("WebView2Loader.dll".to_string(), dll.clone(),
                std::fs::metadata(&dll).map(|m| m.len()).unwrap_or(0)));
        }
        apply_update(&files)
    })();
    let _ = p.send_event(Ev::UpdDone(result));
}


// ---- الخفة المقاسة + نوم التبويبات (0.1.22) ----
// ميزان: الخفة قانون بالأرقام. القياس حقيقي على جهاز المستخدم: ذاكرة
// SF Surf + كل عمليات WebView2 التابعة ليه (شجرة العمليات)، حجم الـexe،
// ووقت الإقلاع. النوم حقيقي عبر WebView2 TrySuspend (تجميد + تحرير ذاكرة،
// الاستيقاظ في نفس البلاصة بلا إعادة تحميل) + هدف ذاكرة منخفض للخلفية.
// ما يرقدش: التبويب النشط، الإعدادات، الرئيسية، اللي يتحمّل، وWebView2
// نفسو يرفض نوم اللي يشغّل صوت/فيديو — الفشل يعني إعادة محاولة بعد المدة.
fn set_mem_low(view: &WebView, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    use wry::WebViewExtWindows;
    unsafe {
        if let Ok(wv) = view.webview().cast::<ICoreWebView2_19>() {
            let _ = wv.SetMemoryUsageTargetLevel(if low {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL });
        }
    }
}
fn sleep_tab(t: &mut Tab, p: &EventLoopProxy<Ev>) {
    use webview2_com::{Microsoft::Web::WebView2::Win32::ICoreWebView2_3, TrySuspendCompletedHandler};
    use windows_core::Interface;
    use wry::WebViewExtWindows;
    if t.sleeping { return; }
    t.sleeping = true; // متفائل: callback يصحّح إذا رفض WebView2
    let (id, p2) = (t.id, p.clone());
    unsafe {
        match t.view.webview().cast::<ICoreWebView2_3>() {
            Ok(wv) => {
                let handler = TrySuspendCompletedHandler::create(Box::new(move |hr, ok| {
                    let _ = p2.send_event(Ev::Slept(id, hr.is_ok() && ok));
                    Ok(())
                }));
                if wv.TrySuspend(&handler).is_err() { t.sleeping = false; t.last = std::time::Instant::now(); }
            }
            Err(_) => { t.sleeping = false; t.last = std::time::Instant::now(); }
        }
    }
}
fn wake_tab(t: &mut Tab) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows_core::Interface;
    use wry::WebViewExtWindows;
    if t.sleeping {
        unsafe {
            if let Ok(wv) = t.view.webview().cast::<ICoreWebView2_3>() { let _ = wv.Resume(); }
        }
        t.sleeping = false;
    }
    t.last = std::time::Instant::now();
    if t.mem_low { set_mem_low(&t.view, false); t.mem_low = false; }
}
fn sleep_eligible(t: &Tab, active: u32) -> bool {
    t.id != active && !t.settings && !t.home && !t.loading && !t.sleeping
        && t.view.url().map(|u| u.starts_with("http")).unwrap_or(false)
}
// قياس ذاكرة شجرة العمليات (SF Surf + WebView2) عبر Win32 مباشرة،
// بلا مكتبة جديدة. يُستدعى غير كي المستخدم يفتح مختبر الخفة/يعاود القياس.
#[repr(C)]
struct ProcessEntry { size: u32, usage: u32, pid: u32, heap: usize, module: u32,
    threads: u32, parent: u32, pri: i32, flags: u32, exe: [u16; 260] }
#[repr(C)]
#[derive(Default)]
struct MemCounters { cb: u32, faults: u32, peak_ws: usize, ws: usize,
    q_peak_paged: usize, q_paged: usize, q_peak_nonpaged: usize, q_nonpaged: usize,
    pagefile: usize, peak_pagefile: usize, private: usize }
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(snap: isize, e: *mut ProcessEntry) -> i32;
    fn Process32NextW(snap: isize, e: *mut ProcessEntry) -> i32;
    fn CloseHandle(h: isize) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn GetCurrentProcessId() -> u32;
}
#[link(name = "psapi")]
unsafe extern "system" { fn GetProcessMemoryInfo(h: isize, c: *mut MemCounters, cb: u32) -> i32; }
fn measure_memory() -> (u64, u64, u64) { // (working MB, private MB, processes)
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x2, 0); // TH32CS_SNAPPROCESS
        if snap == -1 { return (0, 0, 0); }
        let mut parent: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        let mut e = ProcessEntry { size: std::mem::size_of::<ProcessEntry>() as u32, usage: 0,
            pid: 0, heap: 0, module: 0, threads: 0, parent: 0, pri: 0, flags: 0, exe: [0; 260] };
        if Process32FirstW(snap, &mut e) != 0 {
            loop {
                parent.insert(e.pid, e.parent);
                if Process32NextW(snap, &mut e) == 0 { break; }
            }
        }
        CloseHandle(snap);
        let root = GetCurrentProcessId();
        let mut mine: Vec<u32> = vec![root];
        let mut grew = true;
        while grew { grew = false;
            for (pid, par) in &parent {
                if mine.contains(par) && !mine.contains(pid) { mine.push(*pid); grew = true; }
            }
        }
        let (mut ws, mut priv_b, mut n) = (0u64, 0u64, 0u64);
        for pid in mine {
            let h = OpenProcess(0x0400 | 0x0010, 0, pid); // QUERY_INFORMATION | VM_READ
            if h == 0 { continue; }
            let mut c = MemCounters { cb: std::mem::size_of::<MemCounters>() as u32, ..Default::default() };
            if GetProcessMemoryInfo(h, &mut c, c.cb) != 0 {
                ws += c.ws as u64; priv_b += c.private as u64; n += 1;
            }
            CloseHandle(h);
        }
        (ws / 1_048_576, priv_b / 1_048_576, n)
    }
}
fn lite_js(tabs: &[Tab], sleep_mins: u64, startup_ms: u64, blocked: u64) -> String {
    let (ram, priv_mb, procs) = measure_memory();
    let exe_kb = std::env::current_exe().and_then(|e| std::fs::metadata(e))
        .map(|m| m.len() / 1024).unwrap_or(0);
    format!("setLite({})", json!({"ram": ram, "priv": priv_mb, "procs": procs,
        "exe_kb": exe_kb, "startup_ms": startup_ms, "tabs": tabs.len(),
        "sleeping": tabs.iter().filter(|t| t.sleeping).count(),
        "sleep_mins": sleep_mins, "blocked": blocked}))
}

fn prof_js(profiles: &[(String, String)], active_prof: &str) -> String {
    format!("setProfiles({},{})", json!(profiles.iter().map(|(i, n)| json!({"id": i, "name": n})).collect::<Vec<_>>()), json!(active_prof))
}
fn prof_slug(name: &str, profiles: &[(String, String)]) -> String {
    let mut id: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    while id.contains("--") { id = id.replace("--", "-"); }
    let id = id.trim_matches('-').chars().take(24).collect::<String>();
    let base_id = if id.is_empty() { format!("p{}", profiles.len() + 1) } else { id };
    let mut out = base_id.clone(); let mut n = 2;
    while profiles.iter().any(|(i, _)| i == &out) { out = format!("{base_id}-{n}"); n += 1; }
    out
}

// ---- مساعد ذكي (إصلاح 0.1.35): المفتاح كان يتحفظ في localStorage تاع
// صفحة إعدادات محمّلة بـ with_html (أصل opaque/about:blank)، فالحفظ يقدر
// يفشل بصمت ولا يبقى — زر اختبار الاتصال بان ما يدير والو والمفتاح ما
// يتحفظش. دروك: التخزين والطلبات في Rust برك، ملف محلي assistant.json
// في مجلد بيانات SF Surf، والمفتاح ما يوصلش لJavaScript تاع أي صفحة
// (حتى الإعدادات تشوف غير ••••+آخر 4 والحالة). curl.exe تاع ويندوز
// يقرا الإعدادات (بما فيها الترويسات) من stdin: المفتاح ما يبانش في
// سطر الأوامر وما يتسجلش في حتى log.
const API_PROVS: &[&str] = &["anthropic", "gemini", "openai", "custom"];
fn api_mask(key: &str) -> String {
    let tail: String = key.chars().rev().take(4).collect::<String>().chars().rev().collect();
    if key.chars().count() > 4 { format!("••••{tail}") } else { "••••".into() }
}
fn api_sanitize(mut v: serde_json::Value) -> serde_json::Value {
    if !v.is_object() { v = json!({}); }
    let active = v.get("active").and_then(|x| x.as_str()).filter(|a| API_PROVS.contains(a)).unwrap_or("anthropic").to_string();
    let mut provs = serde_json::Map::new();
    for name in API_PROVS {
        let src = v.pointer(&format!("/providers/{name}")).cloned().unwrap_or(json!({}));
        let get = |k: &str, max: usize| src.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().chars().take(max).collect::<String>();
        let status = src.get("status").and_then(|x| x.as_str()).filter(|x| ["connected", "error", "untested"].contains(x)).unwrap_or("untested");
        // إصلاح 0.1.37: النماذج الافتراضية القديمة تقاعدت وترجع HTTP 404
        // (فؤاد شافها). نهاجرو غير الافتراضيات المعروفة المتقاعدة، ماشي
        // اختيارات المستخدم الأخرى.
        let model0 = get("model", 128);
        let model = match (*name, model0.as_str()) {
            ("anthropic", "claude-3-5-sonnet-latest") | ("anthropic", "claude-3-5-sonnet-20241022")
            | ("anthropic", "claude-sonnet-4-5") | ("anthropic", "claude-sonnet-4-5-20250929") => "claude-sonnet-5-5".to_string(),
            ("gemini", "gemini-2.0-flash") | ("gemini", "gemini-1.5-flash") | ("gemini", "gemini-2.5-flash") => "gemini-3.5-flash-lite".to_string(),
            ("openai", "gpt-4o-mini") | ("openai", "gpt-5-mini") | ("openai", "gpt-5-nano") => "gpt-5.4-mini".to_string(),
            _ => model0,
        };
        provs.insert(name.to_string(), json!({"key": get("key", 512), "model": model, "base": get("base", 256), "status": status}));
    }
    json!({"active": active, "providers": provs})
}
// إصلاح 0.1.36: فشل القراءة/الكتابة ما يبقاش صامتاً. الحالة ترجع للواجهة
// (storage: ok/readfail/writefail) وتبان للمستخدم في 7 لغات.
fn api_load(path: &std::path::Path) -> (serde_json::Value, &'static str) {
    match std::fs::read_to_string(path) {
        Ok(t) => match serde_json::from_str(&t) {
            Ok(v) => (api_sanitize(v), "ok"),
            Err(_) => (api_sanitize(json!({})), "readfail"),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (api_sanitize(json!({})), "ok"),
        Err(_) => (api_sanitize(json!({})), "readfail"),
    }
}
fn api_persist(path: &std::path::Path, cfg: &serde_json::Value) -> bool {
    // كتابة ذرية + تحقق بإعادة القراءة: "محفوظ" تعني الملف على القرص فعلاً،
    // ماشي غير في الذاكرة (فؤاد: عاود دخل ما لقاش المفتاح).
    let Some(d) = path.parent() else { return false };
    if std::fs::create_dir_all(d).is_err() { return false; }
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, serde_json::to_string(cfg).unwrap_or_default()).is_err() { return false; }
    if std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        if std::fs::write(path, serde_json::to_string(cfg).unwrap_or_default()).is_err() { return false; }
    }
    let (back, st) = api_load(path);
    st == "ok" && back == api_sanitize(cfg.clone())
}
fn api_state(cfg: &serde_json::Value, msg: &str, msg_provider: &str, storage: &str) -> serde_json::Value {
    let mut provs = serde_json::Map::new();
    for name in API_PROVS {
        let src = cfg.pointer(&format!("/providers/{name}")).cloned().unwrap_or(json!({}));
        let key = src.get("key").and_then(|x| x.as_str()).unwrap_or("");
        provs.insert(name.to_string(), json!({
            "saved": !key.is_empty(), "masked": if key.is_empty() { String::new() } else { api_mask(key) },
            "model": src.get("model").and_then(|x| x.as_str()).unwrap_or(""),
            "base": src.get("base").and_then(|x| x.as_str()).unwrap_or(""),
            "status": src.get("status").and_then(|x| x.as_str()).unwrap_or("untested")}));
    }
    json!({"active": cfg.get("active").and_then(|x| x.as_str()).unwrap_or("anthropic"),
           "providers": provs, "msg": msg, "msgProvider": msg_provider, "storage": storage})
}
fn api_state_js(cfg: &serde_json::Value, msg: &str, msg_provider: &str, storage: &str) -> String {
    format!("typeof setApiState=='function'&&setApiState({})", api_state(cfg, msg, msg_provider, storage))
}
// يحفظ مزوّد واحد ويجعله النشط. مفتاح فارغ + مفتاح محفوظ = يبقى المحفوظ
// (المستخدم يقدر يبدل النموذج بلا ما يعاود يلصق). فارغ بلا محفوظ = خطأ واضح.
fn api_apply_save(cfg: &mut serde_json::Value, arg: &str) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(arg).map_err(|_| "paste".to_string())?;
    let provider = v.get("provider").and_then(|x| x.as_str()).filter(|a| API_PROVS.contains(a)).ok_or("paste")?.to_string();
    let get = |k: &str, max: usize| v.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().chars().take(max).collect::<String>();
    let (mut key, model, base) = (get("key", 512), get("model", 128), get("base", 256));
    let old = cfg.pointer(&format!("/providers/{provider}")).cloned().unwrap_or(json!({}));
    let old_key = old.get("key").and_then(|x| x.as_str()).unwrap_or("");
    if key.is_empty() { key = old_key.to_string(); }
    if key.is_empty() { return Err("paste".into()); }
    let changed = key != old_key
        || model != old.get("model").and_then(|x| x.as_str()).unwrap_or("")
        || base != old.get("base").and_then(|x| x.as_str()).unwrap_or("");
    let status = if changed { "untested" } else { old.get("status").and_then(|x| x.as_str()).unwrap_or("untested") };
    cfg["active"] = json!(provider);
    cfg["providers"][&provider] = json!({"key": key, "model": model, "base": base, "status": status});
    Ok(provider)
}
fn api_curl_escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"").replace(['\n', '\r'], " ") }
// طلب واحد للمزوّد. الأخطاء رموز قصيرة تترجم في الواجهة (7 لغات):
// nokey / nomodel / badbase / http:NNN / net. بلا مفتاح في أي رسالة.
fn api_request(cfg: &serde_json::Value, provider: &str, messages: &serde_json::Value) -> Result<String, String> {
    let src = cfg.pointer(&format!("/providers/{provider}")).cloned().unwrap_or(json!({}));
    let key = src.get("key").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    if key.is_empty() { return Err("nokey".into()); }
    let default_model = match provider { "anthropic" => "claude-sonnet-5-5", "gemini" => "gemini-3.5-flash-lite", "openai" => "gpt-5.4-mini", _ => "" };
    let model = { let m = src.get("model").and_then(|x| x.as_str()).unwrap_or("").trim(); if m.is_empty() { default_model } else { m } }.to_string();
    if model.is_empty() { return Err("nomodel".into()); }
    let msgs: Vec<serde_json::Value> = messages.as_array().cloned().unwrap_or_default().into_iter().take(24)
        .filter_map(|m| { let role = m.get("role").and_then(|x| x.as_str())?;
            let content: String = m.get("content").and_then(|x| x.as_str())?.chars().take(12000).collect();
            ["system", "user", "assistant"].contains(&role).then(|| json!({"role": role, "content": content})) }).collect();
    if msgs.is_empty() { return Err("net".into()); }
    let sys = msgs.iter().find(|m| m["role"] == "system").and_then(|m| m["content"].as_str()).unwrap_or("").to_string();
    let rest: Vec<serde_json::Value> = msgs.iter().filter(|m| m["role"] != "system").cloned().collect();
    let (url, headers, body): (String, Vec<String>, serde_json::Value) = match provider {
        "anthropic" => ("https://api.anthropic.com/v1/messages".into(),
            vec![format!("x-api-key: {key}"), "anthropic-version: 2023-06-01".into()],
            json!({"model": model, "max_tokens": 1024, "system": sys, "messages": rest})),
        "gemini" => (format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
                model.chars().filter(|c| c.is_ascii_alphanumeric() || ".-_".contains(*c)).collect::<String>()),
            vec![format!("x-goog-api-key: {key}")],
            json!({"systemInstruction": if sys.is_empty() { serde_json::Value::Null } else { json!({"parts": [{"text": sys}]}) },
                   "contents": rest.iter().map(|m| json!({"role": if m["role"] == "assistant" { "model" } else { "user" },
                       "parts": [{"text": m["content"]}]})).collect::<Vec<_>>()})),
        _ => {
            let base = { let b = src.get("base").and_then(|x| x.as_str()).unwrap_or("").trim().trim_end_matches('/');
                if b.is_empty() { "https://api.openai.com/v1" } else { b } }.to_string();
            let local = base.starts_with("http://localhost") || base.starts_with("http://127.0.0.1");
            if !(base.starts_with("https://") || local) || base.chars().any(|c| c.is_whitespace() || c == '"' || c == '\'') {
                return Err("badbase".into());
            }
            (format!("{base}/chat/completions"), vec![format!("Authorization: Bearer {key}")],
             json!({"model": model, "messages": msgs}))
        }
    };
    let mut config = format!("url = \"{}\"\nrequest = \"POST\"\nheader = \"Content-Type: application/json\"\n", api_curl_escape(&url));
    for h in &headers { config += &format!("header = \"{}\"\n", api_curl_escape(h)); }
    config += &format!("data = \"{}\"\n", api_curl_escape(&body.to_string()));
    use std::io::Write;
    // بلا نافذة CMD أبداً (0.1.38): كل شيء في الخلفية، المستعمل ما يشوف والو.
    let mut child = no_window(&mut std::process::Command::new("curl.exe"))
        .args(["-sS", "--connect-timeout", "10", "--max-time", "30", "-K", "-", "-w", "\n%{http_code}"])
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
        .spawn().map_err(|_| "net".to_string())?;
    if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(config.as_bytes()); }
    let out = child.wait_with_output().map_err(|_| "net".to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let (body_text, code) = text.rsplit_once('\n').unwrap_or((&text, "0"));
    let code: u32 = code.trim().parse().unwrap_or(0);
    if code == 0 { return Err("net".into()); }
    if !(200..300).contains(&code) { return Err(format!("http:{code}")); }
    let j: serde_json::Value = serde_json::from_str(body_text).map_err(|_| "net".to_string())?;
    let answer = match provider {
        "anthropic" => j["content"].as_array().map(|a| a.iter().filter_map(|x| x["text"].as_str()).collect::<Vec<_>>().join("")),
        "gemini" => j.pointer("/candidates/0/content/parts").and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|x| x["text"].as_str()).collect::<Vec<_>>().join("")),
        _ => j.pointer("/choices/0/message/content").and_then(|x| x.as_str()).map(|x| x.to_string()),
    };
    answer.filter(|a| !a.trim().is_empty()).ok_or_else(|| "net".to_string())
}
fn api_spawn(proxy: &EventLoopProxy<Ev>, cfg: serde_json::Value, provider: String, id: u64, test: bool, messages: serde_json::Value) {
    let p2 = proxy.clone();
    std::thread::spawn(move || {
        let (ok, text, error) = match api_request(&cfg, &provider, &messages) {
            Ok(t) => (true, t, String::new()), Err(e) => (false, String::new(), e) };
        let _ = p2.send_event(Ev::ApiDone(json!({"id": id, "test": test, "provider": provider,
            "ok": ok, "text": text, "error": error}).to_string()));
    });
}
fn panel_js(tabs: &[Tab], popup: &Option<(Window, WebView)>, js: &str) {
    // إصلاح 0.1.30: ابعث للاثنين — قبل كانت الإجابة تروح لتبويب إعدادات
    // مخفي والقائمة المفتوحة ما يوصلها والو (prof/ext بانوا ما يخدموش).
    if let Some(t) = tabs.iter().find(|t| t.settings) { let _ = t.view.evaluate_script(js); }
    if let Some((_, pv)) = popup { let _ = pv.evaluate_script(js); }
}
fn main() {
    let boot = std::time::Instant::now();
    let mut startup_ms: u64 = 0;
    let el = EventLoopBuilder::<Ev>::with_user_event().build();
    let p = el.create_proxy();
    let w = WindowBuilder::new().with_title("SF Surf").with_window_icon(window_icon()).with_inner_size(LogicalSize::new(1200.0, 780.0)).build(&el).expect("fenêtre");
    let dir = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("SFSurf");
    let lang_file = dir.join("lang.txt");
    let mut lang = std::fs::read_to_string(&lang_file).unwrap_or_default().trim().to_string();
    if !["ar", "fr", "en", "zh", "es", "de", "tr"].contains(&lang.as_str()) { lang = "ar".into(); }
    let mut ctx = WebContext::new(Some(dir.clone()));
    // VPN تاع المستخدم: يقرا قبل أول WebView ويتطبق على الكل من الإقلاع.
    let vpn_file = dir.join("vpn.txt");
    let mut saved_vpn: VpnCfg = parse_vpn(&std::fs::read_to_string(&vpn_file).unwrap_or_default());
    let active_vpn: VpnCfg = saved_vpn.clone();
    let a = p.clone();
    let mut ui_builder = WebViewBuilder::new_with_web_context(&mut ctx).with_background_color((238, 246, 241, 255)).with_bounds(rect(&w, 0.0, 0.0)).with_html(html(include_str!("ui.html")))
        .with_ipc_handler(move |r| { let _ = a.send_event(Ev::Cmd(r.body().clone())); });
    if let Some(px) = vpn_proxy(&active_vpn) { ui_builder = ui_builder.with_proxy_config(px); }
    let ui = ui_builder.build_as_child(&w).expect("Le runtime WebView2 est requis");
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("exe.old"));
        if let Some(d) = exe.parent() { let _ = std::fs::remove_file(d.join("WebView2Loader.dll.old")); }
    }
    let ad_file = dir.join("adblock.txt");
    let ad_saved = std::fs::read_to_string(&ad_file).unwrap_or_default();
    let mut ad_lines = ad_saved.lines();
    let learn_file = dir.join("adlearn.txt");
    let learn_saved = std::fs::read_to_string(&learn_file).unwrap_or_default();
    let mut learn_lines = learn_saved.lines();
    let learn_on = learn_lines.next().map(|v| v != "off").unwrap_or(true);
    let mut rules: std::collections::HashMap<String, Rule> = std::collections::HashMap::new();
    for line in learn_lines {
        let f: Vec<&str> = line.split('|').collect();
        if f.len() == 5 {
            let mut r = Rule { score: f[1].parse().unwrap_or(0.0), hits: f[2].parse().unwrap_or(0),
                last: f[3].parse().unwrap_or(0), reported: f[4] == "1" };
            // اضمحلال عند الإقلاع + تنظيف القواعد الضعيفة القديمة
            let age_days = now_secs().saturating_sub(r.last) as f32 / 86400.0;
            if !r.reported { r.score *= 0.5f32.powf(age_days / 30.0); }
            if r.reported || r.score >= 1.0 { rules.insert(f[0].to_string(), r); }
        }
    }
    let guard_file = dir.join("guard.txt");
    let guard_on_saved = std::fs::read_to_string(&guard_file).map(|v| v.trim() != "off").unwrap_or(true);
    let yt_file = dir.join("youtube.txt");
    let yt_on_saved = std::fs::read_to_string(&yt_file).map(|v| v.trim() != "off").unwrap_or(true);
    let ck_file = dir.join("cookies.txt");
    let ck_saved = std::fs::read_to_string(&ck_file).unwrap_or_default();
    let mut ck_lines = ck_saved.lines();
    let ck_block = ck_lines.next().map(|v| v != "off").unwrap_or(true);
    let ck_clear_close = ck_lines.next().map(|v| v == "on").unwrap_or(false);
    let ck_white: std::collections::HashSet<String> = ck_lines.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
    let ad: SharedAd = std::sync::Arc::new(std::sync::Mutex::new(AdState {
        on: ad_lines.next().map(|v| v != "off").unwrap_or(true),
        white: ad_lines.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect(),
        count: 0, page_host: String::new(), learn: learn_on, rules, learned_blocked: 0, pending_report: 0,
        ck_block, ck_clear_close, ck_white, ck_stripped: 0, yt: yt_on_saved, guard: guard_on_saved,
        ext: std::fs::read_to_string(dir.join("ext.txt")).unwrap_or_default().lines().map(|v| v.trim().to_string()).filter(|v| EXT_IDS.contains(&v.as_str())).collect() }));
    let perm_file = dir.join("permissions.txt");
    let mut perm_rules: std::collections::HashMap<(String, String), bool> = std::collections::HashMap::new();
    for line in std::fs::read_to_string(&perm_file).unwrap_or_default().lines() {
        let f: Vec<&str> = line.split('|').collect();
        if f.len() == 3 && PERM_KINDS.contains(&f[1]) && !f[0].is_empty() {
            perm_rules.insert((f[0].to_string(), f[1].to_string()), f[2] == "allow");
        }
    }
    let perm: SharedPerm = std::sync::Arc::new(std::sync::Mutex::new(PermState {
        rules: perm_rules, pending: std::collections::HashMap::new(),
        queue: std::collections::VecDeque::new(), showing: None, next: 1 }));
    let theme_file = dir.join("theme.txt");
    let mut dark = std::fs::read_to_string(&theme_file).map(|v| v.trim() == "dark").unwrap_or(false);
    let restore_file = dir.join("restore.txt");
    let mut restore_on = std::fs::read_to_string(&restore_file).map(|v| v.trim() != "off").unwrap_or(true);
    // راحة الإنسان: مؤقّت محلي فقط، بلا أي جمع بيانات. الافتراضي 4 سوايع،
    // المستخدم يختار المدة أو يوقفو من الإعدادات (rest.txt: الدقائق، 0=إيقاف).
    let rest_file = dir.join("rest.txt");
    let mut rest_mins: u64 = std::fs::read_to_string(&rest_file).ok()
        .and_then(|v| v.trim().parse().ok())
        .filter(|m| [0, 1, 5, 30, 60, 120, 240, 420].contains(m)).unwrap_or(240);
    let mut rest_since = std::time::Instant::now();
    let mut rest_deadline = rest_since + std::time::Duration::from_secs(rest_mins * 60);
    let mut rest_shown = false;
    // نوم التبويبات: الدقائق قبل النوم (0=إيقاف)، الافتراضي 15، sleep.txt محلي.
    let sleep_file = dir.join("sleep.txt");
    let mut sleep_mins: u64 = std::fs::read_to_string(&sleep_file).ok()
        .and_then(|v| v.trim().parse().ok())
        .filter(|m| [0, 5, 15, 30, 60].contains(m)).unwrap_or(15);
    let session_file = dir.join("session.json");
    let mut restore_urls: Vec<String> = vec![]; let mut restore_active = 0usize; let mut restoring = false;
    if restore_on {
        if let Ok(v) = std::fs::read_to_string(&session_file).map(|t| serde_json::from_str::<serde_json::Value>(&t)) {
            if let Ok(v) = v {
                restore_urls = v["urls"].as_array().map(|a| a.iter().filter_map(|u| u.as_str()
                    .filter(|u| u.starts_with("http")).map(|u| u.to_string())).collect()).unwrap_or_default();
                restore_active = v["active"].as_u64().unwrap_or(0) as usize;
            }
        }
    }
    let fav_file = dir.join("favorites.json");
    let mut favorites: Vec<serde_json::Value> = std::fs::read_to_string(&fav_file).ok()
        .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let prof_file = dir.join("profiles.txt");
    // بروفايلات (0.1.27): id|name في profiles.txt، البيانات معزولة في WebView2.
    let mut profiles: Vec<(String, String)> = std::fs::read_to_string(&prof_file).unwrap_or_default().lines()
        .filter_map(|l| l.split_once('|').map(|(i, n)| (i.to_string(), n.to_string())))
        .filter(|(i, n)| !i.is_empty() && !n.is_empty()).take(12).collect();
    let safe_file = dir.join("safeshield.txt");
    let safe: SharedSafe = std::sync::Arc::new(std::sync::Mutex::new({
        let raw = std::fs::read_to_string(&safe_file).unwrap_or_default();
        let f: Vec<&str> = raw.trim().split('|').collect();
        if f.len() >= 6 { SafeState { on: f[0] == "1", salt: f[1].into(), pin_hash: f[2].into(),
            mins: f[3].parse().unwrap_or(0), deadline: f[4].parse().unwrap_or(0),
            allow: f[5].split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect() } }
        else { SafeState::default() }
    }));
    let hist_file = dir.join("history.json");
    let api_file = dir.join("assistant.json");
    let _ = std::fs::create_dir_all(&dir);
    let (mut api_cfg, api_storage0) = api_load(&api_file);
    let mut api_storage: String = api_storage0.into();
    let mut history: Vec<serde_json::Value> = std::fs::read_to_string(&hist_file).ok()
        .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut last_dl: Option<std::path::PathBuf> = None;
    let mut upd_files: Vec<(String, std::path::PathBuf, u64)> = vec![];
    let mut upd_cur: Option<std::path::PathBuf> = None;
    let (mut tabs, mut active, mut next, mut closed): (Vec<Tab>, u32, u32, Vec<String>) = (vec![], 0, 1, vec![]);
    let mut last_web: u32 = 0; // آخر تبويب ويب حقيقي (للمساعد/حاجب الإعلانات من صفحة الإعدادات)
    let mut popup: Option<(Window, WebView)> = None; let mut pop_open = false; let mut pop_hidden = std::time::Instant::now() - std::time::Duration::from_secs(1);
    // Anti-course de focus : l'ouverture du popup (fenêtre + WebView2 enfant)
    // génère des Focused(false) parasites immédiats ; on les ignore.
    let mut pop_opened = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let mut pop_focused = false; // le popup a réellement reçu le focus fenêtre
    let mut last_menu = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let mut main_at_open: Option<((i32, i32), (u32, u32))> = None;
    let mut session_cache = String::new();
    let mut last_render = String::new();
    let mut last_bounds: (u32, u32) = (0, 0);

    el.run(move |event, target, flow| {
        *flow = ControlFlow::Wait;
        // راحة الإنسان: نستيقظ عند الموعد فقط (خفيف)، إشعار لطيف قابل
        // للتأجيل/الإغلاق، أبداً ما يُفرض على المستخدم.
        if rest_mins > 0 && !rest_shown {
            if std::time::Instant::now() >= rest_deadline {
                rest_shown = true;
                let elapsed = (rest_since.elapsed().as_secs() / 60).max(1);
                let _ = ui.evaluate_script(&format!("restShow({elapsed})"));
            } else {
                *flow = ControlFlow::WaitUntil(rest_deadline);
            }
        }
        // نوم التبويبات: النشط ديما مستيقظ؛ الخامل بعد المدة يرقد،
        // ونستيقظو في موعد أقرب تبويب (بلا مؤقّت دوري ياكل البطارية).
        if sleep_mins > 0 {
            let now = std::time::Instant::now();
            let span = std::time::Duration::from_secs(sleep_mins * 60);
            let mut next_wake: Option<std::time::Instant> = None;
            for t in tabs.iter_mut() {
                if t.id == active { t.last = now; continue; }
                if sleep_eligible(t, active) {
                    if now.duration_since(t.last) >= span { sleep_tab(t, &p); }
                    else {
                        let at = t.last + span;
                        next_wake = Some(next_wake.map(|n| n.min(at)).unwrap_or(at));
                    }
                }
            }
            if let Some(at) = next_wake {
                let cur = match *flow { ControlFlow::WaitUntil(d) => Some(d), _ => None };
                *flow = ControlFlow::WaitUntil(cur.map(|d| d.min(at)).unwrap_or(at));
            }
        }
        let mut open: Option<String> = None; let mut open_priv = false; let mut open_prof = String::new();
        match event {
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } if window_id == w.id() => {
                { let mut st = perm.lock().unwrap();
                  for (_, pp) in st.pending.drain() { perm_apply(&pp.args, false);
                      unsafe { let _ = pp.deferral.Complete(); } } }
                save_session(&tabs, active, &dir, &session_file, restore_on, &mut session_cache);
                if ad.lock().unwrap().ck_clear_close { clear_cookies(&ui); }
                *flow = ControlFlow::Exit; return; }
            Event::WindowEvent { window_id, event: WindowEvent::Focused(true), .. } if popup.as_ref().map(|(pw, _)| pw.id()) == Some(window_id) => { pop_focused = true; return; }
            // Fermeture sur perte de focus seulement si le popup avait vraiment
            // le focus et après un délai de grâce : le WebView2 enfant vole le
            // focus à sa fenêtre parente dès l'ouverture, ce qui fermait le
            // menu instantanément (« تظهر وتختفي تمتم »).
            Event::WindowEvent { window_id, event: WindowEvent::Focused(false), .. } if popup.as_ref().map(|(pw, _)| pw.id()) == Some(window_id) && pop_open => {
                if pop_focused && pop_opened.elapsed() > std::time::Duration::from_millis(600) {
                    if let Some((pw, _)) = &popup { pw.set_visible(false); }
                    pop_open = false; pop_focused = false; pop_hidden = std::time::Instant::now();
                    let _ = ui.evaluate_script("setDots(false)");
                }
                return;
            }
            // Clic réel dans la fenêtre principale (page, barre) = clic extérieur.
            Event::WindowEvent { window_id, event: WindowEvent::Focused(true), .. } if window_id == w.id() && pop_open && pop_opened.elapsed() > std::time::Duration::from_millis(600) => {
                if let Some((pw, _)) = &popup { pw.set_visible(false); }
                pop_open = false; pop_focused = false; pop_hidden = std::time::Instant::now();
                let _ = ui.evaluate_script("setDots(false)"); return;
            }
            Event::WindowEvent { window_id, event: WindowEvent::Moved(pos), .. } if window_id == w.id() && pop_open => {
                // Ignorer les Moved parasites à l'ouverture et ceux qui ne
                // changent pas réellement la position.
                let moved = main_at_open.map(|((x, y), _)| (pos.x - x).abs() > 2 || (pos.y - y).abs() > 2).unwrap_or(true);
                if moved && pop_opened.elapsed() > std::time::Duration::from_millis(600) {
                    if let Some((pw, _)) = &popup { pw.set_visible(false); }
                    pop_open = false; pop_focused = false; pop_hidden = std::time::Instant::now();
                    let _ = ui.evaluate_script("setDots(false)");
                }
                return;
            }
            Event::WindowEvent { window_id, event: WindowEvent::Resized(sz), .. } if window_id == w.id() => {
                let resized = main_at_open.map(|(_, (sw, sh))| (sz.width as i64 - sw as i64).abs() > 2 || (sz.height as i64 - sh as i64).abs() > 2).unwrap_or(true);
                if pop_open && resized && pop_opened.elapsed() > std::time::Duration::from_millis(600) { if let Some((pw, _)) = &popup { pw.set_visible(false); } pop_open = false; pop_focused = false; pop_hidden = std::time::Instant::now(); let _ = ui.evaluate_script("setDots(false)"); }
                let _ = ui.set_bounds(rect(&w, 0.0, 0.0));
                for t in &tabs { let _ = t.view.set_bounds(rect(&w, 0.0, 92.0)); }
                return;
            }
            Event::UserEvent(Ev::Page(j)) => { panel_js(&tabs, &popup, &format!("onPageText({j})")); return; }
            Event::UserEvent(Ev::Open(src, u)) => { if u.starts_with("http") {
                let src_priv = tabs.iter().any(|t| t.id == src && t.private);
                let src_prof = tabs.iter().find(|t| t.id == src).map(|t| t.profile.clone()).unwrap_or_default();
                // نوافذ منبثقة/Popunder إعلانية: تُحجب بالاشتباه القوي أو قاعدة متعلّمة
                let block = { let mut st = ad.lock().unwrap();
                    if st.on && !st.white.contains(&st.page_host) {
                        let host = host_of(&u);
                        let learned = st.rules.get(&host).map(|r| r.score >= LEARN_BLOCK).unwrap_or(false);
                        let sc = ad_score(&u, &st.page_host.clone(), 16) + 2.0; // نافذة منبثقة بحد ذاتها إشارة
                        if learned || is_ad(&u) || sc >= HEUR_BLOCK { st.count += 1; if !src_priv { learn_observe(&mut st, &host, sc); } true } else { false }
                    } else { false } };
                if !block { open = Some(u); open_priv = src_priv; open_prof = src_prof; }
            } }
            Event::UserEvent(Ev::Title(id, s)) => {
                let mut url = String::new(); let mut is_priv = false;
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id) { url = t.view.url().unwrap_or_default(); is_priv = t.private || !t.profile.is_empty(); t.title = if t.home && !url.starts_with("http") { if t.private { priv_title(&lang).into() } else { home_title(&lang).into() } } else { s.clone() }; }
                if !is_priv && url.starts_with("http") && !s.trim().is_empty() {
                    if let Some(h) = history.iter_mut().find(|h| h["url"] == url.as_str()) { h["title"] = json!(s); }
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&hist_file, serde_json::to_string(&history).unwrap_or_default());
                }
            }
            Event::UserEvent(Ev::Load(id, l, u)) => {
                let mut title = String::new(); let mut is_priv = false;
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id) { t.loading = l; is_priv = t.private || !t.profile.is_empty(); if u.starts_with("http") { t.home = false; if !l && t.err_url != u { t.err_url.clear(); } } title = t.title.clone(); }
                if !is_priv && !l && u.starts_with("http") { ad.lock().unwrap().page_host = host_of(&u); save_learn(&ad, &dir, &learn_file);
                    history.retain(|h| h["url"] != u.as_str());
                    history.insert(0, json!({"title": title, "url": u, "ts": now_secs()}));
                    history.truncate(500);
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&hist_file, serde_json::to_string(&history).unwrap_or_default());
                }
            }
            Event::UserEvent(Ev::Perm(id, host, kind)) => {
                let _ = ui.evaluate_script(&format!("permShow({id},{},{})", json!(host), json!(kind)));
                return; }
            Event::UserEvent(Ev::PermSaved) => { save_perm(&perm, &dir, &perm_file);
                panel_js(&tabs, &popup, &perm_list_js(&perm)); return; }
            Event::UserEvent(Ev::Slept(id, ok)) => {
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                    if ok && id == active { wake_tab(t); } // رجع ليه قبل ما يكمل النوم
                    else if ok { t.sleeping = true; }
                    else { t.sleeping = false; t.last = std::time::Instant::now(); } // رفض WebView2 (صوت/فيديو): نعاودو بعد المدة
                }
            }
            Event::UserEvent(Ev::NavErr(id, code)) => {
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id && !t.settings) {
                    let url = t.view.url().unwrap_or_default();
                    // غير على عناوين ويب حقيقية، ومرة وحدة لكل فشل (صفحة
                    // الخطأ نفسها ما تعاودش تولّد خطأ).
                    if url.starts_with("http") && t.err_url != url {
                        t.err_url = url.clone(); t.loading = false;
                        let page = html(ERRPAGE).replace("<script>",
                            &format!("<script>window.__dark={dark};window.__lang='{lang}';window.__err={};", json!({"url": url, "code": code})));
                        let _ = t.view.load_html(&page);
                    }
                }
                return; }
            Event::UserEvent(Ev::FindRes(r)) => {
                let n: i64 = r.trim().parse().unwrap_or(0);
                let _ = ui.evaluate_script(&format!("findCount({n})"));
                return; }
            Event::UserEvent(Ev::SafeBlocked(time_up)) => {
                let _ = ui.evaluate_script(&format!("safeBlocked({time_up})")); return; }
            Event::UserEvent(Ev::Blocked) => { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) };
                panel_js(&tabs, &popup, &js); return; }
            Event::UserEvent(Ev::Shot(path, ok, copy)) => {
                let name = std::path::Path::new(&path).file_name().and_then(|v| v.to_str()).unwrap_or("").to_string();
                if ok && !copy && !path.is_empty() { last_dl = Some(std::path::PathBuf::from(&path)); }
                let _ = ui.evaluate_script(&format!("shotDone({}, {}, {})", json!(name), ok, copy));
                return;
            }
            Event::UserEvent(Ev::DlStart(name)) => { let _ = ui.evaluate_script(&format!("dlStart({})", json!(name))); return; }
            Event::UserEvent(Ev::DlDone(path, ok)) => {
                let name = std::path::Path::new(&path).file_name().and_then(|v| v.to_str()).unwrap_or("").to_string();
                if ok && !path.is_empty() { last_dl = Some(std::path::PathBuf::from(&path)); }
                let _ = ui.evaluate_script(&format!("dlDone({}, {})", json!(name), ok));
                return;
            }
            Event::UserEvent(Ev::UpdProgress(pct)) => { let _ = ui.evaluate_script(&format!("updProgress({pct})")); return; }
            Event::UserEvent(Ev::UpdDone(result)) => {
                match result {
                    Ok(exe) => match std::process::Command::new(&exe).spawn() {
                        Ok(_) => { *flow = ControlFlow::Exit; return; }
                        Err(e) => { let _ = ui.evaluate_script(&format!("updError({})", json!(format!("launch {}: {e}", exe.display())))); }
                    },
                    Err(e) => { let _ = ui.evaluate_script(&format!("updError({})", json!(e))); }
                }
                return;
            }
            Event::UserEvent(Ev::ApiDone(j)) => {
                let r: serde_json::Value = serde_json::from_str(&j).unwrap_or(json!({}));
                let provider = r.get("provider").and_then(|x| x.as_str()).unwrap_or("").to_string();
                if API_PROVS.contains(&provider.as_str()) {
                    let ok = r.get("ok").and_then(|x| x.as_bool()).unwrap_or(false);
                    api_cfg["providers"][&provider]["status"] = json!(if ok { "connected" } else { "error" });
                    api_storage = if api_persist(&api_file, &api_cfg) { "ok".into() } else { "writefail".into() };
                }
                panel_js(&tabs, &popup, &format!("{};typeof apiDone=='function'&&apiDone({})",
                    api_state_js(&api_cfg, "", "", &api_storage), r));
                return;
            }
            Event::UserEvent(Ev::Cmd(c)) => {
                let (cmd, arg) = c.split_once('|').unwrap_or((&c, ""));
                let cur = tabs.iter().position(|t| t.id == active);
                let web_idx = cur.filter(|&i| !tabs[i].settings)
                    .or_else(|| tabs.iter().position(|t| t.id == last_web && !t.settings));
                let current_url = || web_idx.and_then(|i| tabs[i].view.url().ok()).filter(|u| u.starts_with("http")).unwrap_or_default();
                let cur_priv = web_idx.map(|i| tabs[i].private || !tabs[i].profile.is_empty()).unwrap_or(false);
                let cur_prof = web_idx.map(|i| tabs[i].profile.clone()).unwrap_or_default();
                match cmd {
                    "ready" => { if startup_ms == 0 { startup_ms = boot.elapsed().as_millis() as u64; }
                        let (need, why) = match needs_install() { Some(w) => (true, w), None => (false, "") };
                        apply_color_scheme(&ui, dark);
                        let _ = ui.evaluate_script(&format!("setVersion('{VERSION}');setLang('{lang}');setThemeState({dark});setInstallState({need},'{why}')"));
                        if tabs.is_empty() {
                            if restore_on && !restore_urls.is_empty() { restoring = true; open = Some(restore_urls.remove(0)); }
                            else { open = Some(String::new()) }
                        } }
                    // Installation propre en un clic depuis archive/temp.
                    "selfinstall" => {
                        match self_install() {
                            Ok(exe) => match std::process::Command::new(&exe).spawn() {
                                Ok(_) => { *flow = ControlFlow::Exit; return; }
                                Err(e) => { let _ = ui.evaluate_script(&format!("updError({})", json!(format!("launch {}: {e}", exe.display())))); }
                            },
                            Err(e) => { let _ = ui.evaluate_script(&format!("updError({})", json!(e))); }
                        }
                    }
                    // زر تحميل التحديث: روابط releases الرسمية فقط.
                    "updates" if arg.starts_with("https://github.com/epayalgeri-code/sf-surf/releases") => open = Some(arg.into()),
                    // صفحات مفاتيح المزودين الرسمية فقط (معالج اختيار المساعد).
                    "ext" if ["https://console.anthropic.com/", "https://aistudio.google.com/", "https://platform.openai.com/"]
                        .iter().any(|h| arg.starts_with(h)) => open = Some(arg.into()),
                    "lang" if ["ar", "fr", "en", "zh", "es", "de", "tr"].contains(&arg) => {
                        lang = arg.into();
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::fs::write(&lang_file, &lang);
                        let js = format!("typeof setLang=='function'&&setLang('{lang}')");
                        let _ = ui.evaluate_script(&js);
                        if let Some((_, pv)) = &popup { let _ = pv.evaluate_script(&js); }
                        for t in tabs.iter_mut() {
                            let _ = t.view.evaluate_script(&js);
                            if t.home { t.title = home_title(&lang).into(); }
                        }
                    }
                    "updstart" => { let _ = ui.evaluate_script("checkUpdate(true)"); }
                    // Téléchargement natif : URL officielle du repo seulement.
                    "upddl" => {
                        let (size_s, url) = arg.split_once('|').unwrap_or(("0", ""));
                        let size: u64 = size_s.parse().unwrap_or(0);
                        if url.starts_with("https://github.com/epayalgeri-code/sf-surf/releases/download/")
                            && !url.contains('\'') && size > 100_000 && size < 30_000_000 {
                            let (url, dir2, p2) = (url.to_string(), dir.clone(), p.clone());
                            std::thread::spawn(move || download_and_apply(url, size, dir2, p2));
                        } else {
                            let _ = ui.evaluate_script(&format!("updError({})", json!(format!("refused update URL/size: {url} ({size})"))));
                        }
                    }
                    "updfile" => {
                        let mut it = arg.split('|');
                        let name = it.next().unwrap_or("").to_string();
                        let size: u64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                        if ["SF-Surf.exe", "WebView2Loader.dll"].contains(&name.as_str()) && size > 10_000 && size < 30_000_000 {
                            let tmpdir = dir.join("update");
                            let _ = std::fs::create_dir_all(&tmpdir);
                            let tmp = tmpdir.join(&name);
                            let _ = std::fs::write(&tmp, b"");
                            upd_files.retain(|(n, _, _)| n != &name);
                            upd_files.push((name, tmp.clone(), size));
                            upd_cur = Some(tmp);
                        } else { upd_cur = None; }
                    }
                    "updchunk" => {
                        if let Some(tmp) = &upd_cur {
                            use std::io::Write;
                            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(tmp) {
                                let _ = f.write_all(&b64decode(arg));
                            }
                        }
                    }
                    "updapply" => {
                        upd_cur = None;
                        let result = if upd_files.iter().any(|(n, _, _)| n == "SF-Surf.exe") {
                            apply_update(&upd_files)
                        } else { Err("update package incomplete: SF-Surf.exe missing".to_string()) };
                        upd_files.clear();
                        match result {
                            Ok(exe) => match std::process::Command::new(&exe).spawn() {
                                Ok(_) => { *flow = ControlFlow::Exit; return; }
                                Err(e) => { let _ = ui.evaluate_script(&format!("updError({})", json!(format!("launch {}: {e}", exe.display())))); }
                            },
                            Err(e) => { let _ = ui.evaluate_script(&format!("updError({})", json!(e))); }
                        }
                    }
                     "themetoggle" => { dark = !dark;
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::fs::write(&theme_file, if dark { "dark" } else { "light" });
                        apply_color_scheme(&ui, dark);
                        let js = format!("typeof sfSetTheme=='function'&&sfSetTheme({dark});typeof setThemeState=='function'&&setThemeState({dark},{restore_on})");
                        let _ = ui.evaluate_script(&js);
                        if let Some((_, pv)) = &popup { apply_color_scheme(pv, dark); let _ = pv.set_background_color(bg(dark)); let _ = pv.evaluate_script(&js); }
                        for t in &tabs { apply_color_scheme(&t.view, dark); let _ = t.view.evaluate_script(&js); } }
                    "themeget" => { panel_js(&tabs, &popup, &format!("setThemeState({dark},{restore_on})")); }
                    "restoretoggle" => { restore_on = !restore_on;
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::fs::write(&restore_file, if restore_on { "on" } else { "off" });
                        if !restore_on { let _ = std::fs::remove_file(&session_file); }
                        else { session_cache.clear(); save_session(&tabs, active, &dir, &session_file, true, &mut session_cache); }
                        panel_js(&tabs, &popup, &format!("setThemeState({dark},{restore_on})")); }
                    "restget" => { panel_js(&tabs, &popup, &format!("setRest({rest_mins})")); }
                    "restset" => {
                        let m: u64 = arg.parse().unwrap_or(240);
                        if [0, 1, 5, 30, 60, 120, 240, 420].contains(&m) {
                            rest_mins = m; rest_shown = false;
                            rest_since = std::time::Instant::now();
                            rest_deadline = rest_since + std::time::Duration::from_secs(m * 60);
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(&rest_file, m.to_string());
                            let _ = ui.evaluate_script("restHide()");
                            if m > 0 { *flow = ControlFlow::WaitUntil(rest_deadline); }
                        }
                        panel_js(&tabs, &popup, &format!("setRest({rest_mins})")); }
                    "restsnooze" => { rest_shown = false;
                        rest_deadline = std::time::Instant::now() + std::time::Duration::from_secs(30 * 60);
                        if rest_mins > 0 { *flow = ControlFlow::WaitUntil(rest_deadline); } }
                    "restdismiss" => { rest_shown = false;
                        rest_since = std::time::Instant::now();
                        rest_deadline = rest_since + std::time::Duration::from_secs(rest_mins * 60);
                        if rest_mins > 0 { *flow = ControlFlow::WaitUntil(rest_deadline); } }
                    "liteget" => { let blocked = ad.lock().unwrap().count;
                        panel_js(&tabs, &popup, &lite_js(&tabs, sleep_mins, startup_ms, blocked)); }
                    "sleepset" => {
                        let m: u64 = arg.parse().unwrap_or(15);
                        if [0, 5, 15, 30, 60].contains(&m) {
                            sleep_mins = m;
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(&sleep_file, m.to_string());
                            if m == 0 { for t in tabs.iter_mut() { wake_tab(t); } }
                        }
                        let blocked = ad.lock().unwrap().count;
                        panel_js(&tabs, &popup, &lite_js(&tabs, sleep_mins, startup_ms, blocked)); }
                    "sleepnow" => {
                        for t in tabs.iter_mut() { if sleep_eligible(t, active) { sleep_tab(t, &p); } }
                        let blocked = ad.lock().unwrap().count;
                        panel_js(&tabs, &popup, &lite_js(&tabs, sleep_mins, startup_ms, blocked)); }
                    "favget" => { panel_js(&tabs, &popup, &format!("setFavs({})", json!(favorites))); }
                    "favtoggle" => { let url = current_url();
                        // المفضلة موجودة من 0.1.15؛ 0.1.35 يخليها باينة:
                        // Ctrl+D + نجمة معمّرة + رسالة، والخاص/بروفايل آخر
                        // ما يحفظش (بلا تسرب) مع شرح واضح.
                        if cur_priv {
                            let _ = ui.evaluate_script("favMsg('bmPrivate')");
                        } else if !url.starts_with("http") {
                            let _ = ui.evaluate_script("favMsg('bmNoPage')");
                        } else {
                            let added = !favorites.iter().any(|f| f["url"] == url.as_str());
                            if added {
                                let title = web_idx.map(|i| tabs[i].title.clone()).unwrap_or_else(|| url.clone());
                                favorites.insert(0, json!({"title": title, "url": url, "ts": now_secs()}));
                                favorites.truncate(200);
                            } else {
                                favorites.retain(|f| f["url"] != url.as_str());
                            }
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(&fav_file, serde_json::to_string(&favorites).unwrap_or_default());
                            panel_js(&tabs, &popup, &format!("setFavs({})", json!(favorites)));
                            let _ = ui.evaluate_script(if added { "favMsg('bmAdded')" } else { "favMsg('bmRemoved')" });
                        } }
                    "favdel" => { favorites.retain(|f| f["url"] != arg);
                        let _ = std::fs::write(&fav_file, serde_json::to_string(&favorites).unwrap_or_default());
                        panel_js(&tabs, &popup, &format!("setFavs({})", json!(favorites))); }
                    "favclear" => { favorites.clear(); let _ = std::fs::write(&fav_file, "[]");
                        panel_js(&tabs, &popup, "setFavs([])"); }
                    "favopen" if arg.starts_with("http") => open = Some(arg.into()),
                    "adget" => { { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) }; panel_js(&tabs, &popup, &js); } }
                    "ckget" => { let js = { let st = ad.lock().unwrap(); ck_state_js(&st) }; panel_js(&tabs, &popup, &js); }
                    "guardget" => { let on = ad.lock().unwrap().guard; panel_js(&tabs, &popup, &format!("setGuard({on})")); }
                    "guardtoggle" => { { let mut st = ad.lock().unwrap(); st.guard = !st.guard; }
                        { let on = ad.lock().unwrap().guard;
                          let _ = std::fs::create_dir_all(&dir);
                          let _ = std::fs::write(&guard_file, if on { "on" } else { "off" });
                          let js = format!("window.__guardOn={on}");
                          for t in &tabs { let _ = t.view.evaluate_script(&js); }
                          panel_js(&tabs, &popup, &format!("setGuard({on})")); } }
                    "cktoggle3p" => { { let mut st = ad.lock().unwrap(); st.ck_block = !st.ck_block; }
                        save_ck(&ad, &dir, &ck_file);
                        let js = { let st = ad.lock().unwrap(); ck_state_js(&st) }; panel_js(&tabs, &popup, &js); }
                    "cktoggleclose" => { { let mut st = ad.lock().unwrap(); st.ck_clear_close = !st.ck_clear_close; }
                        save_ck(&ad, &dir, &ck_file);
                        let js = { let st = ad.lock().unwrap(); ck_state_js(&st) }; panel_js(&tabs, &popup, &js); }
                    "ckclear" => { let ok = clear_cookies(&ui);
                        let js = { let st = ad.lock().unwrap(); ck_state_js(&st) };
                        panel_js(&tabs, &popup, &format!("{js};ckCleared({ok})")); }
                    "ckwhite" => { let host = host_of(&current_url());
                        if !cur_priv && !host.is_empty() { { let mut st = ad.lock().unwrap();
                            if !st.ck_white.remove(&host) { st.ck_white.insert(host); } }
                            save_ck(&ad, &dir, &ck_file); }
                        let js = { let st = ad.lock().unwrap(); ck_state_js(&st) }; panel_js(&tabs, &popup, &js); }
                    "adtoggle" => { { let mut st = ad.lock().unwrap(); st.on = !st.on; } save_ad(&ad, &dir, &ad_file);
                        let js = { let on = ad.lock().unwrap().on; format!("window.__adOn={on}") };
                        for t in &tabs { let _ = t.view.evaluate_script(&js); }
                        { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) }; panel_js(&tabs, &popup, &js); } }
                    "adyt" => { { let mut st = ad.lock().unwrap(); st.yt = !st.yt; }
                        { let yt = ad.lock().unwrap().yt;
                          let _ = std::fs::create_dir_all(&dir);
                          let _ = std::fs::write(&yt_file, if yt { "on" } else { "off" });
                          let js = format!("window.__ytOn={yt}");
                          for t in &tabs { let _ = t.view.evaluate_script(&js); } }
                        { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) }; panel_js(&tabs, &popup, &js); } }
                    "adwhite" => { let host = host_of(&current_url());
                        if !cur_priv && !host.is_empty() { ad.lock().unwrap().white.insert(host); save_ad(&ad, &dir, &ad_file);
                            let js = { let wh: Vec<String> = ad.lock().unwrap().white.iter().cloned().collect(); format!("window.__adWhite={}", json!(wh)) };
                            for t in &tabs { let _ = t.view.evaluate_script(&js); } }
                        { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) }; panel_js(&tabs, &popup, &js); } }
                    "adlearntoggle" => { { let mut st = ad.lock().unwrap(); st.learn = !st.learn; }
                        save_learn(&ad, &dir, &learn_file);
                        { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) }; panel_js(&tabs, &popup, &js); } }
                    "adreset" => { { let mut st = ad.lock().unwrap(); st.rules.clear(); st.learned_blocked = 0; }
                        save_learn(&ad, &dir, &learn_file);
                        { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) }; panel_js(&tabs, &popup, &js); } }
                    // «هذا إعلان»: نفحص الصفحة الحالية، نخفي العناصر الإعلانية
                    // ونتعلّم نطاقاتها. القبول فقط خلال 10 ثوانٍ من طلب المستخدم.
                    "adreport" => { ad.lock().unwrap().pending_report = now_secs();
                        if let Some(i) = web_idx { let _ = tabs[i].view.evaluate_script(REPORT_SCRIPT); } }
                    "adlearn" => {
                        let valid = !cur_priv && { let mut st = ad.lock().unwrap();
                            let ok = st.pending_report > 0 && now_secs().saturating_sub(st.pending_report) <= 10;
                            if ok { st.pending_report = 0; } ok };
                        if valid {
                            let hosts: Vec<String> = serde_json::from_str(arg).unwrap_or_default();
                            let page = host_of(&current_url());
                            let mut added = 0usize;
                            { let mut st = ad.lock().unwrap();
                              for h in hosts.into_iter().take(50) {
                                  let h = h.to_lowercase();
                                  if h.is_empty() || h == page || h.len() > 120 || !h.contains('.')
                                      || !h.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') { continue; }
                                  let r = st.rules.entry(h).or_insert(Rule { score: 0.0, hits: 0, last: now_secs(), reported: false });
                                  r.score = r.score.max(10.0); r.hits += 1; r.last = now_secs(); r.reported = true; added += 1;
                              } }
                            save_learn(&ad, &dir, &learn_file);
                            { let js = { let st = ad.lock().unwrap(); ad_stats_js(&st) };
                                panel_js(&tabs, &popup, &format!("{js};adReported({added})")); }
                        } }
                    "permanswer" => {
                        let mut it = arg.split('|');
                        let id: u64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                        let ans = it.next().unwrap_or("deny");
                        let pp = { let mut st = perm.lock().unwrap(); st.pending.remove(&id) };
                        if let Some(pp) = pp {
                            let allow = ans == "once" || ans == "always";
                            if !pp.private && (ans == "always" || ans == "deny") {
                                perm.lock().unwrap().rules.insert((pp.host.clone(), pp.kind.clone()), allow);
                                save_perm(&perm, &dir, &perm_file);
                                panel_js(&tabs, &popup, &perm_list_js(&perm));
                            }
                            perm_apply(&pp.args, allow);
                            unsafe { let _ = pp.deferral.Complete(); }
                        }
                        perm_finish(&perm, &ui);
                    }
                    "vpnget" => { panel_js(&tabs, &popup, &vpn_js(&saved_vpn, &active_vpn, false)); }
                    "vpnset" => {
                        let f: Vec<&str> = arg.split('|').collect();
                        let cfg = if f.len() == 3 { valid_vpn(f[0], f[1], f[2]) } else { None };
                        let err = cfg.is_none();
                        if let Some((s, h, po)) = &cfg {
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(&vpn_file, format!("{s}|{h}|{po}"));
                            saved_vpn = cfg.clone();
                        }
                        panel_js(&tabs, &popup, &vpn_js(&saved_vpn, &active_vpn, err)); }
                    "vpnoff" => { saved_vpn = None;
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::fs::write(&vpn_file, "off");
                        panel_js(&tabs, &popup, &vpn_js(&saved_vpn, &active_vpn, false)); }
                    "permget" => { panel_js(&tabs, &popup, &perm_list_js(&perm)); }
                    "permset" => {
                        let f: Vec<&str> = arg.split('|').collect();
                        if f.len() == 3 && PERM_KINDS.contains(&f[1])
                            && !f[0].is_empty() && f[0].len() <= 120
                            && f[0].chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
                            { let mut st = perm.lock().unwrap();
                              match f[2] { "allow" => { st.rules.insert((f[0].into(), f[1].into()), true); }
                                           "deny" => { st.rules.insert((f[0].into(), f[1].into()), false); }
                                           "del" => { st.rules.remove(&(f[0].to_string(), f[1].to_string())); }
                                           _ => {} } }
                            save_perm(&perm, &dir, &perm_file);
                        }
                        panel_js(&tabs, &popup, &perm_list_js(&perm));
                    }
                    "permclear" => { perm.lock().unwrap().rules.clear();
                        save_perm(&perm, &dir, &perm_file);
                        panel_js(&tabs, &popup, &perm_list_js(&perm)); }
                    "histget" => { panel_js(&tabs, &popup, &format!("setHistory({})", json!(history))); }
                    "histdel" => { let ts: u64 = arg.parse().unwrap_or(0); history.retain(|h| h["ts"].as_u64() != Some(ts));
                        let _ = std::fs::write(&hist_file, serde_json::to_string(&history).unwrap_or_default()); }
                    "histclear" => { history.clear(); let _ = std::fs::write(&hist_file, "[]"); }
                    "histopen" if arg.starts_with("http") => open = Some(arg.into()),
                    "dlfolder" => { let _ = std::process::Command::new("explorer.exe").arg(downloads_dir()).spawn(); }
                    "dlshow" => { match &last_dl { Some(f) if f.exists() => { let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{}", f.display())).spawn(); }
                        _ => { let _ = std::process::Command::new("explorer.exe").arg(downloads_dir()).spawn(); } } }
                    "dlfile" => { if let Some(f) = &last_dl { if f.exists() { let _ = std::process::Command::new("explorer.exe").arg(f).spawn(); } } }
                    // 0.1.48: Ctrl+H / Ctrl+J يفتحو لوحات موجودة أصلاً.
                    "openhist" | "opendl" => {
                        let panel = if cmd == "openhist" { "hist" } else { "dl" };
                        if let Some(t) = tabs.iter_mut().find(|t| t.settings) {
                            t.panel = panel.into(); active = t.id;
                            let _ = t.view.evaluate_script(&format!("show('{panel}')"));
                        } else { open = Some(format!("sf://settings/{panel}")); }
                    }
                    // صفحة إعدادات كاملة في تبويب (كيما chrome://settings)، ماشي لوحة جانبية.
                    "settings" if PANELS.contains(&arg) => {
                        if let Some(t) = tabs.iter_mut().find(|t| t.settings) {
                            t.panel = arg.into(); active = t.id;
                            let _ = t.view.evaluate_script(&format!("show('{arg}')"));
                        } else { open = Some(format!("sf://settings/{arg}")); }
                    }
                    "settingspanel" if PANELS.contains(&arg) => {
                        if let Some(t) = tabs.iter_mut().find(|t| t.settings) { t.panel = arg.into(); }
                    }
                    "go" if settings_panel(arg).is_some() => {
                        let panel = settings_panel(arg).unwrap().to_string();
                        if let Some(t) = tabs.iter_mut().find(|t| t.settings) {
                            t.panel = panel.clone(); active = t.id;
                            let _ = t.view.evaluate_script(&format!("show('{panel}')"));
                        } else { open = Some(arg.into()); }
                    }
                    "extget" => { let ext = ad.lock().unwrap().ext.clone();
                        panel_js(&tabs, &popup, &format!("setExt({})", json!(ext))); }
                    "exttoggle" => { if EXT_IDS.contains(&arg) {
                            let (ext, on) = { let mut st = ad.lock().unwrap();
                                if let Some(i) = st.ext.iter().position(|e| e == arg) { st.ext.remove(i); }
                                else { st.ext.push(arg.into()); }
                                (st.ext.clone(), st.ext.iter().any(|e| e == arg)) };
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(dir.join("ext.txt"), ext.join("\n"));
                            for t in &tabs { if !t.settings { let _ = t.view.evaluate_script(&format!("window.__extSet&&__extSet({},{on})", json!(arg))); } }
                            panel_js(&tabs, &popup, &format!("setExt({})", json!(ext)));
                        } }
                    "apiget" => { panel_js(&tabs, &popup, &api_state_js(&api_cfg, "", "", &api_storage)); }
                    "apisave" => { match api_apply_save(&mut api_cfg, arg) {
                        Ok(provider) => { let ok = api_persist(&api_file, &api_cfg);
                            api_storage = if ok { "ok".into() } else { "writefail".into() };
                            panel_js(&tabs, &popup, &api_state_js(&api_cfg, if ok { "saved" } else { "savefail" }, &provider, &api_storage)); }
                        Err(e) => { panel_js(&tabs, &popup, &api_state_js(&api_cfg, &e, "", &api_storage)); } } }
                    "apidel" if API_PROVS.contains(&arg) => {
                        api_cfg["providers"][arg] = json!({"key": "", "model": "", "base": "", "status": "untested"});
                        let ok = api_persist(&api_file, &api_cfg);
                        api_storage = if ok { "ok".into() } else { "writefail".into() };
                        panel_js(&tabs, &popup, &api_state_js(&api_cfg, if ok { "deleted" } else { "savefail" }, arg, &api_storage)); }
                    "apitest" => { match api_apply_save(&mut api_cfg, arg) {
                        Ok(provider) => { let ok = api_persist(&api_file, &api_cfg);
                            api_storage = if ok { "ok".into() } else { "writefail".into() };
                            panel_js(&tabs, &popup, &api_state_js(&api_cfg, if ok { "" } else { "savefail" }, &provider, &api_storage));
                            let prompt: String = serde_json::from_str::<serde_json::Value>(arg).ok()
                                .and_then(|v| v.get("prompt").and_then(|x| x.as_str()).map(|x| x.chars().take(200).collect()))
                                .unwrap_or_else(|| "Say OK".into());
                            api_spawn(&p, api_cfg.clone(), provider, 0, true,
                                json!([{"role": "user", "content": prompt}])); }
                        Err(e) => { panel_js(&tabs, &popup, &format!("{};typeof apiDone=='function'&&apiDone({})",
                            api_state_js(&api_cfg, &e, "", &api_storage), json!({"id": 0, "test": true, "provider": api_cfg["active"], "ok": false, "error": "nokey"}))); } } }
                    "apichat" => { let v: serde_json::Value = serde_json::from_str(arg).unwrap_or(json!({}));
                        let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
                        let provider = api_cfg.get("active").and_then(|x| x.as_str()).unwrap_or("anthropic").to_string();
                        api_spawn(&p, api_cfg.clone(), provider, id, false,
                            v.get("messages").cloned().unwrap_or(json!([]))); }
                    "safeget" => { let js = { let st = safe.lock().unwrap(); safe_js(&st) };
                        panel_js(&tabs, &popup, &js); }
                    "safeset" => { // safeset|pin|mins|allowlist
                        let mut it = arg.splitn(3, '|');
                        let pin = it.next().unwrap_or("").trim().to_string();
                        let mins: u64 = it.next().unwrap_or("0").trim().parse().unwrap_or(0);
                        let allow: Vec<String> = it.next().unwrap_or("").split(',')
                            .map(|s| host_of(&format!("https://{}", s.trim()))).filter(|s| s.contains('.')).take(50).collect();
                        let mut st = safe.lock().unwrap();
                        if pin.len() < 4 || pin.len() > 12 || !pin.chars().all(|c| c.is_ascii_digit()) {
                            panel_js(&tabs, &popup, "safeMsg('safeBadPin')");
                        } else if st.on && pin_hash(&st.salt, &pin) != st.pin_hash {
                            panel_js(&tabs, &popup, "safeMsg('safeBadPin')");
                        } else {
                            if !st.on { st.salt = format!("{:x}", now_secs() ^ (std::process::id() as u64) << 17);
                                st.pin_hash = pin_hash(&st.salt, &pin); }
                            st.on = true; st.mins = mins.min(24 * 60); st.allow = allow;
                            st.deadline = if st.mins > 0 { now_secs() + st.mins * 60 } else { 0 };
                            safe_save(&st, &safe_file);
                            let js = safe_js(&st);
                            panel_js(&tabs, &popup, &format!("{js};safeMsg('safeSaved')"));
                        } }
                    "safeoff" => { let pin = arg.trim();
                        let mut st = safe.lock().unwrap();
                        if st.on && pin_hash(&st.salt, pin) != st.pin_hash {
                            panel_js(&tabs, &popup, "safeMsg('safeBadPin')");
                        } else { st.on = false; st.deadline = 0; safe_save(&st, &safe_file);
                            let js = safe_js(&st);
                            panel_js(&tabs, &popup, &format!("{js};safeMsg('safeSaved')")); } }
                    "profget" => { panel_js(&tabs, &popup, &prof_js(&profiles, &cur_prof)); }
                    "profnew" => { let name: String = arg.trim().replace('|', " ").chars().take(32).collect::<String>().trim().to_string();
                        if !name.is_empty() && profiles.len() < 12 {
                            let id = prof_slug(&name, &profiles);
                            profiles.push((id.clone(), name));
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(&prof_file, profiles.iter().map(|(i, n)| format!("{i}|{n}")).collect::<Vec<_>>().join("\n"));
                            open = Some(String::new()); open_prof = id;
                        }
                        panel_js(&tabs, &popup, &prof_js(&profiles, &cur_prof)); }
                    "profopen" => { if profiles.iter().any(|(i, _)| i == arg) {
                            open = Some(String::new()); open_prof = arg.into();
                        } }
                    "profdel" => { profiles.retain(|(i, _)| i != arg);
                        let _ = std::fs::write(&prof_file, profiles.iter().map(|(i, n)| format!("{i}|{n}")).collect::<Vec<_>>().join("\n"));
                        panel_js(&tabs, &popup, &prof_js(&profiles, &cur_prof)); }
                    "new" => { open = Some(String::new()); open_prof = cur_prof.clone(); }
                    "newpriv" => { open = Some(String::new()); open_priv = true; }
                    "dup" => { open = Some(current_url()); open_priv = web_idx.map(|i| tabs[i].private).unwrap_or(false); open_prof = cur_prof.clone(); }
                    "reopen" => open = closed.pop(),
                    "menu" => {
                        if last_menu.elapsed() <= std::time::Duration::from_millis(300) {
                            // Même clic traité deux fois : ignorer.
                        } else if pop_open {
                            if let Some((pw, _)) = &popup { pw.set_visible(false); }
                            pop_open = false; pop_focused = false; pop_hidden = std::time::Instant::now(); last_menu = std::time::Instant::now();
                            let _ = ui.evaluate_script("setDots(false)");
                        } else if pop_hidden.elapsed() > std::time::Duration::from_millis(300) {
                            let mut it = arg.split('|');
                            let gx: f64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(8.0);
                            let gy: f64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(92.0);
                            if popup.is_none() {
                                // إصلاح 0.1.36: نافذة شفافة + WebView2 شفاف يقدر يترسم أسود
                                // في ويندوز (فؤاد: المتصفح بالأسود كي راح للمساعد، وتكرر).
                                // القائمة ولات معتمة بخلفية صريحة حسب الوضع.
                                let pw = WindowBuilder::new().with_title("SF Surf").with_decorations(false)
                                    .with_always_on_top(true).with_skip_taskbar(true)
                                    .with_inner_size(LogicalSize::new(320.0, 640.0)).build(target).ok();
                                if let Some(pw) = pw {
                                    let a = p.clone();
                                    let mut pop_builder = WebViewBuilder::new_with_web_context(&mut ctx).with_background_color(bg(dark))
                                        .with_html(html(include_str!("popup.html")))
                                        .with_ipc_handler(move |r| { let _ = a.send_event(Ev::Cmd(r.body().clone())); });
                                    if let Some(px) = vpn_proxy(&active_vpn) { pop_builder = pop_builder.with_proxy_config(px); }
                                    if let Ok(pv) = pop_builder.build(&pw) { popup = Some((pw, pv)); }
                                }
                            }
                            if let Some((pw, pv)) = &popup {
                                // موضع مضغوط داخل النافذة: القائمة تبان كاملة، ما تتقطعش.
                                pw.set_inner_size(LogicalSize::new(320.0, 640.0));
                                let scale = w.scale_factor();
                                if let Ok(pos) = w.inner_position() {
                                    let (ww, wh) = (w.inner_size().width as i32, w.inner_size().height as i32);
                                    let (mw, mh) = ((320.0 * scale) as i32, (640.0 * scale) as i32);
                                    let max_x = pos.x + ww - mw - 8;
                                    let x = (pos.x + ((gx - 10.0) * scale) as i32).clamp(pos.x + 4, max_x.max(pos.x + 4));
                                    let max_y = pos.y + wh - mh - 8;
                                    let y = (pos.y + ((gy + 2.0) * scale) as i32).clamp(pos.y + 4, max_y.max(pos.y + 4));
                                    pw.set_outer_position(PhysicalPosition::new(x, y));
                                }
                                main_at_open = w.inner_position().ok().map(|pos| ((pos.x, pos.y), (w.inner_size().width, w.inner_size().height)));
                                apply_color_scheme(pv, dark); let _ = pv.set_background_color(bg(dark));
                                pw.set_visible(true); pw.set_focus(); let _ = pv.focus();
                                let _ = pv.evaluate_script(&format!("setVersion('{VERSION}');setLang('{lang}');setThemeState({dark});setTabs({});showMenu()", tabs.len()));
                                pop_open = true; pop_focused = false; pop_opened = std::time::Instant::now(); last_menu = std::time::Instant::now();
                                let _ = ui.evaluate_script("setDots(true)");
                            }
                        }
                    }
                    "popready" => {
                        if pop_open { if let Some((pw, pv)) = &popup {
                            apply_color_scheme(pv, dark); let _ = pv.set_background_color(bg(dark));
                            pw.set_visible(true);
                            let _ = pv.evaluate_script(&format!("setVersion('{VERSION}');setLang('{lang}');setThemeState({dark});setTabs({});showMenu()", tabs.len()));
                        } }
                    }
                    "popclose" => {
                        if pop_open {
                            if let Some((pw, _)) = &popup { pw.set_visible(false); }
                            pop_open = false; pop_focused = false; pop_hidden = std::time::Instant::now();
                            let _ = ui.evaluate_script("setDots(false)");
                        }
                    }
                    "popsize" => {
                        let mut it = arg.split('|');
                        let pw_: f64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(320.0);
                        let ph: f64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(436.0);
                        if let Some((pw, _)) = &popup {
                            let (nw, nh) = (pw_.clamp(200.0, 900.0), ph.clamp(200.0, 900.0));
                            pw.set_inner_size(LogicalSize::new(nw, nh));
                            // بعد تغيير الحجم (لوحات عريضة): نعاودو نضغطو الموضع داخل النافذة.
                            let scale = w.scale_factor();
                            if let (Ok(pos), Ok(cur)) = (w.inner_position(), pw.outer_position()) {
                                let (ww, wh) = (w.inner_size().width as i32, w.inner_size().height as i32);
                                let max_x = pos.x + ww - (nw * scale) as i32 - 8;
                                let max_y = pos.y + wh - (nh * scale) as i32 - 8;
                                let x = cur.x.clamp(pos.x + 4, max_x.max(pos.x + 4));
                                let y = cur.y.clamp(pos.y + 4, max_y.max(pos.y + 4));
                                pw.set_outer_position(PhysicalPosition::new(x, y));
                            }
                        }
                    }
                    "pagetext" => { if let Some(i) = web_idx { let p2 = p.clone();
                        let _ = tabs[i].view.evaluate_script_with_callback(
                            "({title:document.title,sel:String(getSelection()||''),text:(document.body?document.body.innerText:'').slice(0,9000)})",
                            move |r| { let _ = p2.send_event(Ev::Page(r)); }); } }
                    "translate" if !arg.trim().is_empty() => {
                        let q: String = arg.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                        open = Some(format!("https://translate.google.com/?sl=auto&tl=ar&op=translate&text={q}")); open_priv = web_idx.map(|i| tabs[i].private).unwrap_or(false); open_prof = cur_prof.clone(); }
                    "trcollect" => { if let Some(i) = web_idx { let p2 = p.clone();
                        let js = if arg == "video" { TR_VIDEO_JS } else { TR_PAGE_JS };
                        let _ = tabs[i].view.evaluate_script_with_callback(js,
                            move |r| { let _ = p2.send_event(Ev::Page(r)); }); }
                        else { panel_js(&tabs, &popup, "onPageText({kind:'none',segs:[]})"); } }
                    "trapply" => { if let Some(i) = web_idx {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(arg) {
                            if v.is_array() { let _ = tabs[i].view.evaluate_script(
                                &format!("window.__sfTrApply&&__sfTrApply({v})")); } } } }
                    "trvidapply" => { if let Some(i) = web_idx {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(arg) {
                            let segs = v.get("segs").cloned().unwrap_or(json!([]));
                            let speak = v.get("speak").and_then(|x| x.as_bool()).unwrap_or(false);
                            let lang = v.get("lang").and_then(|x| x.as_str()).unwrap_or("ar").to_string();
                            if segs.is_array() { let _ = tabs[i].view.evaluate_script(
                                &format!("window.__sfTrVidApply&&__sfTrVidApply({segs},{speak},{})", json!(lang))); } } } }
                    "trlive" => { if let Some(i) = web_idx {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(arg) {
                            let lang = v.get("lang").and_then(|x| x.as_str()).unwrap_or("ar");
                            let lang = if ["ar","fr","en","zh-CN","es","de","tr"].contains(&lang) { lang } else { "ar" };
                            let speak = v.get("speak").and_then(|x| x.as_bool()).unwrap_or(false);
                            let _ = tabs[i].view.evaluate_script(&tr_live_js(lang, speak)); } } }
                    "trrestore" => { if let Some(i) = web_idx {
                        let _ = tabs[i].view.evaluate_script(
                            "try{window.__sfTrRestore&&__sfTrRestore()}catch(e){}try{window.__sfTrVidStop&&__sfTrVidStop()}catch(e){}try{window.__sfTrLiveStop&&__sfTrLiveStop()}catch(e){}"); } }
                    "trgoogle" if !arg.trim().is_empty() => {
                        let (tl, text) = arg.split_once('|').unwrap_or(("ar", arg));
                        let tl = if ["ar","fr","en","zh-CN","es","de","tr"].contains(&tl) { tl } else { "ar" };
                        let q: String = text.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                        open = Some(format!("https://translate.google.com/?sl=auto&tl={tl}&op=translate&text={q}"));
                        open_priv = web_idx.map(|i| tabs[i].private).unwrap_or(false); open_prof = cur_prof.clone(); }
                    "findopen" => { let _ = ui.focus(); let _ = ui.evaluate_script("findOpen()"); }
                    "find" | "findnext" | "findprev" => {
                        if let Some(i) = web_idx { let p2 = p.clone();
                            let dir = if cmd == "findnext" { 1 } else if cmd == "findprev" { -1 } else { 0 };
                            let _ = tabs[i].view.evaluate_script_with_callback(&find_js(arg, dir),
                                move |r| { let _ = p2.send_event(Ev::FindRes(r)); }); } }
                    "findclear" => { if let Some(i) = web_idx {
                        let _ = tabs[i].view.evaluate_script("try{getSelection().removeAllRanges()}catch(e){}"); } }
                    "zoomin" | "zoomout" | "zoomreset" => {
                        if let Some(i) = cur.filter(|&i| !tabs[i].settings) {
                            let steps = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0];
                            let z = tabs[i].zoom;
                            tabs[i].zoom = if cmd == "zoomreset" { 1.0 }
                                else if cmd == "zoomin" { steps.iter().cloned().find(|s| *s > z + 0.001).unwrap_or(5.0) }
                                else { steps.iter().cloned().rev().find(|s| *s < z - 0.001).unwrap_or(0.25) };
                            let _ = tabs[i].view.zoom(tabs[i].zoom);
                            let pct = (tabs[i].zoom * 100.0).round() as i64;
                            let _ = ui.evaluate_script(&format!("setZoom({pct})"));
                            if let Some((_, pv)) = &popup { let _ = pv.evaluate_script(&format!("setZoom({pct})")); }
                        } }
                    "errretry" => { if let Some(i) = cur {
                        let u = tabs[i].err_url.clone();
                        if u.starts_with("http") { tabs[i].err_url.clear(); let _ = tabs[i].view.load_url(&u); } } }
                    "errhome" => { if let Some(i) = cur {
                        tabs[i].err_url.clear(); tabs[i].home = true;
                        let _ = tabs[i].view.load_html(&html(HOME)); } }
                    "pip" => { if let Some(i) = web_idx { let _ = tabs[i].view.evaluate_script(PIP); } }
                    "shot" | "shotcopy" => { if let Some(i) = web_idx { wake_tab(&mut tabs[i]); let _ = tabs[i].view.set_visible(true); let _ = tabs[i].view.focus(); capture_shot(&tabs[i].view, &p, cmd == "shotcopy"); } else { let _ = p.send_event(Ev::Shot(String::new(), false, cmd == "shotcopy")); } }
                    // Raccourcis page d'accueil/assistant uniquement : hôtes connus.
                    "open" if ["https://www.google.com", "https://www.youtube.com", "https://www.bing.com",
                               "https://ar.wikipedia.org", "https://www.wikipedia.org", "https://ornbuzz.com",
                               "https://www.facebook.com", "https://github.com", "https://buy.stripe.com/7sY14pfrBbzf70A2ALgnK00", "https://protonvpn.com"]
                              .iter().any(|h| arg == *h || arg.starts_with(&format!("{h}/"))) => { open = Some(arg.into()); open_priv = web_idx.map(|i| tabs[i].private).unwrap_or(false); open_prof = cur_prof.clone(); }
                    "search" if !arg.trim().is_empty() => { open = Some(address(arg)); open_priv = web_idx.map(|i| tabs[i].private).unwrap_or(false); open_prof = cur_prof.clone(); }
                    "focus" => { let _ = ui.focus(); let _ = ui.evaluate_script("u.select()"); }
                    // 0.1.45: تنقّل بين التبويبات بالكيبورد، يدور في الطرفين.
                    "nexttab" | "prevtab" => { if tabs.len() > 1 { if let Some(i) = cur {
                        let n = tabs.len();
                        let j = if cmd == "nexttab" { (i + 1) % n } else { (i + n - 1) % n };
                        active = tabs[j].id; wake_tab(&mut tabs[j]);
                        if !tabs[j].settings { last_web = active; } } } }
                    "selnum" => { let d: usize = arg.trim().parse().unwrap_or(0);
                        let j = if d == 9 { tabs.len().checked_sub(1) } else if (1..=8).contains(&d) && d <= tabs.len() { Some(d - 1) } else { None };
                        if let Some(j) = j { active = tabs[j].id; wake_tab(&mut tabs[j]);
                            if !tabs[j].settings { last_web = active; } } }
                    "sel" => { active = arg.parse().unwrap_or(active);
                        if let Some(t) = tabs.iter_mut().find(|t| t.id == active) { wake_tab(t); }
                        if tabs.iter().any(|t| t.id == active && !t.settings) { last_web = active; } }
                    "close" | "x" => {
                        let id = arg.parse().unwrap_or(active);
                        if let Some(i) = tabs.iter().position(|t| t.id == id) {
                            let t = tabs.remove(i);
                            if !t.private && t.profile.is_empty() { if let Ok(u) = t.view.url() { if u.starts_with("http") { closed.push(u) } } }
                            if id == active { match tabs.get(i).or_else(|| tabs.last()) { Some(n) => active = n.id, None => open = Some(String::new()) } }
                        }
                    }
                    _ => if let Some(i) = cur {
                        let v = &tabs[i].view;
                        let _ = match cmd {
                            "go" if !arg.trim().is_empty() => v.load_url(&address(arg)),
                            "back" => v.evaluate_script("history.back()"),
                            "fwd" => v.evaluate_script("history.forward()"),
                            "reload" => v.reload(),
                            "stop" => v.evaluate_script("window.stop()"),
                            _ => Ok(()),
                        };
                    }
                }
            }
            _ => return,
        }
        if let Some(u) = open {
            let mut opens = vec![u];
            if restoring { opens.extend(restore_urls.drain(..)); }
            let first_new = tabs.len();
            for u in opens { if let Some(t) = tab(&w, &mut ctx, &p, next, &u, 92.0, &lang, ad.clone(), dark, perm.clone(), &active_vpn, open_priv && !restoring, if restoring { "" } else { &open_prof }, safe.clone()) {
                if !t.settings { last_web = next; } tabs.push(t); active = next; next += 1; } }
            if restoring { restoring = false;
                if let Some(t) = tabs.get(first_new + restore_active).or_else(|| tabs.last()) { active = t.id; last_web = active; } }
        }
        let bounds_now = { let sz = w.inner_size(); (sz.width, sz.height) };
        let bounds_changed = bounds_now != last_bounds; last_bounds = bounds_now;
        for t in tabs.iter_mut() { if bounds_changed { let _ = t.view.set_bounds(rect(&w, 0.0, 92.0)); }
            let want = t.id == active;
            if want != t.shown { let _ = t.view.set_visible(want); t.shown = want; }
            let low = t.id != active && !t.settings;
            if low != t.mem_low { set_mem_low(&t.view, low); t.mem_low = low; } }
        let url = match tabs.iter().find(|t| t.id == active) {
            Some(t) if t.settings => format!("sf://settings/{}", t.panel),
            Some(t) => t.view.url().ok().filter(|u| u.starts_with("http")).unwrap_or_default(),
            None => String::new() };
        let act_priv = tabs.iter().any(|t| t.id == active && t.private);
        let is_fav = !act_priv && favorites.iter().any(|f| f["url"] == url.as_str());
        save_session(&tabs, active, &dir, &session_file, restore_on, &mut session_cache);
        let zpct = tabs.iter().find(|t| t.id == active).map(|t| (t.zoom * 100.0).round() as i64).unwrap_or(100);
        let state = json!({"active": active, "url": url, "fav": is_fav, "zoom": zpct, "tabs": tabs.iter().map(|t| json!({"id": t.id, "title": t.title, "loading": t.loading, "sleeping": t.sleeping, "private": t.private, "profile": profiles.iter().find(|(i,_)| i==&t.profile).map(|(_,n)| n.clone()).unwrap_or_default()})).collect::<Vec<_>>()});
        let render_js = format!("render({state});setZoom({zpct})");
        if render_js != last_render { last_render = render_js.clone();
            let _ = ui.evaluate_script(&render_js);
            panel_js(&tabs, &popup, &format!("setTabs({});typeof setZoom=='function'&&setZoom({zpct})", tabs.len())); }
    });
}
