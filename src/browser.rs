//! The browser window: spaces, tabs, key handling and every command.

use crate::engine::{KeyEngine, Mode};
use crate::ipc::{FindState, Overlay, PaletteItem, SpaceState, TabState, UiMsg, UiState};
use crate::keymap::{self, Bound};
use crate::keys::{self, KeyEv, Leader};
use crate::store::{SavedSession, SavedSpace, SavedTab, Store};
use crate::url::{display_url, is_navigable, is_web_url, resolve_input};
use serde_json::json;
use std::cell::Cell;
#[cfg(target_os = "macos")]
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event_loop::EventLoopProxy;
use tao::window::{Fullscreen, Window};
use wry::dpi::{LogicalPosition, LogicalSize as ViewSize};
use wry::{NewWindowResponse, PageLoadEvent, PermissionResponse, Rect, WebContext, WebView, WebViewBuilder};

const PAGE_JS: &str = include_str!("../assets/page.js");
const UI_HTML: &str = include_str!("../assets/ui.html");
const UI_CSS: &str = include_str!("../assets/ui.css");
const UI_JS: &str = include_str!("../assets/ui.js");

const BAR_HEIGHT: f64 = 30.0;
const SPACE_COUNT: usize = 9;
const BLANK: &str = "about:blank";
const BLANK_HTML: &str = "<!doctype html><html style=\"background:#16161a\"><title>new tab</title></html>";
const BACKGROUND: (u8, u8, u8, u8) = (22, 22, 26, 255);
const ZOOM_STEPS: [f64; 12] = [0.5, 0.67, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
const CLOSED_LIMIT: usize = 50;
/// Default colour of each space; `space.color` steps through the same list.
const PALETTE: [&str; SPACE_COUNT] =
    ["#7fb4ca", "#e6c384", "#98bb6c", "#e46876", "#957fb8", "#ffa066", "#7aa89f", "#d27e99", "#c8c093"];
const NAME_LIMIT: usize = 24;
/// How often a pop-up tab is asked whether its page has closed its window.
#[cfg(target_os = "macos")]
const POPUP_POLL: Duration = Duration::from_millis(400);
/// WKWebView's default user agent lacks the Safari token and some sites reject it.
#[cfg(target_os = "macos")]
const USER_AGENT: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Safari/605.1.15";

/// Where a message from a web view came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Src {
    Ui,
    Tab(u64),
}

/// Events sent to the event loop by web view callbacks.
#[derive(Debug)]
pub enum UserEvent {
    Ipc { src: Src, body: String },
    Title { tab: u64, title: String },
    Load { tab: u64, finished: bool, url: String },
    NewWindow { tab: u64, url: String },
    /// Addresses handed over by a later launch.
    Open(Vec<String>),
    /// A page asked to open a link in another app (mail, phone).
    External { tab: u64, url: String },
    /// The engine process that showed this tab's page has stopped (macOS).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Crashed { tab: u64 },
    /// `tab` is None where the engine does not say which view started it (Linux).
    Download { tab: Option<u64>, name: String, done: bool, ok: bool },
    /// A page opened a pop-up window and its view is waiting to become a tab (macOS).
    #[cfg(target_os = "macos")]
    Popup,
    /// The page in this pop-up tab closed its window (macOS).
    #[cfg(target_os = "macos")]
    PopupClosed { tab: u64 },
}

struct Tab {
    id: u64,
    url: String,
    title: String,
    pinned: bool,
    loading: bool,
    zoom: f64,
    /// Created lazily, the first time the tab is shown or loaded.
    view: Option<WebView>,
    /// Whether this tab may load file: URLs (only after the user opened one).
    allow_file: Rc<Cell<bool>>,
    /// The last URL that actually loaded; `url` runs ahead of it while a load is pending.
    committed: String,
    /// When a load was requested that has not committed yet.
    pending_since: Option<Instant>,
    /// The tab shows the error page for `url`.
    error: bool,
    /// Blank or error documents the host itself has put in the view and whose load has not
    /// finished yet. Their load events must not be mistaken for a failed page load.
    own_loads: u32,
    /// When the page's engine process last stopped on its own.
    crashed_at: Option<Instant>,
    /// What the messages of this tab's page script are tagged with (`Src::Tab`). The tab's own
    /// id, except in a pop-up: its view shares the message handler of the view that opened it,
    /// so its messages arrive tagged with the opener's channel.
    channel: u64,
    /// The view was made for a page's `window.open` and is linked to the page that opened it.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    popup: bool,
    /// The view has reported a load, so scripts evaluated in it run instead of queueing.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    live: bool,
}

impl Tab {
    fn new(id: u64, url: &str) -> Self {
        Tab {
            id,
            url: url.to_string(),
            title: String::new(),
            pinned: false,
            loading: false,
            zoom: 1.0,
            view: None,
            allow_file: Rc::new(Cell::new(false)),
            committed: BLANK.to_string(),
            pending_since: None,
            error: false,
            own_loads: 0,
            crashed_at: None,
            channel: id,
            popup: false,
            live: false,
        }
    }
}

/// A view made for a page's `window.open`, until the browser makes it a tab.
#[cfg(target_os = "macos")]
struct Popup {
    id: u64,
    opener: u64,
    url: String,
    view: WebView,
    allow_file: Rc<Cell<bool>>,
}

/// What the handlers of a page view need from the browser. Each view's handlers hold a copy.
#[derive(Clone)]
struct Kit {
    proxy: EventLoopProxy<UserEvent>,
    /// Id of the tab on screen.
    on_screen: Rc<Cell<Option<u64>>>,
    /// The same, thread-safe; 0 when no tab is on screen.
    may_ask: std::sync::Arc<std::sync::atomic::AtomicU64>,
    #[cfg(target_os = "macos")]
    window: Rc<Window>,
    #[cfg(target_os = "macos")]
    next_id: Rc<Cell<u64>>,
    /// Pop-up views that `Browser::on_popup` has yet to collect.
    #[cfg(target_os = "macos")]
    popups: Rc<RefCell<Vec<Popup>>>,
}

impl Kit {
    /// Give a builder everything page views have in common, whether the view is made for a
    /// tab or for a page's pop-up. `id` is the tab the view belongs to.
    fn dress<'a>(
        &self,
        mut builder: WebViewBuilder<'a>,
        id: u64,
        bounds: Rect,
        nav_file: Rc<Cell<bool>>,
        hook_downloads: bool,
    ) -> WebViewBuilder<'a> {
        let downloads = dirs::download_dir().or_else(dirs::home_dir).unwrap_or_else(std::env::temp_dir);
        let (title, load, started, done) = (self.proxy.clone(), self.proxy.clone(), self.proxy.clone(), self.proxy.clone());
        let external = self.proxy.clone();
        let on_screen = self.on_screen.clone();
        let may_ask = self.may_ask.clone();
        let last_download: Cell<Option<Instant>> = Cell::new(None);
        let kit = self.clone();
        #[cfg(target_os = "macos")]
        let last_popup: Cell<Option<Instant>> = Cell::new(None);

        builder = builder
            .with_bounds(bounds)
            .with_visible(false)
            .with_focused(false)
            .with_background_color(BACKGROUND)
            .with_accept_first_mouse(true)
            .with_back_forward_navigation_gestures(true)
            .with_clipboard(true)
            .with_document_title_changed_handler(move |text| {
                let _ = title.send_event(UserEvent::Title { tab: id, title: text });
            })
            .with_on_page_load_handler(move |event, url| {
                let finished = matches!(event, PageLoadEvent::Finished);
                let _ = load.send_event(UserEvent::Load { tab: id, finished, url });
            })
            .with_navigation_handler(move |url| {
                if nav_allowed(&url, &nav_file) {
                    return true;
                }
                if crate::store::is_app_scheme(&scheme_of(&url)) {
                    // A link for another app. Never loaded here; the host decides whether to
                    // pass it to the system.
                    let _ = external.send_event(UserEvent::External { tab: id, url });
                }
                false
            })
            .with_new_window_req_handler(move |url, features| {
                // A window a script asked for by size is a pop-up (sign-in windows are); it
                // becomes a tab that stays linked to this page. macOS only so far.
                #[cfg(target_os = "macos")]
                if features.size.is_some() {
                    return kit.popup(id, url, features, &last_popup);
                }
                // Anything else, a link that asks for a new window included, opens as a tab
                // of its own.
                let _ = &features;
                let _ = kit.proxy.send_event(UserEvent::NewWindow { tab: id, url });
                NewWindowResponse::Deny
            })
            // Camera, microphone, location and the like. Without a handler the macOS engine
            // says yes to every page. `Default` makes each engine ask the user per site.
            .with_permission_handler(move |_kind| {
                // A tab that is not on screen cannot show the question, so on macOS it gets a
                // no for this one request. Elsewhere a no would be remembered for the site.
                if cfg!(target_os = "macos") && may_ask.load(std::sync::atomic::Ordering::Relaxed) != id {
                    return PermissionResponse::Deny;
                }
                PermissionResponse::Default
            });
        #[cfg(target_os = "macos")]
        {
            use wry::WebViewBuilderExtDarwin;
            let crashed = self.proxy.clone();
            builder = builder.with_on_web_content_process_terminate_handler(move || {
                let _ = crashed.send_event(UserEvent::Crashed { tab: id });
            });
        }
        // On Linux download handlers attach to the space's shared context, so they are added once
        // per space and cannot tell which view a download came from.
        let per_view = !cfg!(target_os = "linux");
        if hook_downloads {
            let source = per_view.then_some(id);
            builder = builder
                .with_download_started_handler(move |url, path| {
                    // A background tab, or a page looping, must not fill the downloads folder.
                    let burst = last_download.get().is_some_and(|at| at.elapsed() < Duration::from_secs(1));
                    if (per_view && on_screen.get() != Some(id)) || burst {
                        return false;
                    }
                    last_download.set(Some(Instant::now()));
                    let name = download_name(path, &url);
                    *path = free_path(&downloads, &name);
                    let _ = started.send_event(UserEvent::Download { tab: source, name, done: false, ok: true });
                    true
                })
                .with_download_completed_handler(move |url, path, ok| {
                    let name = path
                        .as_deref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| download_name(&PathBuf::new(), &url));
                    let _ = done.send_event(UserEvent::Download { tab: source, name, done: true, ok });
                });
        }
        #[cfg(target_os = "macos")]
        {
            builder = builder.with_user_agent(USER_AGENT);
        }
        builder
    }

    /// A page asked for a pop-up window: make the view for it. This runs inside the engine's
    /// request, which wants the view at once, so the view waits in `popups` and the browser
    /// makes a tab of it on the next turn of the event loop.
    #[cfg(target_os = "macos")]
    fn popup(
        &self,
        opener: u64,
        url: String,
        features: wry::NewWindowFeatures,
        last: &Cell<Option<Instant>>,
    ) -> NewWindowResponse {
        use objc2::rc::Retained;
        use wry::{WebViewBuilderExtMacos, WebViewExtMacOS};
        // Web content may only open web pages, or an empty window that it then sends to one
        // (the navigation handler vets where that goes). And not in a burst: a page must not
        // be able to fill the window with tabs.
        let burst = last.get().is_some_and(|at| at.elapsed() < Duration::from_secs(1));
        if burst || !(is_blank(&url) || is_web_url(&url)) {
            return NewWindowResponse::Deny;
        }
        last.set(Some(Instant::now()));
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let allow_file = Rc::new(Cell::new(false));
        // The engine's own configuration for the new window is what links the two pages. It
        // also carries the opener's data store, so the pop-up lives in the opener's space,
        // and the opener's page script and message handler (see `Tab::channel`). The engine
        // loads the address itself; the browser places the view when it makes the tab.
        let builder = WebViewBuilder::new().with_webview_configuration(features.opener.target_configuration);
        let builder = self.dress(builder, id, rect(0.0, 0.0, 800.0, 600.0), allow_file.clone(), true);
        match builder.build_as_child(&*self.window) {
            Ok(view) => {
                let webview = Retained::into_super(view.webview());
                self.popups.borrow_mut().push(Popup { id, opener, url, view, allow_file });
                let _ = self.proxy.send_event(UserEvent::Popup);
                NewWindowResponse::Create { webview }
            }
            Err(err) => {
                eprintln!("null: could not create a web view: {err}");
                NewWindowResponse::Deny
            }
        }
    }
}

