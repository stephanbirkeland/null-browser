//! null: a minimal, keyboard-driven browser on the system web engine.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod browser;
mod engine;
mod instance;
mod ipc;
mod keymap;
mod keys;
mod smoke;
mod store;
mod url;

use browser::{Browser, UserEvent};
use std::path::PathBuf;
use store::Store;
use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;

/// URLs and files named on the command line; existing paths become file: URLs.
fn url_args(args: &[String]) -> Vec<String> {
    args.iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| {
            let path = PathBuf::from(a);
            match path.canonicalize() {
                Ok(full) if !a.contains("://") => ::url::Url::from_file_path(full).map(String::from).unwrap_or_else(|_| a.clone()),
                _ => a.clone(),
            }
        })
        .collect()
}

fn data_dir() -> PathBuf {
    std::env::var_os("NULL_BROWSER_DATA")
        .map(PathBuf::from)
        .or_else(|| dirs::data_dir().map(|d| d.join("null-browser")))
        .unwrap_or_else(|| PathBuf::from("null-browser-data"))
}

/// macOS needs an Edit menu for copy and paste to work in web views.
#[cfg(target_os = "macos")]
fn install_menu() -> muda::Menu {
    use muda::{Menu, PredefinedMenuItem as Item, Submenu};
    let menu = Menu::new();
    let app = Submenu::new("null", true);
    let edit = Submenu::new("Edit", true);
    let _ = app.append_items(&[&Item::hide(None), &Item::hide_others(None), &Item::separator(), &Item::quit(None)]);
    let _ = edit.append_items(&[
        &Item::undo(None),
        &Item::redo(None),
        &Item::separator(),
        &Item::cut(None),
        &Item::copy(None),
        &Item::paste(None),
        &Item::select_all(None),
    ]);
    let _ = menu.append_items(&[&app, &edit]);
    menu.init_for_nsapp();
    menu
}

const USAGE: &str = "\
null: a minimal, keyboard-driven browser

Usage: null [options] [address or file]...

Options:
  -i, --incognito   private window: no tabs, history or logins are kept
  -V, --version     print the version
  -h, --help        print this help

Tap Alt (Option on macOS) inside the browser to see every key.
Data folder: set NULL_BROWSER_DATA to use another one.";

fn window_icon() -> Option<tao::window::Icon> {
    tao::window::Icon::from_rgba(include_bytes!("../assets/icon/icon-64.rgba").to_vec(), 64, 64).ok()
}

/// A release build is a window app on Windows and starts without a console, so nothing it
/// prints is seen. Borrow the console of the terminal that started it, if there is one.
///
/// Only call this right before printing and exiting: a process attached to a console is
/// ended when that terminal is closed or gets Ctrl+C, which a running browser must not be.
#[cfg(not(all(target_os = "windows", not(debug_assertions))))]
pub(crate) fn attach_console() {}

#[cfg(all(target_os = "windows", not(debug_assertions)))]
pub(crate) fn attach_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    // Fails harmlessly when there is no terminal, or when output already goes somewhere.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        attach_console();
        println!("null {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        attach_console();
        println!("{USAGE}");
        return;
    }
    let incognito = args.iter().any(|a| a == "--incognito" || a == "-i");
    if incognito && cfg!(target_os = "windows") {
        // Without this WebView2 would create a data folder next to the program.
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", browser::incognito_dir().join("webview2"));
    }
    let smoke = std::env::var_os("NULL_SMOKE").is_some() || std::env::var_os("NULL_TOUR").is_some();
    let urls = url_args(&args);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    // One window per profile: a later launch hands its addresses to this one. Private and
    // test windows stay separate.
    let mut instance = if incognito || smoke {
        None
    } else {
        let proxy = event_loop.create_proxy();
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        match instance::claim(&dir, &urls, move |urls| {
            let _ = proxy.send_event(UserEvent::Open(urls));
        }) {
            Some(guard) => Some(guard),
            None => return, // the running instance took over
        }
    };

    let store = Store::new(data_dir(), !incognito);
    let saved = if store.settings.restore { store.load_session() } else { None };
    let (width, height) = saved.as_ref().and_then(|s| s.size).unwrap_or((1280.0, 800.0));

    let builder = WindowBuilder::new()
        .with_title("null")
        .with_inner_size(LogicalSize::new(width, height))
        .with_min_inner_size(LogicalSize::new(420.0, 300.0))
        .with_window_icon(window_icon());
    // On macOS the bar takes the place of the title bar (see Browser::layout).
    #[cfg(target_os = "macos")]
    let builder = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder.with_title_hidden(true)
    };
    let window = builder.build(&event_loop).expect("could not create the window");

    #[cfg(target_os = "macos")]
    let _menu = install_menu();

    let mut browser = Browser::new(window, event_loop.create_proxy(), store, incognito, urls, saved)
        .expect("could not create the web view");
    let mut smoke = smoke.then(smoke::Smoke::new);

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::NewEvents(StartCause::Init) => browser.focus_current(),
            Event::UserEvent(event) => match event {
                UserEvent::Ipc { src, body } => browser.on_ipc(src, &body),
                UserEvent::Title { tab, title } => browser.on_title(tab, title),
                UserEvent::Load { tab, finished, url } => browser.on_load(tab, finished, url),
                UserEvent::NewWindow { tab, url } => browser.on_new_window(tab, url),
                #[cfg(target_os = "macos")]
                UserEvent::Popup => browser.on_popup(),
                #[cfg(target_os = "macos")]
                UserEvent::PopupClosed { tab } => browser.on_popup_closed(tab),
                UserEvent::Open(urls) => browser.open_urls(&urls),
                UserEvent::External { tab, url } => browser.on_external(tab, &url),
                UserEvent::Crashed { tab } => browser.on_crashed(tab),
                UserEvent::Download { tab, name, done, ok } => browser.on_download(tab, &name, done, ok),
            },
            // macOS: a link clicked in another app, or a file dropped on the icon.
            Event::Opened { urls } => {
                let urls: Vec<String> = urls.into_iter().map(String::from).collect();
                browser.open_urls(&urls);
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => browser.layout(),
                WindowEvent::Focused(true) => browser.focus_current(),
                WindowEvent::Focused(false) => browser.cancel_modes(),
                WindowEvent::CloseRequested => browser.quit = true,
                _ => {}
            },
            Event::MainEventsCleared => {
                if let Some(run) = smoke.as_mut() {
                    if let Some(code) = run.step(&mut browser) {
                        browser.flush();
                        std::process::exit(code);
                    }
                }
                browser.tick();
            }
            Event::LoopDestroyed => {
                browser.flush();
                instance.take(); // removes the hand-off file
            }
            _ => {}
        }
        *control_flow = if browser.quit {
            browser.flush();
            instance.take();
            ControlFlow::Exit
        } else if smoke.is_some() {
            ControlFlow::Poll
        } else {
            match browser.next_deadline() {
                Some(at) => ControlFlow::WaitUntil(at),
                None => ControlFlow::Wait,
            }
        };
    });
}
