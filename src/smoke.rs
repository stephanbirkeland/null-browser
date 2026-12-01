//! Scripted end-to-end check, run with `NULL_SMOKE=1`. It drives the real window against a
//! local test page and exits non-zero on failure. On macOS it sends real key events through
//! the window, so the whole path (web view -> page script -> host -> engine) is exercised;
//! elsewhere the key steps are skipped and only the host side is checked.
//!
//! `NULL_TOUR=<dir>` runs a second script instead: a short tour against a made-up portal
//! page, saving a picture of the window after each step. The documentation screenshots
//! come from it (macOS only).

use crate::browser::Browser;
use crate::ipc::{Overlay, UiState};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

const PAGE: &str = r#"<!doctype html><title>smoke PATH</title><body style="font:16px sans-serif;background:#fff">
<h1>smoke</h1><p><a href="/two">first link</a> · <a href="/three">second link</a></p>
<p><input id="box" placeholder="type here" oninput="document.title='typed:'+this.value">
<button onclick="document.title='clicked'">button</button></p>
<table><tr><td>nee</td><td>dle</td></tr></table><p hidden>needle</p><p>needle one, <b>nee</b>dle two,<br>needle three</p>
<script>if (location.pathname === '/set') document.cookie = 'who=one; path=/'; if (location.pathname === '/cookie') document.title = 'cookie:' + document.cookie; if (location.pathname === '/app') setTimeout(() => { location.href = 'nullsmoke:hello' }, 50);
if (location.pathname === '/opener') { addEventListener('message', e => { document.title = 'got:' + e.data }); window.pop = window.open('/child', 'x', 'width=400,height=300') }
if (location.pathname === '/child') { document.title = 'child:' + !!window.opener; if (window.opener) window.opener.postMessage('hi', '*') }
if (location.pathname === '/opener2') { const pop = window.open('/bye', 'y', 'width=400,height=300'), more = window.open('/never', 'n', 'width=400,height=300'); document.title = 'proxy:' + !!pop + !!more }
if (location.pathname === '/opener3') { const pop = window.open(location.hash === '#empty' ? '' : 'about:blank', 'z', 'width=400,height=300'); addEventListener('message', e => { document.title = 'got:' + e.data; setTimeout(() => pop.close(), 800) }); setTimeout(() => { pop.location.href = '/child' }, 300) }
if (location.pathname === '/bye') setTimeout(() => window.close(), 1200);
if (location.pathname === '/blank') { const a = document.createElement('a'); a.href = '/four'; a.target = '_blank'; a.textContent = 'new window'; document.body.append(a); a.click() }
if (location.pathname === '/four') document.title = 'four:' + !!window.opener;
addEventListener('keydown', e => { const box = document.getElementById('box'); if (e.key === 'i' && document.activeElement !== box) { e.preventDefault(); box.focus() } })</script></body>"#;

/// A made-up customer portal for the documentation screenshots.
const DEMO: &str = include_str!("../assets/demo.html");

/// Print a result line, and also append it to NULL_SMOKE_LOG: a Windows release build has
/// no console, so the log file is the only way to read the results there.
fn report_line(line: &str) {
    println!("{line}");
    if let Some(path) = std::env::var_os("NULL_SMOKE_LOG") {
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{line}");
        }
    }
}

macro_rules! report {
    ($($arg:tt)*) => { report_line(&format!($($arg)*)) };
}

const TIMEOUT: Duration = Duration::from_secs(6);

type Act = Box<dyn FnMut(&mut Browser)>;
type Check = Box<dyn Fn(&UiState) -> bool>;

struct Step {
    name: &'static str,
    act: Act,
    check: Check,
    /// Wait this long, then check exactly once (for "nothing happened" checks).
    settle: Option<Duration>,
    /// Needs real key events, which only the macOS build can send.
    keys: bool,
}