/// The address of an empty window, as a page's `window.open` gives it.
#[cfg(target_os = "macos")]
fn is_blank(url: &str) -> bool {
    url.is_empty() || url == BLANK
}

struct Space {
    name: String,
    /// "#rrggbb", shown in the bar so it is obvious which space is on screen.
    color: String,
    tabs: Vec<Tab>,
    active: usize,
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect { position: LogicalPosition::new(x, y).into(), size: ViewSize::new(width, height.max(0.0)).into() }
}

fn words(query: &str) -> Vec<String> {
    query.to_lowercase().split_whitespace().map(String::from).collect()
}

/// An unguessable token from the operating system's random source.
fn token() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("no random source");
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("nb{hex}")
}

/// Send a message to the page script of a view (see PROTOCOL.md).
fn tell(view: &WebView, token_in: &str, detail: &str) {
    let js = format!(
        "window.dispatchEvent(new CustomEvent({}, {{ detail: {} }}))",
        serde_json::Value::from(token_in),
        serde_json::Value::from(detail)
    );
    let _ = view.evaluate_script(&js);
}

fn nav_allowed(url: &str, allow_file: &Cell<bool>) -> bool {
    let scheme = url.split(':').next().unwrap_or("").to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" | "about" | "blob" | "data" => true,
        "file" => allow_file.get(),
        _ => false,
    }
}

/// The scheme of a link, in lower case; empty when it has none.
fn scheme_of(url: &str) -> String {
    url.split_once(':').map(|(scheme, _)| scheme.to_ascii_lowercase()).unwrap_or_default()
}

/// Links that belong to another app and are always passed on. The `apps` setting adds more.
fn is_external(url: &str) -> bool {
    matches!(scheme_of(url).as_str(), "mailto" | "tel" | "sms" | "facetime")
}

/// Whether a link is safe to hand to another program: nothing but plain URL characters, so
/// no quote, space or backtick can be read as part of a command line further down.
fn is_plain_url(url: &str) -> bool {
    !url.is_empty()
        && url.len() <= 2000
        && url.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&()*+,;=%".contains(&b))
}

/// The host of a web page, in lower case.
fn host_of(url: &str) -> Option<String> {
    let url = ::url::Url::parse(url).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.host_str().map(str::to_ascii_lowercase)).flatten()
}

fn is_file(url: &str) -> bool {
    url.len() >= 5 && url[..5].eq_ignore_ascii_case("file:")
}

pub struct Browser {
    pub window: Rc<Window>,
    proxy: EventLoopProxy<UserEvent>,
    /// Kept alive for the UI view.
    _ui_context: WebContext,
    /// One web context per space: each space is its own identity, with its own cookies,
    /// logins and site storage. Created when the space first opens a page.
    contexts: Vec<Option<WebContext>>,
    #[cfg(target_os = "linux")]
    fixed: gtk::Fixed,
    ui: WebView,
    store: Store,
    incognito: bool,
    mac: bool,

    spaces: Vec<Space>,
    si: usize,
    /// The id the next tab gets. Shared with the view handlers, which make pop-up tabs.
    next_id: Rc<Cell<u64>>,
    closed: Vec<(String, usize)>,
    /// Id of the tab whose view is on screen.
    shown: Option<u64>,
    /// The same, readable from web view callbacks.
    shown_cell: Rc<Cell<Option<u64>>>,
    /// The same for handlers that must be thread-safe; 0 when no tab is on screen.
    shown_shared: std::sync::Arc<std::sync::atomic::AtomicU64>,

    engine: KeyEngine,
    leader: Leader,
    chord_list: Vec<String>,
    shortcuts: HashMap<String, Vec<String>>,
    leader_label: String,
    token_out: String,
    token_in: String,

    overlay: Overlay,
    seq: u32,
    ui_height: f64,
    which_visible: bool,
    which_at: Option<Instant>,
    find_matches: i64,
    find_index: i64,
    notice: String,
    notice_until: Option<Instant>,
    save_at: Option<Instant>,
    /// When a link was last handed to another app.
    external_at: Option<Instant>,
    /// When a link for an app that is not allowed was last explained in the bar.
    external_hint_at: Option<Instant>,
    /// A space whose pages are to be loaded again, and when (after signing it out).
    reload_space_at: Option<(Instant, usize)>,
    /// When to look again for loads that failed without the engine saying so.
    pending_at: Option<Instant>,
    /// When to ask the pop-up tabs again whether their page closed its window. None while
    /// there are no pop-up tabs.
    popup_at: Option<Instant>,
    #[cfg(target_os = "macos")]
    popups: Rc<RefCell<Vec<Popup>>>,
    /// Whether the bar currently takes the place of the macOS title bar.
    #[cfg(target_os = "macos")]
    chromeless: Cell<bool>,
    #[cfg(target_os = "linux")]
    downloads_hooked: [bool; SPACE_COUNT],
    dirty: bool,
    pub quit: bool,
}

impl Browser {
    pub fn new(
        window: Window,
        proxy: EventLoopProxy<UserEvent>,
        store: Store,
        incognito: bool,
        urls: Vec<String>,
        saved: Option<SavedSession>,
    ) -> wry::Result<Self> {
        let mac = cfg!(target_os = "macos");
        #[cfg(target_os = "linux")]
        let fixed = {
            use gtk::prelude::*;
            use tao::platform::unix::WindowExtUnix;
            let fixed = gtk::Fixed::new();
            if let Some(vbox) = window.default_vbox() {
                vbox.pack_start(&fixed, true, true, 0);
            }
            fixed.show_all();
            fixed
        };

        let token_out = token();
        let token_in = token();
        let (engine, leader, chord_list, shortcuts, leader_label) = Self::build_keys(&store, mac);

        let ui_data = if incognito { incognito_dir().join("ui") } else { store_dir(&store).join("web").join("ui") };
        let mut context = WebContext::new(Some(ui_data));
        let ui = {
            let html = UI_HTML.replace("/*CSS*/", UI_CSS).replace("/*JS*/", UI_JS);
            let script = page_script(&token_out, &token_in, true, &chord_list, &leader);
            let ipc = proxy.clone();
            let builder = WebViewBuilder::new_with_web_context(&mut context)
                .with_bounds(rect(0.0, 0.0, 800.0, BAR_HEIGHT))
                .with_html(html)
                .with_initialization_script(script)
                .with_ipc_handler(move |req| {
                    let _ = ipc.send_event(UserEvent::Ipc { src: Src::Ui, body: req.body().clone() });
                })
                // The UI never navigates anywhere.
                .with_navigation_handler(|url| url.starts_with("about:") || url.starts_with("data:text/html"))
                .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
                .with_background_color(BACKGROUND)
                .with_accept_first_mouse(true)
                .with_focused(false);
            #[cfg(target_os = "linux")]
            {
                use wry::WebViewBuilderExtUnix;
                builder.build_gtk(&fixed)?
            }
            #[cfg(not(target_os = "linux"))]
            {
                builder.build_as_child(&window)?
            }
        };

        let mut browser = Browser {
            window: Rc::new(window),
            proxy,
            _ui_context: context,
            contexts: (0..SPACE_COUNT).map(|_| None).collect(),
            #[cfg(target_os = "linux")]
            fixed,
            ui,
            store,
            incognito,
            mac,
            spaces: PALETTE
                .iter()
                .map(|color| Space { name: String::new(), color: (*color).to_string(), tabs: Vec::new(), active: 0 })
                .collect(),
            si: 0,
            next_id: Rc::new(Cell::new(1)),
            closed: Vec::new(),
            shown: None,
            shown_cell: Rc::new(Cell::new(None)),
            shown_shared: Default::default(),
            engine,
            leader,
            chord_list,
            shortcuts,
            leader_label,
            token_out,
            token_in,
            overlay: Overlay::None,
            seq: 0,
            ui_height: BAR_HEIGHT,
            which_visible: false,
            which_at: None,
            find_matches: -1,
            find_index: 0,
            notice: String::new(),
            notice_until: None,
            save_at: None,
            external_at: None,
            external_hint_at: None,
            reload_space_at: None,
            pending_at: None,
            popup_at: None,
            #[cfg(target_os = "macos")]
            popups: Default::default(),
            #[cfg(target_os = "macos")]
            chromeless: Cell::new(false),
            #[cfg(target_os = "linux")]
            downloads_hooked: [false; SPACE_COUNT],
            dirty: true,
            quit: false,
        };
        if let Some(saved) = saved {
            browser.restore(saved);
        }
        for url in urls {
            browser.open_url(&url);
        }
        browser.show();
        Ok(browser)
    }

    fn build_keys(store: &Store, mac: bool) -> (KeyEngine, Leader, Vec<String>, HashMap<String, Vec<String>>, String) {
        let settings = &store.settings;
        let chords = keymap::build_chords(&settings.keys, mac);
        let tree = keymap::build_tree(&settings.leader_keys);
        let leader = keys::parse_leader(&settings.leader, mac);
        let leader_label = match &leader {
            Leader::Tap(code) => {
                let name = code.trim_end_matches("Left").to_lowercase();
                match (mac, name.as_str()) {
                    (true, "alt") => "opt".to_string(),
                    (true, "meta") => "cmd".to_string(),
                    (_, "control") => "ctrl".to_string(),
                    _ => name,
                }
            }
            Leader::Chord(chord) => keys::display_chord(chord, mac).to_lowercase(),
        };
        let mut chord_list: Vec<String> = chords.keys().cloned().collect();
        chord_list.sort();
        let shortcuts = keymap::shortcut_index(&chords, &tree, &leader_label, mac);
        (KeyEngine::new(chords, tree), leader, chord_list, shortcuts, leader_label)
    }

