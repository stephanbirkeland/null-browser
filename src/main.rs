//! null: a minimal, keyboard-driven browser on the system web engine.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod browser;
mod engine;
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let incognito = args.iter().any(|a| a == "--incognito" || a == "-i");
    let smoke = std::env::var_os("NULL_SMOKE").is_some() || std::env::var_os("NULL_TOUR").is_some();

    let store = Store::new(data_dir(), !incognito);
    let saved = if store.settings.restore { store.load_session() } else { None };
    let (width, height) = saved.as_ref().and_then(|s| s.size).unwrap_or((1280.0, 800.0));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let builder = WindowBuilder::new()
        .with_title("null")
        .with_inner_size(LogicalSize::new(width, height))
        .with_min_inner_size(LogicalSize::new(420.0, 300.0));
    // On macOS the bar takes the place of the title bar (see Browser::layout).
    #[cfg(target_os = "macos")]
    let builder = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder.with_title_hidden(true)
    };
    let window = builder.build(&event_loop).expect("could not create the window");

    #[cfg(target_os = "macos")]
    let _menu = install_menu();

    let mut browser = Browser::new(window, event_loop.create_proxy(), store, incognito, url_args(&args), saved)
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
                UserEvent::Download { tab, name, done, ok } => browser.on_download(tab, &name, done, ok),
            },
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
            Event::LoopDestroyed => browser.flush(),
            _ => {}
        }
        *control_flow = if browser.quit {
            browser.flush();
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