pub struct Smoke {
    steps: VecDeque<Step>,
    started: Option<Instant>,
    failures: u32,
    /// Give the first page and the UI a moment before starting.
    ready_at: Instant,
    /// A picture to take once the views have painted.
    shot: Option<(Instant, &'static str)>,
}

fn serve() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("smoke: could not bind a port");
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // One thread per connection: browsers open idle speculative connections.
            std::thread::spawn(move || {
                let mut stream = stream;
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    return;
                }
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let host = request.lines().find_map(|l| l.strip_prefix("Host: ")).unwrap_or("").to_ascii_lowercase();
                // <customer>.localhost serves the demo portal for that customer.
                let body = match host.split('.').next().filter(|_| host.contains(".localhost")) {
                    Some("globex") => DEMO.replace("NAME", "Globex").replace("USER", "ola.test@globex.example").replace("ACCENT", "#c98a1b"),
                    Some(_) => DEMO.replace("NAME", "Acme").replace("USER", "anna.test@acme.example").replace("ACCENT", "#2f7fa6"),
                    None => PAGE.replace("PATH", path),
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
            });
        }
    });
    port
}

fn title(s: &UiState) -> &str {
    s.tabs.iter().find(|t| t.id == s.active_tab).map(|t| t.title.as_str()).unwrap_or("")
}

fn palette(s: &UiState) -> bool {
    matches!(s.overlay, Overlay::Palette { .. })
}