    // ---------------------------------------------------------------- state

    /// The active tab. The space on screen always holds at least one tab.
    fn tab(&mut self) -> &mut Tab {
        if self.spaces[self.si].tabs.is_empty() {
            self.add_tab(BLANK, self.si, 0, true);
        }
        let space = &mut self.spaces[self.si];
        space.active = space.active.min(space.tabs.len() - 1);
        &mut space.tabs[space.active]
    }

    fn active_id(&mut self) -> u64 {
        self.tab().id
    }

    fn locate(&self, id: u64) -> Option<(usize, usize)> {
        self.spaces.iter().enumerate().find_map(|(si, s)| s.tabs.iter().position(|t| t.id == id).map(|i| (si, i)))
    }

    fn tab_by_id(&mut self, id: u64) -> Option<&mut Tab> {
        let (si, i) = self.locate(id)?;
        Some(&mut self.spaces[si].tabs[i])
    }

    /// The view on screen, if any.
    fn view(&self) -> Option<&WebView> {
        let (si, i) = self.locate(self.shown?)?;
        self.spaces[si].tabs[i].view.as_ref()
    }

    fn tell_page(&self, detail: &str) {
        if let Some(view) = self.view() {
            tell(view, &self.token_in, detail);
        }
    }

    // -------------------------------------------------------------- session

    fn restore(&mut self, saved: SavedSession) {
        for (i, s) in saved.spaces.into_iter().take(SPACE_COUNT).enumerate() {
            self.spaces[i].name = s.name.chars().take(NAME_LIMIT).collect();
            if is_color(&s.color) {
                self.spaces[i].color = s.color.to_lowercase();
            }
            for t in s.tabs {
                if !is_navigable(&t.url) || t.url == BLANK {
                    continue;
                }
                let index = self.spaces[i].tabs.len();
                let id = self.add_tab(&t.url, i, index, false);
                if let Some(tab) = self.tab_by_id(id) {
                    tab.title = t.title;
                    tab.pinned = t.pinned;
                    // A restored local file was opened by the user in an earlier run.
                    tab.allow_file.set(is_file(&tab.url));
                }
            }
            let space = &mut self.spaces[i];
            space.active = s.active.min(space.tabs.len().saturating_sub(1));
        }
        if saved.active < SPACE_COUNT {
            self.si = saved.active;
        }
    }

    /// Write session and history to disk now.
    pub fn flush(&mut self) {
        self.save_at = None;
        if self.incognito {
            if self.quit {
                // Nothing of a private window stays behind.
                let _ = std::fs::remove_dir_all(incognito_dir());
            }
            return;
        }
        let size: LogicalSize<f64> = self.window.inner_size().to_logical(self.window.scale_factor());
        let fullscreen = self.window.fullscreen().is_some();
        let session = SavedSession {
            active: self.si,
            size: if fullscreen { None } else { Some((size.width, size.height)) },
            spaces: self
                .spaces
                .iter()
                .map(|s| {
                    let kept: Vec<&Tab> = s.tabs.iter().filter(|t| t.url != BLANK).collect();
                    let active_id = s.tabs.get(s.active).map(|t| t.id);
                    SavedSpace {
                        name: s.name.clone(),
                        color: s.color.clone(),
                        active: kept.iter().position(|t| Some(t.id) == active_id).unwrap_or(0),
                        tabs: kept
                            .iter()
                            .map(|t| SavedTab { url: t.url.clone(), title: t.title.clone(), pinned: t.pinned })
                            .collect(),
                    }
                })
                .collect(),
        };
        self.store.save_session(&session);
        self.store.flush_history();
    }

    // ----------------------------------------------------------------- tabs

