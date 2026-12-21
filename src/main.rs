#![windows_subsystem = "windows"]
use serde_json::json;
use tao::{dpi::{LogicalPosition, LogicalSize, PhysicalPosition}, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy}, platform::windows::WindowBuilderExtWindows, window::{Window, WindowBuilder}};
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const VERSION: &str = env!("CARGO_PKG_VERSION");
enum Ev { Cmd(String), Open(String), Title(u32, String), Load(u32, bool), Page(String) }
struct Tab { id: u32, view: WebView, title: String, loading: bool }

const HOME: &str = r#"<!doctype html><meta charset=utf-8><title>الصفحة الرئيسية — SF Surf</title><style>
body{margin:0;font-family:"Segoe UI",Tahoma,sans-serif;direction:rtl;text-align:center;color:#10231a;background:linear-gradient(160deg,#fff 55%,#e4f5ec);min-height:100vh}
h1{font-size:64px;margin:12vh 0 4px}h1 i{color:#d2203a;font-style:normal}
.tag{font-size:19px;color:#087a48;font-weight:600}.sub{color:#456}
form{margin:26px auto;max-width:560px;display:flex;gap:8px;padding:0 16px}
input{flex:1;font:inherit;padding:13px 18px;border-radius:999px;border:2px solid #cfe6d8}
button.go{background:#087a48;color:#fff;border:0;border-radius:999px;padding:13px 26px;font:inherit;font-weight:700;cursor:pointer}
.grid{display:flex;gap:14px;justify-content:center;flex-wrap:wrap;margin-top:34px;padding:0 16px}
.tile{width:128px;padding:20px 6px;background:#fff;border:1px solid #d8e5dd;border-radius:18px;cursor:pointer;font:inherit;box-shadow:0 4px 16px #087a4814}
.tile:hover{border-color:#087a48;transform:translateY(-3px)}.tile b{display:block;font-size:30px;margin-bottom:6px}
.tile span{font-weight:600}.foot{margin-top:44px;color:#678;font-size:14px}.foot b{color:#d2203a}
</style><h1>SF <i>Surf</i></h1>
<div class="tag">متصفح خفيف ⚖ آمن 🛡 غير ربحي ❤</div>
<p class="sub">في خدمة الناس — لا إعلانات، لا تتبع، لا بيع بيانات.</p>
<form onsubmit="event.preventDefault();ipc.postMessage('search|'+q.value)"><input id=q placeholder="ابحث أو اكتب عنواناً…" autofocus><button class=go>ابحث</button></form>
<div class="grid">
<button class=tile onclick="ipc.postMessage('open|https://www.google.com')"><b>🔎</b><span>Google</span></button>
<button class=tile onclick="ipc.postMessage('open|https://www.youtube.com')"><b>▶️</b><span>YouTube</span></button>
<button class=tile onclick="ipc.postMessage('open|https://www.bing.com')"><b>🅱️</b><span>Bing</span></button>
<button class=tile onclick="ipc.postMessage('open|https://ar.wikipedia.org')"><b>📚</b><span>Wikipedia</span></button>
<button class=tile onclick="ipc.postMessage('open|https://ornbuzz.com')"><b>📣</b><span>ORNBUZZ</span></button>
</div>
<p class="foot">كل موقع يفتح داخل <b>SF Surf</b> نفسه، في تبويب حقيقي — بلا إطارات وبلا نوافذ خارجية.</p>"#;

const KEYS: &str = "addEventListener('keydown',e=>{if(!e.isTrusted||!e.ctrlKey)return;const k=e.key.toLowerCase(),c=k=='t'?(e.shiftKey?'reopen':'new'):k=='w'?'close':k=='l'?'focus':null;if(c){e.preventDefault();window.ipc.postMessage(c)}},true)";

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
fn tab(w: &Window, ctx: &mut WebContext, p: &EventLoopProxy<Ev>, id: u32, url: &str, y: f64) -> Option<Tab> {
    let (a, b, c, d) = (p.clone(), p.clone(), p.clone(), p.clone());
    let builder = WebViewBuilder::new_with_web_context(ctx)
        .with_bounds(rect(w, 0.0, y))
        .with_initialization_script(KEYS)
        // Les sites ne peuvent envoyer que ces quatre commandes.
        .with_ipc_handler(move |r| {
            // Les sites ne peuvent envoyer que ces commandes ; open/search sont
            // restreints (page d'accueil) et revalidés dans la boucle.
            let m = r.body().as_str();
            if ["new", "close", "reopen", "focus"].contains(&m) || m.starts_with("open|https://") || m.starts_with("search|") {
                let _ = a.send_event(Ev::Cmd(r.body().clone()));
            }
        })
        .with_document_title_changed_handler(move |t| { let _ = b.send_event(Ev::Title(id, t)); })
        .with_on_page_load_handler(move |e, _| { let _ = c.send_event(Ev::Load(id, matches!(e, PageLoadEvent::Started))); })
        .with_new_window_req_handler(move |u, _| { let _ = d.send_event(Ev::Open(u)); NewWindowResponse::Deny });
    let builder = if url.is_empty() { builder.with_html(HOME) } else { builder.with_url(url) };
    Some(Tab { id, view: builder.build_as_child(w).ok()?, title: if url.is_empty() { "الصفحة الرئيسية".into() } else { "تبويب جديد".into() }, loading: false })
}

fn main() {
    let el = EventLoopBuilder::<Ev>::with_user_event().build();
    let p = el.create_proxy();
    let w = WindowBuilder::new().with_title("SF Surf").with_inner_size(LogicalSize::new(1200.0, 780.0)).build(&el).expect("fenêtre");
    let dir = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("SFSurf");
    let mut ctx = WebContext::new(Some(dir));
    let a = p.clone();
    let ui = WebViewBuilder::new_with_web_context(&mut ctx).with_bounds(rect(&w, 0.0, 0.0)).with_html(include_str!("ui.html"))
        .with_ipc_handler(move |r| { let _ = a.send_event(Ev::Cmd(r.body().clone())); })
        .build_as_child(&w).expect("Le runtime WebView2 est requis");
    let (mut tabs, mut active, mut next, mut closed): (Vec<Tab>, u32, u32, Vec<String>) = (vec![], 0, 1, vec![]);
    let mut popup: Option<(Window, WebView)> = None; let mut pop_open = false; let mut pop_hidden = std::time::Instant::now() - std::time::Duration::from_secs(1);
    // Anti-course de focus : l'ouverture du popup (fenêtre + WebView2 enfant)
    // génère des Focused(false) parasites immédiats ; on les ignore.
    let mut pop_opened = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let mut pop_focused = false; // le popup a réellement reçu le focus fenêtre
    let mut last_menu = std::time::Instant::now() - std::time::Duration::from_secs(1);
    let mut main_at_open: Option<((i32, i32), (u32, u32))> = None;

    el.run(move |event, target, flow| {
        *flow = ControlFlow::Wait;
        let mut open: Option<String> = None;
        match event {
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } if window_id == w.id() => { *flow = ControlFlow::Exit; return; }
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
            Event::UserEvent(Ev::Page(j)) => { if let Some((_, pv)) = &popup { let _ = pv.evaluate_script(&format!("onPageText({j})")); } }
            Event::UserEvent(Ev::Open(u)) => { if u.starts_with("http") { open = Some(u) } }
            Event::UserEvent(Ev::Title(id, s)) => { if let Some(t) = tabs.iter_mut().find(|t| t.id == id) { t.title = s } }
            Event::UserEvent(Ev::Load(id, l)) => { if let Some(t) = tabs.iter_mut().find(|t| t.id == id) { t.loading = l } }
            Event::UserEvent(Ev::Cmd(c)) => {
                let (cmd, arg) = c.split_once('|').unwrap_or((&c, ""));
                let cur = tabs.iter().position(|t| t.id == active);
                let current_url = || cur.and_then(|i| tabs[i].view.url().ok()).filter(|u| u.starts_with("http")).unwrap_or_default();
                match cmd {
                    "ready" => { let _ = ui.evaluate_script(&format!("setVersion('{VERSION}')")); if tabs.is_empty() { open = Some(String::new()) } }
                    // زر تحميل التحديث: روابط releases الرسمية فقط.
                    "updates" if arg.starts_with("https://github.com/epayalgeri-code/sf-surf/releases") => open = Some(arg.into()),
                    // صفحات مفاتيح المزودين الرسمية فقط (معالج اختيار المساعد).
                    "ext" if ["https://console.anthropic.com/", "https://aistudio.google.com/", "https://platform.openai.com/"]
                        .iter().any(|h| arg.starts_with(h)) => open = Some(arg.into()),
                    "new" => open = Some(String::new()),
                    "dup" => open = Some(current_url()),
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
                                let pw = WindowBuilder::new().with_title("SF Surf").with_decorations(false)
                                    .with_transparent(true).with_always_on_top(true).with_skip_taskbar(true)
                                    .with_inner_size(LogicalSize::new(320.0, 502.0)).build(target).ok();
                                if let Some(pw) = pw {
                                    let a = p.clone();
                                    if let Ok(pv) = WebViewBuilder::new_with_web_context(&mut ctx).with_transparent(true)
                                        .with_html(include_str!("popup.html"))
                                        .with_ipc_handler(move |r| { let _ = a.send_event(Ev::Cmd(r.body().clone())); })
                                        .build(&pw) { popup = Some((pw, pv)); }
                                }
                            }
                            if let Some((pw, pv)) = &popup {
                                let scale = w.scale_factor();
                                if let Ok(pos) = w.inner_position() {
                                    let x = pos.x + ((gx - 10.0) * scale) as i32;
                                    let y = pos.y + ((gy + 2.0) * scale) as i32;
                                    pw.set_outer_position(PhysicalPosition::new(x, y));
                                }
                                pw.set_inner_size(LogicalSize::new(320.0, 502.0));
                                main_at_open = w.inner_position().ok().map(|pos| ((pos.x, pos.y), (w.inner_size().width, w.inner_size().height)));
                                pw.set_visible(true); pw.set_focus(); let _ = pv.focus();
                                let _ = pv.evaluate_script(&format!("setVersion('{VERSION}');setTabs({});showMenu()", tabs.len()));
                                pop_open = true; pop_focused = false; pop_opened = std::time::Instant::now(); last_menu = std::time::Instant::now();
                                let _ = ui.evaluate_script("setDots(true)");
                            }
                        }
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
                        if let Some((pw, _)) = &popup { pw.set_inner_size(LogicalSize::new(pw_.clamp(200.0, 900.0), ph.clamp(200.0, 900.0))); }
                    }
                    "pagetext" => { if let Some(i) = cur { let p2 = p.clone();
                        let _ = tabs[i].view.evaluate_script_with_callback(
                            "({title:document.title,sel:String(getSelection()||''),text:(document.body?document.body.innerText:'').slice(0,9000)})",
                            move |r| { let _ = p2.send_event(Ev::Page(r)); }); } }
                    "translate" if !arg.trim().is_empty() => {
                        let q: String = arg.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                        open = Some(format!("https://translate.google.com/?sl=auto&tl=ar&op=translate&text={q}")); }
                    "pip" => { if let Some(i) = cur { let _ = tabs[i].view.evaluate_script(PIP); } }
                    // Raccourcis page d'accueil/assistant uniquement : hôtes connus.
                    "open" if ["https://www.google.com", "https://www.youtube.com", "https://www.bing.com",
                               "https://ar.wikipedia.org", "https://www.wikipedia.org", "https://ornbuzz.com",
                               "https://www.facebook.com", "https://github.com"]
                              .iter().any(|h| arg == *h || arg.starts_with(&format!("{h}/"))) => open = Some(arg.into()),
                    "search" if !arg.trim().is_empty() => open = Some(address(arg)),
                    "focus" => { let _ = ui.focus(); let _ = ui.evaluate_script("u.select()"); }
                    "sel" => active = arg.parse().unwrap_or(active),
                    "close" | "x" => {
                        let id = arg.parse().unwrap_or(active);
                        if let Some(i) = tabs.iter().position(|t| t.id == id) {
                            let t = tabs.remove(i);
                            if let Ok(u) = t.view.url() { if u.starts_with("http") { closed.push(u) } }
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
        if let Some(u) = open { if let Some(t) = tab(&w, &mut ctx, &p, next, &u, 92.0) { tabs.push(t); active = next; next += 1; } }
        for t in &tabs { let _ = t.view.set_bounds(rect(&w, 0.0, 92.0)); let _ = t.view.set_visible(t.id == active); }
        let url = tabs.iter().find(|t| t.id == active).and_then(|t| t.view.url().ok()).filter(|u| u.starts_with("http")).unwrap_or_default();
        let state = json!({"active": active, "url": url, "tabs": tabs.iter().map(|t| json!({"id": t.id, "title": t.title, "loading": t.loading})).collect::<Vec<_>>()});
        let _ = ui.evaluate_script(&format!("render({state})"));
        if pop_open { if let Some((_, pv)) = &popup { let _ = pv.evaluate_script(&format!("setTabs({})", tabs.len())); } }
    });
}