impl Smoke {
    pub fn new() -> Self {
        if std::env::var_os("NULL_TOUR").is_some() {
            return Self::tour();
        }
        let base = format!("http://127.0.0.1:{}", serve());
        let mut steps: VecDeque<Step> = VecDeque::new();
        let mut add = |name, keys: bool, settle: Option<u64>, act: Act, check: Check| {
            steps.push_back(Step { name, act, check, settle: settle.map(Duration::from_millis), keys });
        };
        let key = |text: &'static str| -> Act { Box::new(move |b| send_keys(b, text)) };
        let run = |command: &'static str| -> Act { Box::new(move |b| b.run(command, None)) };

        let url = format!("{base}/");
        add("page loads", false, None, Box::new(move |b| b.open_url(&url)), Box::new(|s| title(s) == "smoke /"));
        add("leader tap opens the menu", true, None, key("<leader>"), Box::new(|s| s.mode == "leader" && s.which.as_ref().is_some_and(|w| w.len() > 5)));
        add("group key descends", true, None, key("T"), Box::new(|s| s.pending == ["T"] && s.which.as_ref().is_some_and(|w| w.iter().any(|i| i.label.contains("pin")))));
        add("command runs and the menu closes", true, None, key("p"), Box::new(|s| s.mode == "normal" && s.tabs[0].pinned));
        add("leader then escape closes the menu", true, Some(400), key("<leader><esc>"), Box::new(|s| s.mode == "normal" && s.which.is_none()));
        // The page focuses its text box on "i"; then plain keys must reach it untouched.
        add("plain keys reach the page", true, None, key("itxj"), Box::new(|s| title(s) == "typed:txj"));
        add("typing opened no tabs", true, Some(300), Box::new(|_| {}), Box::new(|s| s.tabs.len() == 1 && s.mode == "normal"));
        add("leader works inside a text field", true, None, key("<leader>"), Box::new(|s| s.mode == "leader"));
        add("fast typing after the tap is not leaked", true, Some(400), key("t"), Box::new(|s| s.tabs.len() == 2 && palette(s) && s.tabs[0].title == "typed:txj"));
        add("escape closes the palette", true, None, key("<esc>"), Box::new(|s| s.overlay == Overlay::None));
        add("mod+w closes the tab", true, None, key("<mod-w>"), Box::new(|s| s.tabs.len() == 1));
        add("mod+shift+p opens the command palette", true, None, key("<mod-P>"), Box::new(palette));
        add("typing filters, enter runs the command", true, None, key("unpin<enter>"), Box::new(|s| s.overlay == Overlay::None && !s.tabs[0].pinned));
        add("mod+f opens find", true, None, key("<mod-f>"), Box::new(|s| matches!(s.overlay, Overlay::Find { .. })));
        add("find counts matches and stays on the first", true, None, key("needle"), Box::new(|s| s.find.matches == 3 && s.find.index == 1));
        add("enter moves to the next match", true, None, key("<enter>"), Box::new(|s| s.find.matches == 3 && s.find.index == 2));
        add("shift+enter moves back", true, None, key("<shift-enter>"), Box::new(|s| s.find.matches == 3 && s.find.index == 1));
        add("escape closes find", true, None, key("<esc>"), Box::new(|s| s.overlay == Overlay::None));
        add("typing works again after find", true, None, key("y"), Box::new(|s| title(s) == "typed:txjy"));
        add("a label on a text field focuses it", true, Some(700), key("<leader>fd"), Box::new(|s| s.mode == "normal"));
        add("the next key is typed, not swallowed", true, None, key("z"), Box::new(|s| title(s) == "typed:txjyz"));
        add("link labels appear", true, None, key("<leader>f"), Box::new(|s| s.mode == "hint"));
        add("typing a label follows the link", true, None, key("s"), Box::new(|s| s.url.ends_with("/two") && s.mode == "normal"));
        add("sticky keys repeat", true, None, key("<leader>v++"), Box::new(|s| s.zoom == 125 && s.mode == "leader"));
        add("escape leaves the sticky menu", true, None, key("<esc>"), Box::new(|s| s.mode == "normal"));
        add("space chord switches space", true, None, key("<space-2>"), Box::new(|s| s.spaces.iter().any(|x| x.active && x.n == 2) && palette(s)));
        add("typing a URL in the palette navigates", true, None, Box::new({
            let base = base.clone();
            move |b| {
                send_keys(b, base.trim_start_matches("http://"));
                send_keys(b, "/three<enter>");
            }
        }), Box::new(|s| s.url.ends_with("/three") && title(s) == "smoke /three"));
        add("a new tab on the same site takes the site's zoom", true, None, Box::new(|_| {}), Box::new(|s| s.zoom == 125));
        add("back to space one", true, None, key("<space-1>"), Box::new(|s| s.spaces.iter().any(|x| x.active && x.n == 1)));

        // Host-side checks that need no real keys.
        add("a failed load shows the error page", true, None, Box::new(|b| b.open_url("http://127.0.0.1:1/dead")), Box::new(|s| title(s) == "cannot open page" && s.url.ends_with("/dead") && !s.loading));
        add("closing the failed tab", true, None, run("tab.close"), Box::new(|s| s.tabs.len() == 1 && s.url.ends_with("/two")));
        // A port that was just free: the connection is refused, not blocked by the engine.
        let closed = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(9);
        let refused = format!("http://127.0.0.1:{closed}/refused");
        add("a refused connection shows the error page", true, None, Box::new(move |b| b.open_url(&refused)), Box::new(|s| title(s) == "cannot open page" && s.url.ends_with("/refused") && !s.loading));
        add("closing the failed tab", true, None, run("tab.close"), Box::new(|s| s.tabs.len() == 1 && s.url.ends_with("/two")));
        add("command: new tab opens the palette", false, None, run("tab.new"), Box::new(|s| palette(s) && s.tabs.iter().any(|t| t.id == s.active_tab && t.url.is_empty())));
        add("command: closing the overlay", false, None, run("overlay.close"), Box::new(|s| s.overlay == Overlay::None));
        add("command: close tab", false, None, run("tab.close"), Box::new(|s| !s.tabs.iter().any(|t| t.url.is_empty())));
        add("labels off: no hint in the bar", false, None, run("settings.labels"), Box::new(|s| !s.labels));
        add("labels off: menu works without a panel", true, Some(300), key("<leader>"), Box::new(|s| s.mode == "leader" && s.which.is_none()));
        add("labels off: keys still run", true, None, key("T"), Box::new(|s| s.pending == ["T"]));
        add("labels back on", false, None, Box::new(|b| {
            b.cancel_modes();
            b.run("settings.labels", None);
        }), Box::new(|s| s.labels && s.mode == "normal"));
        add("bar moves to the bottom", false, None, run("view.bar"), Box::new(|s| s.bar == "bottom"));
        add("bar hides", false, None, run("view.bar"), Box::new(|s| s.bar == "hidden"));
        add("a hidden bar shows itself for a notice", false, None, run("tab.pin"), Box::new(|s| s.bar == "top" && s.notice == "pinned"));
        add("and hides again", false, None, Box::new(|_| {}), Box::new(|s| s.bar == "hidden" && s.notice.is_empty()));
        add("bar returns to the top", false, None, run("view.bar"), Box::new(|s| s.bar == "top"));

        // Each space is its own identity: a login in one must be invisible in another.
        let (set, cookie, cookie2) = (format!("{base}/set"), format!("{base}/cookie"), format!("{base}/cookie"));
        add("space one stores a cookie", false, None, Box::new(move |b| b.open_url(&set)), Box::new(|s| title(s) == "smoke /set"));
        add("space one sees its cookie", false, None, Box::new(move |b| b.open_url(&cookie)), Box::new(|s| title(s) == "cookie:who=one"));
        add("space two does not see it", false, None, Box::new(move |b| {
            b.run("space.go", Some(2));
            b.open_url(&cookie2);
        }), Box::new(|s| s.spaces.iter().any(|x| x.active && x.n == 2) && title(s) == "cookie:"));
        add("a tab moved to another space takes that identity", false, None, Box::new(|b| {
            b.run("space.go", Some(1));
            b.run("tab.toSpace", Some(2));
            b.run("space.go", Some(2));
        }), Box::new(|s| s.spaces.iter().any(|x| x.active && x.n == 2) && title(s) == "cookie:" && !s.loading));
        add("signing a space out asks first", false, None, run("space.clear"), Box::new(palette));
        add("and clears its cookie when confirmed", false, None, Box::new(|b| b.confirm_palette("clear-space", "clear")), Box::new(|s| s.overlay == Overlay::None && s.notice.contains("signed out")));
        add("the bookmarks list opens", false, None, run("palette.bookmarks"), Box::new(palette));
        add("and closes", false, None, run("overlay.close"), Box::new(|s| s.overlay == Overlay::None));
        add("spaces have their own colour", false, None, Box::new(|_| {}), Box::new(|s| s.color == "#e6c384" && s.spaces.iter().all(|x| x.color.len() == 7)));
        add("the colour can be changed", false, None, run("space.color"), Box::new(|s| s.color == "#98bb6c"));
        // A link for another app that is not in the `apps` setting is refused, with a reason.
        let url = format!("{base}/app");
        add("an app link that is not allowed says so", false, None, Box::new(move |b| b.open_url(&url)), Box::new(|s| s.notice.contains("nullsmoke links are not opened") && title(s) == "smoke /app"));

        // A window a script opens by size becomes a tab that stays linked to its opener, which
        // is what sign-in pop-ups need. macOS only, so these all count as key steps.
        fn has(s: &UiState, end: &str) -> bool {
            s.tabs.iter().any(|t| t.url.ends_with(end))
        }
        let (opener, opener2, blank) = (format!("{base}/opener"), format!("{base}/opener2"), format!("{base}/blank"));
        let (opener3, opener4) = (format!("{base}/opener3"), format!("{base}/opener3#empty"));
        add("a script pop-up opens as a tab that has its opener", true, None, Box::new(move |b| b.open_url(&opener)), Box::new(|s| title(s) == "child:true" && s.url.ends_with("/child")));
        add("the pop-up can message its opener", true, None, Box::new(|_| {}), Box::new(|s| s.tabs.iter().any(|t| t.title == "got:hi")));
        add("keys work in the pop-up tab", true, None, key("<leader>"), Box::new(|s| s.mode == "leader" && title(s) == "child:true"));
        add("escape closes the menu in the pop-up tab", true, None, key("<esc>"), Box::new(|s| s.mode == "normal"));
        add("closing the opener keeps the pop-up tab", true, None, Box::new(|b| {
            b.run("tab.prev", None);
            b.run("tab.close", None);
        }), Box::new(|s| !s.tabs.iter().any(|t| t.title == "got:hi") && title(s) == "child:true"));
        add("keys still work in the pop-up without its opener", true, None, key("<leader>"), Box::new(|s| s.mode == "leader" && title(s) == "child:true"));
        add("escape closes the menu again", true, None, key("<esc>"), Box::new(|s| s.mode == "normal"));
        add("plain keys reach the pop-up page", true, None, key("ipq"), Box::new(|s| title(s) == "typed:pq"));
        add("mod+w closes the pop-up tab", true, None, key("<mod-w>"), Box::new(move |s| !has(s, "/child")));
        add("a second pop-up opens and its opener holds the window", true, None, Box::new(move |b| b.open_url(&opener2)), Box::new(move |s| has(s, "/bye") && s.tabs.iter().any(|t| t.title == "proxy:truefalse")));
        add("a pop-up that closes itself leaves the tab list", true, None, Box::new(|_| {}), Box::new(move |s| !has(s, "/bye") && title(s) == "proxy:truefalse"));
        add("a second pop-up at the same moment was refused", true, Some(300), Box::new(|_| {}), Box::new(move |s| !has(s, "/never")));
        // What sign-in libraries do: open an empty window, send it to the sign-in page, and
        // close it from the opener when the answer has come back.
        add("an empty pop-up that is sent to a page keeps its opener", true, None, Box::new(move |b| b.open_url(&opener3)), Box::new(|s| title(s) == "child:true" && s.url.ends_with("/child")));
        add("a pop-up closed by its opener leaves the tab list", true, None, Box::new(|_| {}), Box::new(move |s| !has(s, "/child") && title(s) == "got:hi"));
        add("the same with no address at all", true, None, Box::new(move |b| b.open_url(&opener4)), Box::new(|s| title(s) == "child:true" && s.url.ends_with("/child")));
        add("and it closes too", true, None, Box::new(|_| {}), Box::new(move |s| !has(s, "/child") && title(s) == "got:hi" && s.url.ends_with("#empty")));
        add("a link that asks for a new window still opens an ordinary tab", true, None, Box::new(move |b| b.open_url(&blank)), Box::new(|s| title(s) == "four:false" && s.url.ends_with("/four")));

        Smoke { steps, started: None, failures: 0, shot: None, ready_at: Instant::now() + Duration::from_millis(1200) }
    }