    fn add_tab(&mut self, url: &str, si: usize, index: usize, activate: bool) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.insert_tab(Tab::new(id, url), si, index, activate);
        id
    }

    fn insert_tab(&mut self, tab: Tab, si: usize, index: usize, activate: bool) {
        let space = &mut self.spaces[si];
        let index = index.min(space.tabs.len());
        space.tabs.insert(index, tab);
        if activate {
            space.active = index;
        } else if space.tabs.len() > 1 && index <= space.active {
            space.active += 1;
        }
    }

    fn kit(&self) -> Kit {
        Kit {
            proxy: self.proxy.clone(),
            on_screen: self.shown_cell.clone(),
            may_ask: self.shown_shared.clone(),
            #[cfg(target_os = "macos")]
            window: self.window.clone(),
            #[cfg(target_os = "macos")]
            next_id: self.next_id.clone(),
            #[cfg(target_os = "macos")]
            popups: self.popups.clone(),
        }
    }

    /// Open a URL in a new tab next to the active one of that space.
    fn open_tab(&mut self, url: &str, background: bool, si: usize) -> u64 {
        let space = &self.spaces[si];
        let index = if space.tabs.is_empty() { 0 } else { space.active + 1 };
        let id = self.add_tab(url, si, index, !background);
        if background {
            self.ensure_view(id);
        } else if si == self.si {
            self.show();
        }
        self.update();
        id
    }

    /// Open a URL or file given on the command line.
    pub fn open_url(&mut self, input: &str) {
        let url = resolve_input(input, &self.store.settings.search);
        if !is_navigable(&url) {
            return;
        }
        let reuse = {
            let space = &self.spaces[self.si];
            space.tabs.get(space.active).filter(|t| t.url == BLANK && !t.loading).map(|t| t.id)
        };
        let id = match reuse {
            // Reuse the empty tab instead of leaving it behind.
            Some(id) => id,
            None => {
                let index = self.spaces[self.si].tabs.len();
                self.add_tab(BLANK, self.si, index, true)
            }
        };
        if let Some(tab) = self.tab_by_id(id) {
            tab.url = url.clone();
            if is_file(&url) {
                tab.allow_file.set(true);
            }
            if let Some(view) = &tab.view {
                let _ = view.load_url(&url);
                tab.pending_since = Some(Instant::now());
                tab.loading = true;
            }
        }
        self.watch_pending();
        if self.shown.is_some() {
            self.show();
        }
    }

    /// Addresses from a later launch or from another app; also brings the window forward.
    pub fn open_urls(&mut self, urls: &[String]) {
        for url in urls {
            self.open_url(url);
        }
        self.window.set_minimized(false);
        self.window.set_focus();
        self.focus_current();
    }

    /// A page wants another app to handle a link (mail, phone).
    pub fn on_external(&mut self, tab: u64, url: &str) {
        // Only for the tab on screen, and not in a burst: a page must not be able to
        // start other apps behind the user's back.
        let recent = self.external_at.is_some_and(|at| at.elapsed() < Duration::from_secs(2));
        let scheme = scheme_of(url);
        if self.shown != Some(tab) || !crate::store::is_app_scheme(&scheme) {
            return;
        }
        if !is_external(url) && !self.store.settings.apps.contains(&scheme) {
            // Say why nothing happened, and how to change it. This has its own, slower limit:
            // a frame probing for apps must neither fill the bar nor hold back a real link.
            if self.external_hint_at.is_some_and(|at| at.elapsed() < Duration::from_secs(10)) {
                return;
            }
            self.external_hint_at = Some(Instant::now());
            self.flash(&format!("{scheme} links are not opened; add \"{scheme}\" to apps in the settings to allow them"));
            return;
        }
        if recent {
            return;
        }
        if !is_plain_url(url) {
            self.flash("that link has unusual characters and was not opened");
            return;
        }
        self.external_at = Some(Instant::now());
        open_externally(std::ffi::OsStr::new(url));
        self.flash(&format!("opened the {scheme} link in its app"));
    }

    fn ensure_view(&mut self, id: u64) {
        let Some((si, i)) = self.locate(id) else { return };
        if self.spaces[si].tabs[i].view.is_some() {
            return;
        }
        let url = self.spaces[si].tabs[i].url.clone();
        let zoom = self.spaces[si].tabs[i].zoom;
        let channel = self.spaces[si].tabs[i].channel;
        let allow_file = self.spaces[si].tabs[i].allow_file.clone();
        let script = page_script(&self.token_out, &self.token_in, false, &self.chord_list, &self.leader);
        let bounds = self.page_rect();
        let kit = self.kit();
        let ipc = self.proxy.clone();

        let data = store_dir(&self.store);
        let mut builder = if self.incognito {
            WebViewBuilder::new().with_incognito(true)
        } else {
            // Windows and Linux keep each space's data in its own directory.
            let context = self.contexts[si]
                .get_or_insert_with(|| WebContext::new(Some(data.join("web").join(format!("space-{}", si + 1)))));
            WebViewBuilder::new_with_web_context(context)
        };
        // macOS has no data directories; it keeps one named store per space instead.
        #[cfg(target_os = "macos")]
        if !self.incognito {
            use wry::WebViewBuilderExtDarwin;
            builder = builder.with_data_store_identifier(space_store_id(&data, si));
        }
        // On Linux the download handlers are added once per space (see `Kit::dress`).
        #[cfg(target_os = "linux")]
        let hook_downloads = !std::mem::replace(&mut self.downloads_hooked[si], true);
        #[cfg(not(target_os = "linux"))]
        let hook_downloads = true;
        builder = kit
            .dress(builder, id, bounds, allow_file, hook_downloads)
            // Main frame only: the script carries the secret, and a page controls its subframes.
            .with_initialization_script(script)
            .with_ipc_handler(move |req| {
                let _ = ipc.send_event(UserEvent::Ipc { src: Src::Tab(channel), body: req.body().clone() });
            });
        builder = if url == BLANK { builder.with_html(BLANK_HTML) } else { builder.with_url(&url) };

        #[cfg(target_os = "linux")]
        let built = {
            use wry::WebViewBuilderExtUnix;
            builder.build_gtk(&self.fixed)
        };
        #[cfg(not(target_os = "linux"))]
        let built = builder.build_as_child(&*self.window);

        match built {
            Ok(view) => {
                if (zoom - 1.0).abs() > f64::EPSILON {
                    let _ = view.zoom(zoom);
                }
                let tab = &mut self.spaces[si].tabs[i];
                tab.view = Some(view);
                if url == BLANK {
                    tab.own_loads += 1;
                } else {
                    tab.pending_since = Some(Instant::now());
                    tab.loading = true;
                    self.watch_pending();
                }
            }
            Err(err) => {
                eprintln!("null: could not create a web view: {err}");
                self.flash("could not open the page");
            }
        }
    }

    /// Make the active tab the visible page.
    fn show(&mut self) {
        let id = self.active_id();
        self.ensure_view(id);
        if self.shown != Some(id) {
            if let Some(old) = self.view() {
                tell(old, &self.token_in, "capture:0");
                if self.overlay_is_find() {
                    tell(old, &self.token_in, "find:f:");
                }
                if self.engine.mode == Mode::Hint {
                    // A page that is not on screen has nothing left to report.
                    tell(old, &self.token_in, "hint:stop");
                }
                let _ = old.set_visible(false);
            }
            if self.overlay_is_find() {
                self.overlay = Overlay::None;
            }
            self.find_matches = -1;
            self.find_index = 0;
            self.shown = Some(id);
            if self.engine.mode == Mode::Hint {
                // Link labels belong to the page that was left.
                self.engine.reset();
                self.mode_changed();
            }
        }
        self.layout();
        if let Some(view) = self.view() {
            let _ = view.set_visible(true);
        }
        self.focus_current();
        self.sync_capture();
        self.update();
    }

    pub fn focus_current(&self) {
        if self.overlay != Overlay::None {
            let _ = self.ui.focus();
        } else if let Some(view) = self.view() {
            let _ = view.focus();
        }
    }

    fn overlay_is_find(&self) -> bool {
        matches!(self.overlay, Overlay::Find { .. })
    }

    fn activate(&mut self, id: u64) {
        let Some((si, i)) = self.locate(id) else { return };
        self.cancel_modes();
        self.spaces[si].active = i;
        if si != self.si {
            self.go_space(si, true);
        } else {
            self.show();
        }
    }

    fn close_tab(&mut self, id: u64, force: bool) {
        let Some((si, i)) = self.locate(id) else { return };
        if self.spaces[si].tabs[i].pinned && !force {
            self.flash("tab is pinned");
            return;
        }
        if self.shown == Some(id) {
            self.cancel_modes();
            self.shown = None;
        }
        let tab = self.spaces[si].tabs.remove(i);
        if tab.url != BLANK && !self.incognito {
            self.closed.push((tab.url.clone(), si));
            if self.closed.len() > CLOSED_LIMIT {
                self.closed.remove(0);
            }
        }
        drop(tab); // destroys the web view
        let space = &mut self.spaces[si];
        if i < space.active {
            space.active -= 1;
        }
        space.active = space.active.min(space.tabs.len().saturating_sub(1));
        if si == self.si {
            self.show(); // refills an empty space with a blank tab
        }
        self.update();
    }

    fn navigate(&mut self, url: &str) {
        if !is_navigable(url) {
            return;
        }
        let id = self.active_id();
        let created = self.tab().view.is_none();
        {
            let tab = self.tab();
            tab.url = url.to_string();
            if is_file(url) {
                tab.allow_file.set(true);
            }
            if url == BLANK {
                tab.title.clear();
                tab.committed = BLANK.to_string();
                tab.error = false;
            }
        }
        if created {
            self.ensure_view(id);
        } else {
            let tab = self.tab();
            if let Some(view) = &tab.view {
                let _ = if url == BLANK { view.load_html(BLANK_HTML) } else { view.load_url(url) };
                if url == BLANK {
                    tab.own_loads += 1;
                }
            }
            if url != BLANK {
                tab.pending_since = Some(Instant::now());
                tab.loading = true;
                self.watch_pending();
            }
        }
        self.update();
    }

    // --------------------------------------------------------------- spaces

    /// `quiet`: do not open the palette when the space is empty.
    fn go_space(&mut self, si: usize, quiet: bool) {
        if si >= SPACE_COUNT {
            return;
        }
        if si == self.si {
            self.show();
            return;
        }
        // The leader menu stays open so that next/previous space can be repeated.
        if self.engine.mode == Mode::Hint {
            self.stop_hints();
        }
        if self.overlay != Overlay::None {
            self.close_overlay_state();
        }
        // Do not leave a lone blank tab behind in the space being left.
        let old = &mut self.spaces[self.si];
        if old.tabs.len() == 1 && old.tabs[0].url == BLANK && !old.tabs[0].loading {
            if self.shown == Some(old.tabs[0].id) {
                self.shown = None;
            }
            old.tabs.clear();
            old.active = 0;
        }
        self.si = si;
        let fresh = self.spaces[si].tabs.is_empty();
        self.show();
        if fresh && !quiet {
            self.open_palette("open", "");
        }
    }

    fn step_space(&mut self, delta: isize) {
        let n = SPACE_COUNT as isize;
        let at = |i: isize| (self.si as isize + delta * i).rem_euclid(n) as usize;
        let target = (1..n).map(at).find(|&si| !self.spaces[si].tabs.is_empty()).unwrap_or_else(|| at(1));
        self.go_space(target, false);
    }

    fn move_tab_to_space(&mut self, si: usize) {
        if si >= SPACE_COUNT || si == self.si {
            return;
        }
        let from = &mut self.spaces[self.si];
        if from.tabs.is_empty() {
            return;
        }
        let mut tab = from.tabs.remove(from.active.min(from.tabs.len() - 1));
        from.active = from.active.min(from.tabs.len().saturating_sub(1));
        // The page is loaded again in the new space, under that space's identity: a tab
        // must never carry one customer's login into another customer's space.
        tab.view = None;
        tab.loading = false;
        tab.pending_since = None;
        // The new view is the tab's own: no longer a pop-up, and with its own message
        // handler. Pop-ups this tab opened keep reporting on its old channel, so in that case
        // the new view gets a number nothing else uses.
        tab.popup = false;
        tab.live = false;
        let taken = self.spaces.iter().flat_map(|s| &s.tabs).any(|t| t.channel == tab.id);
        tab.channel = if taken {
            let fresh = self.next_id.get();
            self.next_id.set(fresh + 1);
            fresh
        } else {
            tab.id
        };
        if self.shown == Some(tab.id) {
            self.shown = None;
        }
        let to = &mut self.spaces[si];
        to.tabs.push(tab);
        to.active = to.tabs.len() - 1;
        self.flash(&format!("moved to space {}", si + 1));
        self.show();
    }

    // ----------------------------------------------------------------- keys

    pub fn on_ipc(&mut self, src: Src, body: &str) {
        if src == Src::Ui && body.starts_with('{') {
            match serde_json::from_str::<UiMsg>(body) {
                Ok(msg) => self.on_ui_msg(msg),
                Err(err) => eprintln!("null: bad UI message: {err}"),
            }
            return;
        }
        // Everything else is from a page script and must carry the secret prefix.
        let Some(rest) = body.strip_prefix(self.token_out.as_str()).and_then(|r| r.strip_prefix('|')) else { return };
        let (kind, rest) = rest.split_once('|').unwrap_or((rest, ""));
        if std::env::var_os("NULL_TRACE").is_some() {
            eprintln!("ipc {src:?} {kind} {rest} mode={:?}", self.engine.mode);
        }
        // A page is known by its channel, not its tab: a pop-up shares the message handler of
        // the page that opened it, so the two cannot be told apart here. That gives a page
        // nothing to use. No message can be forged without the secret, which only the page
        // script holds, and the script reports nothing on a page's say-so: keys only for
        // trusted key events, which a view that is not on screen never receives, and link
        // labels and find results only while the host has that view doing them, which it
        // ends when the view leaves the screen.
        let active = self.shown.and_then(|id| self.locate(id)).map(|(si, i)| Src::Tab(self.spaces[si].tabs[i].channel));
        let focused = src == Src::Ui || Some(src) == active;
        match kind {
            "k" if focused => {
                let mut parts = rest.splitn(3, '|');
                let (Some(flags), Some(code), Some(key)) = (parts.next(), parts.next(), parts.next()) else { return };
                let flag = |i: usize| flags.as_bytes().get(i) == Some(&b'1');
                let ev = KeyEv {
                    key: key.to_string(),
                    code: code.to_string(),
                    shift: flag(0),
                    ctrl: flag(1),
                    alt: flag(2),
                    meta: flag(3),
                    repeat: flag(4),
                };
                let text = src == Src::Ui && self.overlay != Overlay::None;
                let out = self.engine.key(&ev, text);
                self.apply(out);
            }
            "leader" if focused => {
                let text = src == Src::Ui && self.overlay != Overlay::None;
                let out = self.engine.leader(text);
                self.apply(out);
            }
            "hint" if Some(src) == active && self.engine.mode == Mode::Hint => {
                if rest == "done" {
                    self.engine.reset();
                    self.mode_changed();
                } else if let Some(url) = rest.strip_prefix("open|") {
                    if is_web_url(url) {
                        self.open_tab(url, true, self.si);
                    }
                }
            }
            "url" => {
                // The message only says "the URL changed"; the address comes from the web view.
                // Every tab on the channel is asked, as any of them may have sent it.
                if let Src::Tab(channel) = src {
                    for tab in self.spaces.iter_mut().flat_map(|s| &mut s.tabs).filter(|t| t.channel == channel) {
                        let actual = tab.view.as_ref().and_then(|v| v.url().ok()).unwrap_or_default();
                        if is_navigable(&actual) && !actual.starts_with("about:") {
                            tab.url = actual;
                        }
                    }
                    self.update();
                }
            }
            "find" if Some(src) == active && self.overlay_is_find() => {
                let (count, index) = rest.split_once('|').unwrap_or((rest, ""));
                self.find_matches = count.parse().unwrap_or(-1);
                self.find_index = index.parse().unwrap_or(0);
                self.update();
            }
            _ => {}
        }
        if matches!(kind, "k" | "leader") {
            self.sync_capture();
        }
    }

    fn apply(&mut self, out: crate::engine::Outcome) {
        if let Some(key) = out.hint_key {
            self.tell_page(&format!("hint:key:{key}"));
        }
        if out.changed {
            self.mode_changed();
        }
        if let Some(Bound { command, arg }) = out.run {
            self.run(command, arg);
        }
    }

    /// Tell the focused views whether to swallow every key (leader menu or link labels active).
    fn sync_capture(&self) {
        let detail = if self.engine.mode == Mode::Normal { "capture:0" } else { "capture:1" };
        tell(&self.ui, &self.token_in, detail);
        self.tell_page(detail);
    }

    /// The leader menu opened, moved or closed: show or hide the labels.
    fn mode_changed(&mut self) {
        if self.engine.mode != Mode::Leader {
            self.which_at = None;
            self.which_visible = false;
        } else if !self.which_visible && self.which_at.is_none() && self.store.settings.labels {
            let delay = self.store.settings.label_delay;
            if delay == 0 {
                self.which_visible = true;
            } else {
                self.which_at = Some(Instant::now() + Duration::from_millis(delay));
            }
        }
        self.sync_capture();
        self.layout();
        self.update();
    }

    /// Leave leader and hint mode.
    pub fn cancel_modes(&mut self) {
        let was_hint = self.engine.mode == Mode::Hint;
        if !self.engine.reset() {
            return;
        }
        if was_hint {
            self.tell_page("hint:stop");
        }
        self.sync_capture();
        self.mode_changed();
    }

    fn start_hints(&mut self, new_tab: bool) {
        if self.view().is_none() || self.tab().url == BLANK {
            return;
        }
        self.engine.enter_hint();
        if let Some(view) = self.view() {
            let _ = view.focus();
        }
        self.tell_page(if new_tab { "hint:start:1" } else { "hint:start:0" });
        self.sync_capture();
        self.mode_changed();
    }

    fn stop_hints(&mut self) {
        if self.engine.mode == Mode::Hint {
            self.engine.reset();
        }
        self.tell_page("hint:stop");
        self.sync_capture();
        self.mode_changed();
    }

    // ------------------------------------------------------------- overlays

    fn open_palette(&mut self, mode: &str, initial: &str) {
        self.cancel_modes();
        self.close_overlay_state();
        self.seq += 1;
        self.overlay = Overlay::Palette { mode: mode.to_string(), initial: initial.to_string(), seq: self.seq };
        self.layout();
        self.focus_current();
        self.update();
    }

    fn open_find(&mut self) {
        if self.view().is_none() {
            return;
        }
        self.cancel_modes();
        self.seq += 1;
        self.overlay = Overlay::Find { seq: self.seq };
        self.find_matches = -1;
        self.find_index = 0;
        self.layout();
        self.focus_current();
        self.update();
    }

    /// Drop the overlay without touching focus or layout.
    fn close_overlay_state(&mut self) {
        if self.overlay_is_find() {
            self.find_matches = -1;
            self.find_index = 0;
            // Clears the match and gives a previously focused field its caret back.
            self.tell_page("find:f:");
        }
        self.overlay = Overlay::None;
    }

    fn close_overlay(&mut self) {
        self.close_overlay_state();
        self.cancel_modes();
        self.layout();
        self.focus_current();
        self.update();
    }

    fn suggest(&mut self, mode: &str, query: &str) -> Vec<PaletteItem> {
        let q = words(query);
        let matches = |fields: &[&str]| {
            let hay = fields.join(" ").to_lowercase();
            q.iter().all(|w| hay.contains(w.as_str()))
        };
        let current = self.shown;
        let tab_items = |limit: usize| -> Vec<PaletteItem> {
            let mut out = Vec::new();
            for (si, space) in self.spaces.iter().enumerate() {
                for t in &space.tabs {
                    if out.len() >= limit || Some(t.id) == current || !matches(&[&t.title, &t.url]) {
                        continue;
                    }
                    let shown = display_url(&t.url);
                    let name = if space.name.is_empty() { String::new() } else { format!(":{}", space.name) };
                    out.push(PaletteItem {
                        kind: "tab".into(),
                        title: if !t.title.is_empty() {
                            t.title.clone()
                        } else if !shown.is_empty() {
                            shown.clone()
                        } else {
                            "new tab".into()
                        },
                        detail: format!("space {}{name} · {shown}", si + 1),
                        value: t.id.to_string(),
                    });
                }
            }
            out
        };
        match mode {
            "tabs" => tab_items(50),
            "commands" => keymap::COMMANDS
                .iter()
                .filter(|(id, label)| !keymap::is_hidden_command(id) && matches(&[label, id]))
                .map(|(id, label)| PaletteItem {
                    kind: "command".into(),
                    title: (*label).to_string(),
                    detail: self.shortcuts.get(*id).map(|s| s.join("  ·  ")).unwrap_or_default(),
                    value: (*id).to_string(),
                })
                .collect(),
            "bookmarks" | "history" => {
                let hits = if mode == "bookmarks" { self.store.bookmarks(query, 200) } else { self.store.recent(query, 200) };
                hits.into_iter()
                    .map(|hit| {
                        let shown = display_url(&hit.url);
                        PaletteItem {
                            kind: "url".into(),
                            title: if hit.title.is_empty() { shown.clone() } else { hit.title },
                            detail: shown,
                            value: hit.url,
                        }
                    })
                    .collect()
            }
            "open" if !q.is_empty() => {
                let mut out = tab_items(3);
                out.extend(self.store.search(query, 6).into_iter().map(|hit| {
                    let shown = display_url(&hit.url);
                    PaletteItem {
                        kind: "url".into(),
                        title: if hit.title.is_empty() { shown.clone() } else { hit.title },
                        detail: if hit.bookmark { format!("bookmark · {shown}") } else { shown },
                        value: hit.url,
                    }
                }));
                out.truncate(8);
                out
            }
            _ => Vec::new(),
        }
    }

    fn submit(&mut self, mode: &str, text: &str, item: Option<PaletteItem>) {
        self.close_overlay();
        if let Some(item) = item {
            match item.kind.as_str() {
                "tab" => {
                    if let Ok(id) = item.value.parse::<u64>() {
                        self.activate(id);
                    }
                }
                "url" => self.navigate(&item.value),
                "command" => {
                    if let Some(id) = keymap::command_id(&item.value) {
                        if !keymap::is_hidden_command(id) {
                            self.run(id, None);
                        }
                    }
                }
                _ => {
                    let url = resolve_input(&item.value, &self.store.settings.search);
                    self.navigate(&url);
                }
            }
            return;
        }
        match mode {
            "open" if !text.trim().is_empty() => {
                let url = resolve_input(text, &self.store.settings.search);
                self.navigate(&url);
            }
            "rename" => {
                self.spaces[self.si].name = text.trim().chars().take(NAME_LIMIT).collect();
                self.update();
            }
            "clear-space" | "clear-history" if !text.trim().eq_ignore_ascii_case("clear") => {
                self.flash("nothing was cleared");
            }
            "clear-space" => self.clear_space(),
            "clear-history" => {
                self.store.clear_history();
                self.closed.clear();
                self.flash("history cleared");
            }
            _ => {}
        }
    }

    /// Sign the current space out of everything: remove its cookies and site data, then
    /// load its pages again.
    fn clear_space(&mut self) {
        let si = self.si;
        let id = self.active_id();
        self.ensure_view(id);
        // Every view of a space shares one data store, so clearing through one clears all.
        let cleared = self.view().is_some_and(|view| view.clear_all_browsing_data().is_ok());
        if !cleared {
            self.flash("could not clear this space");
            return;
        }
        // Deleting is asynchronous in every engine. Reloading at once could send the old
        // cookie and get a fresh one back, so the reload waits a moment.
        self.reload_space_at = Some((Instant::now() + Duration::from_millis(900), si));
        self.flash(&format!("space {} signed out", si + 1));
    }

    /// What pressing Enter in a plain text palette does (used by the smoke test).
    pub fn confirm_palette(&mut self, mode: &str, text: &str) {
        self.submit(mode, text, None);
    }

    fn on_ui_msg(&mut self, msg: UiMsg) {
        match msg {
            UiMsg::Ready => self.push_state(),
            UiMsg::Height { px } => {
                if !px.is_finite() {
                    return;
                }
                let height = px.max(0.0).round();
                if (height - self.ui_height).abs() >= 0.5 {
                    self.ui_height = height;
                    self.layout();
                }
            }
            UiMsg::Close => {
                if self.overlay != Overlay::None {
                    self.close_overlay();
                } else {
                    self.cancel_modes();
                    self.focus_current();
                }
            }
            UiMsg::Suggest { id, mode, query } => {
                let query: String = query.chars().take(2000).collect();
                let items = self.suggest(&mode, &query);
                let js = format!("window.__nb.suggestions({id}, {})", json!(items));
                let _ = self.ui.evaluate_script(&js);
            }
            UiMsg::Submit { mode, text, item } => {
                if matches!(mode.as_str(), "open" | "tabs" | "commands" | "bookmarks" | "history" | "rename" | "clear-space" | "clear-history") {
                    self.submit(&mode, &text, item);
                }
            }
            UiMsg::Find { text, forward, next } => {
                if !self.overlay_is_find() {
                    return;
                }
                if text.is_empty() {
                    self.find_matches = -1;
                    self.find_index = 0;
                }
                let how = match (next, forward) {
                    (false, _) => 's',
                    (true, true) => 'f',
                    (true, false) => 'b',
                };
                self.tell_page(&format!("find:{how}:{text}"));
                self.update();
            }
            UiMsg::Drag => {
                let _ = self.window.drag_window();
            }
            UiMsg::SelectTab { id } => self.activate(id),
            UiMsg::CloseTab { id } => self.close_tab(id, false),
            UiMsg::SelectSpace { n } => {
                if (1..=SPACE_COUNT).contains(&n) {
                    self.go_space(n - 1, false);
                }
            }
        }
    }

    // --------------------------------------------------------- view events

    pub fn on_title(&mut self, id: u64, title: String) {
        let Some(tab) = self.tab_by_id(id) else { return };
        if tab.url == BLANK || tab.error {
            return;
        }
        tab.title = title;
        let (url, title) = (tab.url.clone(), tab.title.clone());
        self.store.set_title(&url, &title);
        self.update();
    }

    pub fn on_load(&mut self, id: u64, finished: bool, url: String) {
        if std::env::var_os("NULL_TRACE").is_some() {
            eprintln!("load tab {id} finished={finished} {url}");
        }
        let shown = self.shown == Some(id);
        let site_zoom = self.store.site_zoom(&url);
        let Some(tab) = self.tab_by_id(id) else { return };
        tab.live = true;
        // Our own blank and error documents report as about:blank, or as a data: address on Windows.
        let own = tab.own_loads > 0 && (url.starts_with("about:") || url.starts_with("data:text/html"));
        let real = !own && is_navigable(&url) && !url.starts_with("about:");
        if own {
            // A blank or error document of our own. It can finish after the next address
            // was already requested, so it says nothing about that request.
            if finished {
                tab.own_loads -= 1;
                if tab.pending_since.is_none() {
                    tab.loading = false;
                }
                self.update();
            }
            return;
        }
        if !real && tab.pending_since.is_some() && tab.url != BLANK {
            // The engine answered a refused address with an empty document.
            if finished {
                self.show_error(id);
            }
            return;
        }
        tab.loading = !finished;
        tab.pending_since = None;
        if real {
            tab.error = false;
            tab.committed = url.clone();
            // Whatever blank document was still loading has been replaced.
            tab.own_loads = 0;
        }
        if real {
            // Zoom belongs to the site, so a tab that moves to another site changes level.
            let wanted = site_zoom;
            if (tab.zoom - wanted).abs() > 0.001 {
                tab.zoom = wanted;
                if let Some(view) = &tab.view {
                    let _ = view.zoom(wanted);
                }
            }
        }
        if real && tab.url != url {
            tab.url = url.clone();
            if !finished {
                tab.title.clear();
            }
        }
        let title = tab.title.clone();
        if real && finished {
            self.store.add_visit(&url, &title);
        }
        if shown && !finished {
            // A new document: link labels and find results are gone.
            self.find_matches = -1;
            self.find_index = 0;
            if self.engine.mode == Mode::Hint {
                self.engine.reset();
                self.mode_changed();
            }
        }
        if shown {
            // A new document starts with capture off; tell it at commit and again when loaded.
            self.sync_capture();
        }
        self.update();
    }

    /// Make `tick` look for loads that failed. Only macOS needs it: WebKit there reports
    /// nothing when a load fails before it commits, and shows no error page of its own.
    fn watch_pending(&mut self) {
        if cfg!(target_os = "macos") && self.pending_at.is_none() {
            self.pending_at = Some(Instant::now() + Duration::from_millis(300));
        }
    }

    fn check_pending(&mut self) {
        let mut failed = Vec::new();
        let mut waiting = false;
        for space in &self.spaces {
            for tab in &space.tabs {
                let Some(since) = tab.pending_since else { continue };
                let stopped = tab.view.as_ref().is_some_and(|view| !view_is_loading(view));
                if std::env::var_os("NULL_TRACE").is_some() {
                    eprintln!("pending tab {} stopped={stopped} view={}", tab.id, tab.view.is_some());
                }
                // A view that has not finished the blank document it started with is still
                // bringing up its engine process (slow on a busy machine, and "not loading"
                // until it is up), so its silence says nothing about the address yet. Ten
                // seconds of that is a failure all the same.
                let waited = since.elapsed();
                let ready = tab.own_loads == 0 || waited > Duration::from_secs(10);
                if stopped && ready && waited > Duration::from_millis(250) {
                    failed.push(tab.id);
                } else {
                    waiting = true;
                }
            }
        }
        for id in failed {
            self.show_error(id);
        }
        self.pending_at = waiting.then(|| Instant::now() + Duration::from_millis(300));
    }

    /// Replace the page with a short note saying the address could not be opened.
    fn show_error(&mut self, id: u64) {
        let Some(tab) = self.tab_by_id(id) else { return };
        tab.pending_since = None;
        tab.loading = false;
        tab.error = true;
        tab.title = "cannot open page".to_string();
        if let Some(view) = &tab.view {
            let _ = view.load_html(&error_html(&tab.url));
            tab.own_loads += 1;
        }
        self.update();
    }

    pub fn on_new_window(&mut self, opener: u64, url: String) {
        // Web content may only open web pages, never file: or data:.
        if !is_web_url(&url) {
            return;
        }
        let Some((si, _)) = self.locate(opener) else { return };
        // A tab the user is not looking at must not steal the view.
        let background = self.shown != Some(opener);
        self.open_tab(&url, background, si);
    }

    /// Make tabs of the pop-up views that pages have opened since the last call.
    #[cfg(target_os = "macos")]
    pub fn on_popup(&mut self) {
        let waiting: Vec<Popup> = self.popups.borrow_mut().drain(..).collect();
        for popup in waiting {
            // The opener was closed in the meantime: the view goes with it.
            let Some((si, i)) = self.locate(popup.opener) else { continue };
            let channel = self.spaces[si].tabs[i].channel;
            // A tab the user is not looking at must not steal the view.
            let front = self.shown == Some(popup.opener);
            let blank = is_blank(&popup.url);
            let mut tab = Tab::new(popup.id, if blank { BLANK } else { &popup.url });
            tab.view = Some(popup.view);
            tab.allow_file = popup.allow_file;
            tab.channel = channel;
            tab.popup = true;
            if !blank {
                // The engine is loading the address already.
                tab.pending_since = Some(Instant::now());
                tab.loading = true;
            }
            self.insert_tab(tab, si, i + 1, front);
            self.watch_pending();
            if front {
                self.show();
            }
            if self.popup_at.is_none() {
                self.popup_at = Some(Instant::now() + POPUP_POLL);
            }
            self.update();
        }
    }

    /// Ask every pop-up tab whether its page has closed its window: a sign-in window does
    /// when it is done, and the engine does not say so on its own. The answers come back as
    /// `UserEvent::PopupClosed`. A page can fake the answer, and gains nothing a call to
    /// `window.close()` would not give it.
    #[cfg(target_os = "macos")]
    fn poll_popups(&mut self) {
        let mut any = false;
        for tab in self.spaces.iter().flat_map(|s| &s.tabs).filter(|t| t.popup) {
            any = true;
            // Before its first load a view only queues scripts, and would never answer.
            let Some(view) = tab.view.as_ref().filter(|_| tab.live) else { continue };
            let (proxy, id) = (self.proxy.clone(), tab.id);
            let _ = view.evaluate_script_with_callback("window.closed", move |answer| {
                if answer == "true" {
                    let _ = proxy.send_event(UserEvent::PopupClosed { tab: id });
                }
            });
        }
        // No pop-up tabs, no timer: an idle browser does nothing at all.
        self.popup_at = any.then(|| Instant::now() + POPUP_POLL);
    }

    #[cfg(not(target_os = "macos"))]
    fn poll_popups(&mut self) {
        self.popup_at = None;
    }

    /// The page in a pop-up tab closed its window, so the tab goes too.
    #[cfg(target_os = "macos")]
    pub fn on_popup_closed(&mut self, id: u64) {
        if self.tab_by_id(id).is_some_and(|tab| tab.popup) {
            self.close_tab(id, true);
        }
    }

    pub fn on_download(&mut self, tab: Option<u64>, name: &str, done: bool, ok: bool) {
        if let Some(tab) = tab.or(self.shown).and_then(|id| self.tab_by_id(id)) {
            if !done && tab.pending_since.take().is_some() {
                // The address was a download, not a page: show what is still on screen.
                tab.url = tab.committed.clone();
                tab.loading = false;
            }
        }
        let message = match (done, ok) {
            (false, _) => format!("downloading {name}"),
            (true, true) => format!("saved {name}"),
            (true, false) => format!("download failed: {name}"),
        };
        self.flash(&message);
    }

    // ------------------------------------------------------------- commands

    pub fn run(&mut self, command: &str, arg: Option<u32>) {
        let si = self.si;
        let id = self.active_id();
        match command {
            "tab.new" => {
                self.open_tab(BLANK, false, si);
                self.open_palette("open", "");
            }
            "tab.close" => self.close_tab(id, false),
            "tab.reopen" => {
                let Some((url, space)) = self.closed.pop() else {
                    self.flash("no closed tab");
                    return;
                };
                self.cancel_modes();
                if self.overlay != Overlay::None {
                    self.close_overlay();
                }
                if space != si {
                    // Add the tab first so the space is not empty when it is shown.
                    let index = self.spaces[space].tabs.len();
                    self.add_tab(&url, space, index, true);
                    self.go_space(space, true);
                } else {
                    self.open_tab(&url, false, si);
                }
            }
            "tab.next" | "tab.prev" => {
                let space = &mut self.spaces[si];
                let n = space.tabs.len();
                if n < 2 {
                    return;
                }
                space.active = (space.active + if command == "tab.next" { 1 } else { n - 1 }) % n;
                self.show();
            }
            "tab.go" => {
                let Some(n) = arg.filter(|n| *n >= 1) else { return };
                let space = &mut self.spaces[si];
                // As in other browsers, 9 means the last tab.
                let index = if n >= 9 { space.tabs.len() - 1 } else { n as usize - 1 };
                if index >= space.tabs.len() {
                    return;
                }
                space.active = index;
                self.cancel_modes();
                self.show();
            }
            "tab.duplicate" => {
                let url = self.tab().url.clone();
                if url != BLANK {
                    let new = self.open_tab(&url, false, si);
                    if let Some(tab) = self.tab_by_id(new) {
                        tab.allow_file.set(is_file(&url));
                    }
                }
            }
            "tab.pin" => {
                let tab = self.tab();
                tab.pinned = !tab.pinned;
                let pinned = tab.pinned;
                self.flash(if pinned { "pinned" } else { "unpinned" });
            }
            "tab.closeOthers" => {
                let others: Vec<u64> =
                    self.spaces[si].tabs.iter().filter(|t| t.id != id && !t.pinned).map(|t| t.id).collect();
                for other in others {
                    self.close_tab(other, false);
                }
            }
            "tab.moveLeft" | "tab.moveRight" => {
                let space = &mut self.spaces[si];
                let i = space.active;
                let j = if command == "tab.moveRight" { i + 1 } else { i.wrapping_sub(1) };
                if j >= space.tabs.len() {
                    return;
                }
                space.tabs.swap(i, j);
                space.active = j;
                self.update();
            }
            "tab.toSpace" => {
                if let Some(n) = arg.filter(|n| *n >= 1) {
                    self.move_tab_to_space(n as usize - 1);
                }
            }
            "nav.back" => {
                if let Some(view) = self.view() {
                    if view.can_go_back().unwrap_or(false) {
                        let _ = view.go_back();
                    }
                }
            }
            "nav.forward" => {
                if let Some(view) = self.view() {
                    if view.can_go_forward().unwrap_or(false) {
                        let _ = view.go_forward();
                    }
                }
            }
            "nav.reload" | "nav.hardReload" => {
                if self.tab().error {
                    let url = self.tab().url.clone();
                    self.navigate(&url);
                } else if let Some(view) = self.view() {
                    let _ = view.reload();
                }
            }
            "nav.stop" => {
                if let Some(view) = self.view() {
                    let _ = view.evaluate_script("window.stop()");
                }
            }
            "nav.home" => {
                let home = self.store.settings.home.clone();
                let url = if home.is_empty() { BLANK.to_string() } else { resolve_input(&home, &self.store.settings.search) };
                self.navigate(&url);
            }
            "palette.open" => self.open_palette("open", ""),
            "palette.edit" => {
                let url = self.tab().url.clone();
                self.open_palette("open", if url == BLANK { "" } else { &url });
            }
            "palette.tabs" => self.open_palette("tabs", ""),
            "palette.commands" => self.open_palette("commands", ""),
            "palette.bookmarks" => self.open_palette("bookmarks", ""),
            "palette.history" => self.open_palette("history", ""),
            // Both ask for the word "clear" before doing anything.
            "space.clear" => self.open_palette("clear-space", ""),
            "history.clear" => self.open_palette("clear-history", ""),
            "find.open" => self.open_find(),
            "hint.open" => self.start_hints(false),
            "hint.newtab" => self.start_hints(true),
            "hint.stop" => self.stop_hints(),
            "overlay.close" => self.close_overlay(),
            "space.go" => {
                if let Some(n) = arg.filter(|n| *n >= 1) {
                    self.go_space(n as usize - 1, false);
                }
            }
            "space.next" => self.step_space(1),
            "space.prev" => self.step_space(-1),
            "space.color" => {
                let space = &mut self.spaces[si];
                let at = PALETTE.iter().position(|c| *c == space.color).unwrap_or(si);
                space.color = PALETTE[(at + 1) % PALETTE.len()].to_string();
                self.update();
            }
            "space.rename" => {
                let name = self.spaces[si].name.clone();
                self.open_palette("rename", &name);
            }
            "view.zoomIn" => self.zoom(1),
            "view.zoomOut" => self.zoom(-1),
            "view.zoomReset" => self.set_zoom(1.0),
            "view.fullscreen" => {
                let on = self.window.fullscreen().is_some();
                self.window.set_fullscreen(if on { None } else { Some(Fullscreen::Borderless(None)) });
            }
            "view.bar" => {
                let next = match self.store.settings.bar.as_str() {
                    "top" => "bottom",
                    "bottom" => "hidden",
                    _ => "top",
                };
                self.store.settings.bar = next.to_string();
                self.save_settings();
                self.layout();
                self.update();
            }
            "view.devtools" => {
                if let Some(view) = self.view() {
                    if view.is_devtools_open() {
                        view.close_devtools();
                    } else {
                        view.open_devtools();
                    }
                }
            }
            "page.print" => {
                if let Some(view) = self.view() {
                    let _ = view.print();
                }
            }
            "url.copy" => {
                let url = self.tab().url.clone();
                let ok = arboard::Clipboard::new().and_then(|mut c| c.set_text(url)).is_ok();
                self.flash(if ok { "copied URL" } else { "could not reach the clipboard" });
            }
            "url.paste" => {
                let text = arboard::Clipboard::new().and_then(|mut c| c.get_text()).unwrap_or_default();
                let text = text.trim();
                if !text.is_empty() {
                    let url = resolve_input(text, &self.store.settings.search);
                    self.navigate(&url);
                }
            }
            "bookmark.toggle" => {
                let (url, title) = {
                    let tab = self.tab();
                    (tab.url.clone(), tab.title.clone())
                };
                if !is_web_url(&url) {
                    return;
                }
                if self.incognito {
                    self.flash("no bookmarks in incognito");
                    return;
                }
                let added = self.store.toggle_bookmark(&url, &title);
                self.flash(if added { "bookmarked" } else { "bookmark removed" });
            }
            "settings.labels" => {
                self.store.settings.labels = !self.store.settings.labels;
                let on = self.store.settings.labels;
                if self.save_settings() {
                    self.flash(if on { "key labels on" } else { "key labels off" });
                }
            }
            "settings.edit" => open_externally(self.store.settings_path().as_os_str()),
            "settings.reload" => self.reload_settings(),
            "app.quit" => self.quit = true,
            _ => {}
        }
    }

    /// Save settings; warn instead when the file on disk is broken and was left alone.
    fn save_settings(&mut self) -> bool {
        let saved = self.store.save_settings();
        if !saved {
            self.flash("settings.json has an error: change not saved");
        }
        saved
    }

    fn reload_settings(&mut self) {
        self.cancel_modes();
        self.store.load_settings();
        let (engine, leader, chord_list, shortcuts, leader_label) = Self::build_keys(&self.store, self.mac);
        self.engine = engine;
        self.leader = leader;
        self.chord_list = chord_list;
        self.shortcuts = shortcuts;
        self.leader_label = leader_label;
        // Pages that are already open get the new key table; new ones get it at creation.
        let cfg = format!("cfg:{}", key_config(&self.chord_list, &self.leader));
        tell(&self.ui, &self.token_in, &cfg);
        for space in &self.spaces {
            for tab in &space.tabs {
                if let Some(view) = &tab.view {
                    tell(view, &self.token_in, &cfg);
                }
            }
        }
        self.layout();
        self.flash("settings reloaded");
    }

    fn zoom(&mut self, direction: i32) {
        let current = self.tab().zoom;
        let next = if direction > 0 {
            ZOOM_STEPS.iter().copied().find(|z| *z > current + 0.01)
        } else {
            ZOOM_STEPS.iter().rev().copied().find(|z| *z < current - 0.01)
        };
        if let Some(next) = next {
            self.set_zoom(next);
        }
    }

    fn set_zoom(&mut self, factor: f64) {
        let tab = self.tab();
        tab.zoom = factor;
        if let Some(view) = &tab.view {
            let _ = view.zoom(factor);
        }
        // The level belongs to the site: remember it, and bring the site's other tabs along.
        let url = tab.url.clone();
        self.store.set_site_zoom(&url, factor);
        self.apply_site_zoom(&url);
        self.update();
    }

    /// Give every tab showing the site of `url` the zoom level remembered for it.
    fn apply_site_zoom(&mut self, url: &str) {
        let Some(site) = host_of(url) else { return };
        let factor = self.store.site_zoom(url);
        for tab in self.spaces.iter_mut().flat_map(|s| s.tabs.iter_mut()) {
            if (tab.zoom - factor).abs() > 0.001 && host_of(&tab.url).as_deref() == Some(site.as_str()) {
                tab.zoom = factor;
                if let Some(view) = &tab.view {
                    let _ = view.zoom(factor);
                }
            }
        }
    }

    /// The page's engine process stopped: load the address again, once.
    pub fn on_crashed(&mut self, id: u64) {
        let shown = self.shown == Some(id);
        let Some(tab) = self.tab_by_id(id) else { return };
        // A page that stops again right away is left alone, or this would never end.
        let again = tab.crashed_at.replace(Instant::now()).is_some_and(|at| at.elapsed() < Duration::from_secs(30));
        let url = tab.url.clone();
        if again || url == BLANK || !is_navigable(&url) {
            if again {
                self.show_error(id);
            }
            return;
        }
        if let Some(view) = &tab.view {
            let _ = view.load_url(&url);
            tab.pending_since = Some(Instant::now());
            tab.loading = true;
        }
        self.watch_pending();
        if shown {
            self.flash("the page stopped working and was loaded again");
        }
        self.update();
    }

    // --------------------------------------------------------------- layout

    fn window_size(&self) -> LogicalSize<f64> {
        self.window.inner_size().to_logical(self.window.scale_factor())
    }

    /// Where the bar is right now. A hidden bar comes back while it has something to say:
    /// a notice, a pending key sequence, link labels, or the find box.
    fn bar(&self) -> &str {
        let setting = self.store.settings.bar.as_str();
        let active = !self.notice.is_empty() || self.engine.mode != Mode::Normal || self.overlay_is_find();
        if setting == "hidden" && active {
            "top"
        } else {
            setting
        }
    }

    fn bar_height(&self) -> f64 {
        if self.bar() == "hidden" {
            0.0
        } else {
            BAR_HEIGHT
        }
    }

    /// macOS: the bar takes the place of the title bar while it is at the top.
    fn wants_chromeless(&self) -> bool {
        cfg!(target_os = "macos") && self.bar() == "top" && self.window.fullscreen().is_none()
    }

    /// Height of the UI view: the bar, or more while a panel is open.
    fn ui_view_height(&self) -> f64 {
        let bar = self.bar_height();
        let expanded = matches!(self.overlay, Overlay::Palette { .. }) || self.which_visible;
        if expanded {
            // The UI reports the height it needs; until it has, fall back to the bar.
            self.ui_height.max(bar).max(1.0).min(self.window_size().height)
        } else {
            bar
        }
    }

    /// Where the page goes. The page keeps its size and slides out of the way of an open
    /// panel, so opening the menu never makes the website re-flow.
    fn page_rect(&self) -> Rect {
        let size = self.window_size();
        let bar = self.bar_height();
        let ui = self.ui_view_height();
        let y = if self.bar() == "bottom" { bar - ui } else { ui };
        rect(0.0, y, size.width, size.height - bar)
    }

    pub fn layout(&self) {
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::WindowExtMacOS;
            let chromeless = self.wants_chromeless();
            if self.chromeless.replace(chromeless) != chromeless {
                self.window.set_titlebar_transparent(chromeless);
                self.window.set_fullsize_content_view(chromeless);
            }
        }
        let size = self.window_size();
        let ui = self.ui_view_height();
        let y = if self.bar() == "bottom" { size.height - ui } else { 0.0 };
        self.place(&self.ui, 0.0, y, size.width, ui);
        let _ = self.ui.set_visible(ui > 0.0);
        if let Some(view) = self.view() {
            let bar = self.bar_height();
            let page_y = if self.bar() == "bottom" { bar - ui } else { ui };
            self.place(view, 0.0, page_y, size.width, size.height - bar);
        }
    }

    /// Position a view inside the window, in logical pixels.
    fn place(&self, view: &WebView, x: f64, y: f64, width: f64, height: f64) {
        // A gtk::Fixed re-applies the position and size it was given whenever it lays out
        // again, so on Linux the container has to be told, not just the widget.
        #[cfg(target_os = "linux")]
        {
            use gtk::prelude::*;
            use wry::WebViewExtUnix;
            let widget = view.webview();
            self.fixed.move_(&widget, x.round() as i32, y.round() as i32);
            widget.set_size_request(width.round() as i32, height.max(0.0).round() as i32);
        }
        let _ = view.set_bounds(rect(x, y, width, height));
    }

    fn flash(&mut self, message: &str) {
        self.notice = message.to_string();
        self.notice_until = if message.is_empty() { None } else { Some(Instant::now() + Duration::from_millis(2500)) };
        self.layout();
        self.update();
    }

    /// Mark the UI as stale and schedule a session save. Cheap to call repeatedly.
    fn update(&mut self) {
        self.dirty = true;
        if self.save_at.is_none() {
            self.save_at = Some(Instant::now() + Duration::from_secs(1));
        }
    }

    /// The next moment `tick` needs to run, if any.
    pub fn next_deadline(&self) -> Option<Instant> {
        [self.which_at, self.notice_until, self.save_at, self.pending_at, self.popup_at, self.reload_space_at.map(|(at, _)| at)]
            .into_iter()
            .flatten()
            .min()
    }

    /// Run due timers and push the UI state if it changed. Called once per event loop turn.
    pub fn tick(&mut self) {
        let now = Instant::now();
        self.shown_cell.set(self.shown);
        self.shown_shared.store(self.shown.unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
        if self.which_at.is_some_and(|at| at <= now) {
            self.which_at = None;
            self.which_visible = self.engine.mode == Mode::Leader;
            self.layout();
            self.dirty = true;
        }
        if self.notice_until.is_some_and(|at| at <= now) {
            self.notice_until = None;
            self.notice.clear();
            self.layout();
            self.dirty = true;
        }
        if self.save_at.is_some_and(|at| at <= now) {
            self.flush();
        }
        if self.pending_at.is_some_and(|at| at <= now) {
            self.check_pending();
        }
        if self.popup_at.is_some_and(|at| at <= now) {
            self.poll_popups();
        }
        if let Some((at, si)) = self.reload_space_at {
            if at <= now {
                self.reload_space_at = None;
                for tab in &mut self.spaces[si].tabs {
                    if let Some(view) = &tab.view {
                        // A tab opened since then is loading with the new identity already;
                        // reloading before its first page arrives would reload the empty
                        // document it started from and drop the address.
                        if tab.url != BLANK && !tab.error && tab.pending_since.is_none() {
                            let _ = view.reload();
                        }
                    }
                }
            }
        }
        if self.dirty {
            self.push_state();
        }
    }

    fn push_state(&mut self) {
        self.dirty = false;
        let state = self.snapshot();
        let title = {
            let tab = self.tab();
            let shown = display_url(&tab.url);
            if !tab.title.is_empty() {
                tab.title.clone()
            } else if !shown.is_empty() {
                shown
            } else {
                "new tab".to_string()
            }
        };
        let _ = self.ui.evaluate_script(&format!("window.__nb && window.__nb.state({})", json!(state)));
        self.window.set_title(&format!("{title} · null"));
    }

    /// Everything the UI needs to draw itself.
    pub fn snapshot(&mut self) -> UiState {
        let active_tab = self.active_id();
        let (url, loading, zoom) = {
            let tab = self.tab();
            (tab.url.clone(), tab.loading, tab.zoom)
        };
        UiState {
            spaces: self
                .spaces
                .iter()
                .enumerate()
                .filter(|(i, s)| !s.tabs.is_empty() || *i == self.si)
                .map(|(i, s)| SpaceState {
                    n: i + 1,
                    name: s.name.clone(),
                    color: s.color.clone(),
                    tabs: s.tabs.len(),
                    active: i == self.si,
                })
                .collect(),
            tabs: self.spaces[self.si]
                .tabs
                .iter()
                .map(|t| TabState {
                    id: t.id,
                    title: t.title.clone(),
                    url: if t.url == BLANK { String::new() } else { t.url.clone() },
                    pinned: t.pinned,
                    loading: t.loading,
                })
                .collect(),
            active_tab,
            bookmarked: self.store.is_bookmarked(&url),
            url: if url == BLANK { String::new() } else { url },
            loading,
            zoom: (zoom * 100.0).round() as u32,
            incognito: self.incognito,
            bar: self.bar().to_string(),
            labels: self.store.settings.labels,
            leader_label: self.leader_label.clone(),
            mode: match self.engine.mode {
                Mode::Normal => "normal",
                Mode::Leader => "leader",
                Mode::Hint => "hint",
            },
            pending: self.engine.path.clone(),
            which: self.which_visible.then(|| keymap::which_items(self.engine.node())),
            overlay: self.overlay.clone(),
            find: FindState { matches: self.find_matches, index: self.find_index },
            notice: self.notice.clone(),
            window_height: self.window_size().height,
            color: self.spaces[self.si].color.clone(),
            // Room for the close, minimise and zoom buttons.
            inset: if self.wants_chromeless() { 70.0 } else { 0.0 },
        }
    }
}