    /// The documentation tour. Step names are the file names of the pictures.
    fn tour() -> Self {
        let port = serve();
        let mut steps: VecDeque<Step> = VecDeque::new();
        let mut add = |name, settle: Option<u64>, act: Act, check: Check| {
            steps.push_back(Step { name, act, check, settle: settle.map(Duration::from_millis), keys: true });
        };
        let key = |text: &'static str| -> Act { Box::new(move |b| send_keys(b, text)) };
        let named = |n: usize, name: &'static str| move |s: &UiState| s.spaces.iter().any(|x| x.n == n && x.name == name);

        let acme = format!("http://acme.localhost:{port}/");
        add("x-open-acme", None, Box::new(move |b| b.open_url(&acme)), Box::new(|s| title(s) == "Acme test portal"));
        add("x-rename", Some(500), Box::new(|b| b.run("space.rename", None)), Box::new(palette));
        add("x-rename-acme", None, key("acme<enter>"), Box::new(named(1, "acme")));
        add("window", Some(900), Box::new(|_| {}), Box::new(|s| s.notice.is_empty()));
        add("leader-menu", None, key("<leader>"), Box::new(|s| s.which.is_some()));
        add("leader-space-group", None, key("s"), Box::new(|s| s.pending == ["s"]));
        add("x-close-menu", None, key("<esc>"), Box::new(|s| s.mode == "normal"));
        add("link-labels", None, key("<leader>f"), Box::new(|s| s.mode == "hint"));
        add("x-close-labels", None, key("<esc>"), Box::new(|s| s.mode == "normal"));
        add("commands", Some(700), key("<mod-P>"), Box::new(palette));
        add("x-close-commands", None, key("<esc>"), Box::new(|s| s.overlay == Overlay::None));
        add("find", None, Box::new(|b| send_keys(b, "<mod-f>invoice")), Box::new(|s| s.find.matches > 0));
        add("x-close-find", None, key("<esc>"), Box::new(|s| s.overlay == Overlay::None));
        add("x-space-two", Some(500), key("<space-2>"), Box::new(palette));
        add("x-open-globex", None, Box::new(move |b| {
            send_keys(b, &format!("globex.localhost:{port}/"));
            send_keys(b, "<enter>");
        }), Box::new(|s| title(s) == "Globex test portal"));
        add("x-rename-two", Some(500), Box::new(|b| b.run("space.rename", None)), Box::new(palette));
        add("x-rename-globex", None, key("globex<enter>"), Box::new(named(2, "globex")));
        add("spaces", Some(900), Box::new(|_| {}), Box::new(|s| s.notice.is_empty()));
        add("palette", Some(900), Box::new(|b| send_keys(b, "<mod-k>portal")), Box::new(palette));
        add("x-close-palette", None, key("<esc>"), Box::new(|s| s.overlay == Overlay::None));

        Smoke { steps, started: None, failures: 0, shot: None, ready_at: Instant::now() + Duration::from_millis(1200) }
    }

    /// Advance the script. Returns the exit code once finished.
    pub fn step(&mut self, browser: &mut Browser) -> Option<i32> {
        if let Some((at, name)) = self.shot {
            if Instant::now() < at {
                return None;
            }
            self.shot = None;
            screenshot(browser, name);
        }
        if Instant::now() < self.ready_at {
            return None;
        }
        let Some(step) = self.steps.front_mut() else {
            report!("{}", if self.failures == 0 { "SMOKE PASSED".to_string() } else { format!("SMOKE FAILED: {}", self.failures) });
            return Some(if self.failures == 0 { 0 } else { 1 });
        };
        if step.keys && !cfg!(target_os = "macos") {
            report!("skip {}", step.name);
            self.steps.pop_front();
            return None;
        }
        let started = match self.started {
            Some(at) => at,
            None => {
                (step.act)(browser);
                let now = Instant::now();
                self.started = Some(now);
                now
            }
        };
        let waited = started.elapsed();
        let verdict = match step.settle {
            Some(settle) if waited < settle => None,
            Some(_) => Some((step.check)(&browser.snapshot())),
            None if (step.check)(&browser.snapshot()) => Some(true),
            None if waited > TIMEOUT => Some(false),
            None => None,
        };
        if let Some(ok) = verdict {
            if ok {
                report!("ok   {}", step.name);
                if shots_dir().is_some() {
                    // Let the views paint before taking the picture.
                    self.shot = Some((Instant::now() + Duration::from_millis(350), step.name));
                }
            } else {
                let s = browser.snapshot();
                report!(
                    "FAIL {} -> mode={} pending={:?} tabs={} title={:?} url={:?} overlay={} find={} zoom={} notice={:?}",
                    step.name,
                    s.mode,
                    s.pending,
                    s.tabs.len(),
                    title(&s),
                    s.url,
                    serde_json::json!(s.overlay),
                    s.find.matches,
                    s.zoom,
                    s.notice
                );
                self.failures += 1;
            }
            self.steps.pop_front();
            self.started = None;
            // Let the views settle between steps.
            self.ready_at = Instant::now() + Duration::from_millis(150);
        }
        None
    }
}