/// Whether the engine is still working on a load.
#[cfg(target_os = "macos")]
fn view_is_loading(view: &WebView) -> bool {
    use wry::WebViewExtMacOS;
    // SAFETY: called on the main thread, where the web view lives.
    unsafe { view.webview().isLoading() }
}

/// Other engines report failures themselves and show their own error page.
#[cfg(not(target_os = "macos"))]
fn view_is_loading(_view: &WebView) -> bool {
    true
}

fn error_html(url: &str) -> String {
    let escape = |text: &str| -> String {
        text.chars()
            .map(|c| match c {
                '&' => "&amp;".to_string(),
                '<' => "&lt;".to_string(),
                '>' => "&gt;".to_string(),
                '"' => "&quot;".to_string(),
                '\'' => "&#39;".to_string(),
                c => c.to_string(),
            })
            .collect()
    };
    format!(
        "<!doctype html><meta charset=\"utf-8\"><title>cannot open page</title>\
         <body style=\"background:#16161a;color:#9a9aa5;font:13px ui-monospace,Menlo,Consolas,monospace;padding:12vh 8vw\">\
         <p style=\"color:#e6e6eb;font-size:15px\">cannot open page</p>\
         <p style=\"word-break:break-all\">{}</p><p style=\"color:#6b6b76\">reload to try again</p></body>",
        escape(url)
    )
}

/// "#rrggbb"
fn is_color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// The name of a space's data store on macOS: stable across runs, and different for every
/// data directory so a test profile never shares logins with the real one.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn space_store_id(data_dir: &std::path::Path, si: usize) -> [u8; 16] {
    // FNV-1a: std's hasher is seeded per process, and this must not change between runs.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in data_dir.to_string_lossy().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut id = *b"\0\0\0\0\0\0\0\0nullspc\0";
    id[..8].copy_from_slice(&hash.to_be_bytes());
    id[15] = si as u8 + 1;
    id
}

/// Scratch folder of a private window; removed when it closes.
pub fn incognito_dir() -> PathBuf {
    std::env::temp_dir().join(format!("null-incognito-{}", std::process::id()))
}

fn store_dir(store: &Store) -> PathBuf {
    store.settings_path().parent().map(PathBuf::from).unwrap_or_default()
}

fn key_config(chords: &[String], leader: &Leader) -> serde_json::Value {
    let leader = match leader {
        Leader::Tap(code) => json!({ "tap": code }),
        Leader::Chord(chord) => json!({ "chord": chord }),
    };
    json!({ "chords": chords, "leader": leader })
}

/// The page script with its configuration baked in (see PROTOCOL.md).
fn page_script(token_out: &str, token_in: &str, ui: bool, chords: &[String], leader: &Leader) -> String {
    let mut cfg = key_config(chords, leader);
    cfg["out"] = json!(token_out);
    cfg["in"] = json!(token_in);
    cfg["ui"] = json!(ui);
    // Windows injects into subframes regardless of what is asked for, so the script checks too.
    format!("(() => {{ if (window.top !== window) return; const CFG = {cfg};\n{PAGE_JS}\n}})();")
}