/// Type a script: plain characters, plus `<leader>`, `<esc>`, `<enter>`, `<shift-enter>`, `<mod-x>`, `<space-n>`.
#[cfg(target_os = "macos")]
fn send_keys(browser: &mut Browser, script: &str) {
    use objc2::rc::Retained;
    use objc2_app_kit::{NSEvent, NSEventModifierFlags as Flags, NSEventType, NSWindow};
    use objc2_foundation::{NSPoint, NSString};
    use tao::platform::macos::WindowExtMacOS;

    // SAFETY: tao hands out a valid NSWindow pointer for a live window, on the main thread.
    let window: Retained<NSWindow> = match unsafe { Retained::retain(browser.window.ns_window().cast::<NSWindow>()) } {
        Some(w) => w,
        None => return,
    };
    let number = window.windowNumber();
    let send = |kind: NSEventType, flags: Flags, chars: &str, code: u16| {
        let text = NSString::from_str(chars);
        let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            kind, NSPoint::new(0.0, 0.0), flags, 0.0, number, None, &text, &text, false, code,
        );
        if let Some(event) = event {
            window.sendEvent(&event);
        }
    };
    let press = |flags: Flags, chars: &str, code: u16| {
        send(NSEventType::KeyDown, flags, chars, code);
        send(NSEventType::KeyUp, flags, chars, code);
    };
    // Virtual key codes of a US keyboard.
    let code_of = |c: char| -> u16 {
        match c.to_ascii_lowercase() {
            'a' => 0, 's' => 1, 'd' => 2, 'f' => 3, 'h' => 4, 'g' => 5, 'z' => 6, 'x' => 7, 'c' => 8, 'v' => 9,
            'b' => 11, 'q' => 12, 'w' => 13, 'e' => 14, 'r' => 15, 'y' => 16, 't' => 17, '1' => 18, '2' => 19,
            '3' => 20, '4' => 21, '6' => 22, '5' => 23, '=' | '+' => 24, '9' => 25, '7' => 26, '-' => 27, '8' => 28,
            '0' => 29, 'o' => 31, 'u' => 32, 'i' => 34, 'p' => 35, 'l' => 37, 'j' => 38, 'k' => 40, ';' | ':' => 41,
            ',' => 43, '/' => 44, 'n' => 45, 'm' => 46, '.' => 47, ' ' => 49,
            _ => 0,
        }
    };

    let mut rest = script;
    while let Some(c) = rest.chars().next() {
        if c == '<' {
            if let Some(end) = rest.find('>') {
                let name = &rest[1..end];
                rest = &rest[end + 1..];
                match name {
                    "leader" => {
                        // Left Option pressed and released on its own.
                        send(NSEventType::FlagsChanged, Flags::Option, "", 58);
                        send(NSEventType::FlagsChanged, Flags::empty(), "", 58);
                    }
                    "esc" => press(Flags::empty(), "\u{1b}", 53),
                    "enter" => press(Flags::empty(), "\r", 36),
                    "shift-enter" => press(Flags::Shift, "\r", 36),
                    _ => {
                        if let Some(k) = name.strip_prefix("mod-").and_then(|k| k.chars().next()) {
                            let shift = if k.is_ascii_uppercase() { Flags::Shift } else { Flags::empty() };
                            press(Flags::Command | shift, &k.to_string(), code_of(k));
                        } else if let Some(k) = name.strip_prefix("space-").and_then(|k| k.chars().next()) {
                            press(Flags::Control, &k.to_string(), code_of(k));
                        }
                    }
                }
                continue;
            }
        }
        let shift = c.is_ascii_uppercase() || matches!(c, '+' | ':');
        press(if shift { Flags::Shift } else { Flags::empty() }, &c.to_string(), code_of(c));
        rest = &rest[c.len_utf8()..];
    }
}