/// A file name for a download: the suggested one, else the last URL segment.
fn download_name(suggested: &std::path::Path, url: &str) -> String {
    let from_url = || {
        let path = url.split(['?', '#']).next().unwrap_or("");
        path.rsplit('/').next().unwrap_or("").to_string()
    };
    let name = suggested.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(from_url);
    // Never let a name escape the downloads directory.
    let clean: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | '\0') && !c.is_control()).collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    if clean.is_empty() {
        "download".to_string()
    } else {
        clean
    }
}

/// A path in `dir` that does not exist yet: "name.ext", "name (1).ext", ...
fn free_path(dir: &std::path::Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (1..1000).map(|n| dir.join(format!("{stem} ({n}){ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

/// Open a file or link with the system's handler for it. The target is passed as one
/// argument and never through a shell, so nothing in it can be read as a command.
fn open_externally(target: &std::ffi::OsStr) {
    let mut command = if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else if cfg!(target_os = "windows") {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        std::process::Command::new("xdg-open")
    };
    if let Err(err) = command.arg(target).spawn() {
        eprintln!("null: could not open {}: {err}", target.to_string_lossy());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_names_cannot_escape_the_directory() {
        assert_eq!(download_name(&PathBuf::new(), "https://a.example/files/report.pdf?x=1"), "report.pdf");
        assert_eq!(download_name(&PathBuf::from("/tmp/x/../../etc/passwd"), ""), "passwd");
        assert_eq!(download_name(&PathBuf::new(), "https://a.example/"), "download");
        assert_eq!(download_name(&PathBuf::new(), "https://a.example/.."), "download");
        assert!(!download_name(&PathBuf::new(), "https://a.example/a%2Fb\\c").contains('\\'));
    }

    #[test]
    fn free_path_avoids_existing_files() {
        let dir = std::env::temp_dir().join(format!("null-dl-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        assert_eq!(free_path(&dir, "a.txt"), dir.join("a.txt"));
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        assert_eq!(free_path(&dir, "a.txt"), dir.join("a (1).txt"));
        std::fs::write(dir.join("noext"), "x").unwrap();
        assert_eq!(free_path(&dir, "noext"), dir.join("noext (1)"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn navigation_rules() {
        let file = Cell::new(false);
        assert!(nav_allowed("https://a.example/", &file));
        assert!(nav_allowed("about:blank", &file));
        assert!(!nav_allowed("file:///etc/passwd", &file));
        assert!(!nav_allowed("javascript:alert(1)", &file));
        assert!(!nav_allowed("mailto:a@b.example", &file));
        file.set(true);
        assert!(nav_allowed("FILE:///tmp/a.html", &file));
    }

    #[test]
    fn error_page_escapes_the_address() {
        let html = error_html("https://a.example/<script>alert('x')</script>&\"");
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;&amp;&quot;"));
    }

    #[test]
    fn space_stores_are_stable_and_distinct() {
        let dir = std::path::Path::new("/tmp/profile-a");
        assert_eq!(space_store_id(dir, 0), space_store_id(dir, 0));
        assert_ne!(space_store_id(dir, 0), space_store_id(dir, 1));
        assert_ne!(space_store_id(dir, 0), space_store_id(std::path::Path::new("/tmp/profile-b"), 0));
        let all: std::collections::HashSet<_> = (0..SPACE_COUNT).map(|si| space_store_id(dir, si)).collect();
        assert_eq!(all.len(), SPACE_COUNT);
    }

    #[test]
    fn colours_are_validated() {
        assert!(PALETTE.iter().all(|c| is_color(c)));
        assert!(!is_color("red") && !is_color("#12345") && !is_color("#12345g") && !is_color("#1234567"));
        assert!(!is_color("#é2345"));
    }

    #[test]
    fn only_plain_links_reach_other_programs() {
        assert!(is_plain_url("mailto:anna.test@acme.example?subject=Hello%20there&cc=b@c.example"));
        assert!(is_plain_url("tel:+4712345678"));
        for bad in ["mailto:a@b.example --attach /etc/passwd", "mailto:a\"b", "mailto:a`id`", "mailto:a'b", "tel:1\n2", "mailto:å@b.example", ""] {
            assert!(!is_plain_url(bad), "{bad:?}");
        }
        assert!(is_external("MAILTO:a@b.example") && is_external("tel:1") && !is_external("https://a.example"));
        assert_eq!(scheme_of("MSTeams:/l/meetup-join/1"), "msteams");
        assert_eq!(scheme_of("no scheme here"), "");
        assert!(!is_external("msteams:/l/meetup-join/1"));
    }

    #[test]
    fn tokens_are_long_and_differ() {
        let (a, b) = (token(), token());
        assert_eq!(a.len(), 34);
        assert_ne!(a, b);
    }

    #[test]
    fn page_script_embeds_config_without_breaking_out() {
        let script = page_script("out", "in", false, &["Ctrl+T".to_string()], &Leader::Chord("Ctrl+</script>\"".into()));
        assert!(script.starts_with("(() => { if (window.top !== window) return; const CFG = {"));
        assert!(script.contains("\"ui\":false"));
        assert!(script.contains("\\\""));
    }
}