#[cfg(not(target_os = "macos"))]
fn send_keys(_browser: &mut Browser, _script: &str) {}

/// Where to save pictures of the window, if anywhere.
fn shots_dir() -> Option<std::ffi::OsString> {
    std::env::var_os("NULL_TOUR").or_else(|| std::env::var_os("NULL_SMOKE_SHOTS"))
}

/// With NULL_SMOKE_SHOTS=<dir>, save a picture of the window after each passed step (macOS).
#[cfg(target_os = "macos")]
fn screenshot(browser: &Browser, name: &str) {
    use objc2::rc::Retained;
    use objc2_app_kit::NSWindow;
    use tao::platform::macos::WindowExtMacOS;
    let Some(dir) = shots_dir() else { return };
    // SAFETY: tao hands out a valid NSWindow pointer for a live window, on the main thread.
    let Some(window) = (unsafe { Retained::retain(browser.window.ns_window().cast::<NSWindow>()) }) else { return };
    let file = std::path::PathBuf::from(dir).join(format!("{}.png", name.replace([' ', ':', '+'], "-")));
    let _ = std::process::Command::new("screencapture")
        .args(["-x", "-o", &format!("-l{}", window.windowNumber())])
        .arg(file)
        .status();
}

#[cfg(not(target_os = "macos"))]
fn screenshot(_browser: &Browser, _name: &str) {}
