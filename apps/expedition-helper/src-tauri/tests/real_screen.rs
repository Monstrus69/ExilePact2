//! What Windows alone can tell, without the app.
//!
//! - **The label window**: whether it stands where it was put, that large,
//!   shown and hidden, with every click going through it and the window in
//!   front left there.
//! - **The screen's calls**: each answers; and, when the game is the window in
//!   front, whether it is found, on which scale, and whether a copy of its panel's
//!   place is one.
//!
//! It opens no window but the label window, empty and transparent for a moment,
//! on the displays without the game when that is in front. Copies stay in
//! memory and are only counted. It has to be asked for:
//!
//! `cargo test -p expedition-helper --test real_screen -- --ignored --nocapture`
//!
//! The modules are taken by path, since the library exports only `run`; and a
//! test of its own can load Tauri's windows, which a unit test cannot
//! (`build.rs`).

#![cfg(windows)]

#[path = "../src/displays.rs"]
mod displays;
#[path = "../src/game_window.rs"]
mod game_window;
#[path = "../src/label_window.rs"]
mod label_window;
#[path = "../src/main_thread.rs"]
mod main_thread;
#[path = "../src/screen.rs"]
mod screen;

use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use eh_app::eh_watch::{ListReader as _, PanelReader, PixelRect};
use eh_app::{Client, Screen as _};
use label_window::LabelWindow;
use main_thread::MainThread;
use screen::GameScreen;
use tauri::{WebviewUrl, WindowEvent};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, WindowFromPoint,
    GA_ROOT,
};

/// What the modules take from the library's root.
const LABELS: &str = "labels";

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn at(left: i32, top: i32, (width, height): (i32, i32)) -> PixelRect {
    PixelRect::new(left, top, left + width, top + height)
}

fn place_of(window: isize) -> PixelRect {
    let mut r = RECT::default();
    // SAFETY: a window handle and a local that the call writes.
    assert_ne!(unsafe { GetWindowRect(window as HWND, &mut r) }, 0);
    PixelRect::new(r.left, r.top, r.right, r.bottom)
}

/// The program whose window takes a click there: by the outermost window, since
/// a page's own one belongs to the WebView's process.
fn owner(x: i32, y: i32) -> u32 {
    let mut pid = 0;
    // SAFETY: a point and a local; no window there leaves `pid` 0.
    unsafe {
        let outermost = GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT);
        GetWindowThreadProcessId(outermost, &mut pid)
    };
    pid
}

/// What of the screen's answers is wrong.
fn check_the_screen(screen: &mut GameScreen) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut hold = |what: String, holds: bool| {
        println!("{what}");
        if !holds {
            wrong.push(what);
        }
    };
    let english = screen.reads_english();
    hold(
        format!("the OCR reads English: {english:?}"),
        english.is_ok(),
    );
    let pointer = screen.pointer();
    hold(format!("the pointer: {pointer:?}"), pointer.is_ok());
    let game = screen.game_in_front();
    hold(format!("the game in front: {game:?}"), game.is_ok());
    if let Ok(Some(client)) = game {
        let scale = screen.scale_percent(&client);
        hold(format!("its scale: {scale:?}"), scale.is_ok());
        let areas = PanelReader.areas(client.size()).expect("a size it places");
        for area in [areas.small, areas.list] {
            let copy = screen.copy(&client, area);
            let copy = copy.map(|c| c.map(|i| (i.width, i.height, i.is_black())));
            let size = (area.width() as u32, area.height() as u32, false);
            hold(format!("a copy: {copy:?}"), copy == Ok(Some(size)));
        }
        // As if the game had moved since it was asked for.
        let mut elsewhere: Client = client;
        elsewhere.area.left += 10;
        let copy = screen.copy(&elsewhere, areas.small);
        hold("a copy of another place is none".into(), copy == Ok(None));
    }
    let used = screen.cpu_time();
    hold(format!("this thread's CPU time: {used:?}"), used.is_ok());
    wrong
}

fn check_the_window(labels: &LabelWindow, corners: &[(i32, i32, f64)]) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut hold = |what: &str, holds: bool| {
        if !holds {
            wrong.push(what.to_string());
        }
    };
    // SAFETY: takes nothing.
    let in_front = || unsafe { GetForegroundWindow() } as isize;
    let before = in_front();
    hold("ready", labels.ready() == Ok(()));
    hold("not shown at first", labels.shown_at() == Ok(None));
    // One line without a note, the smallest there is; the usual ones; and
    // seven rows with a note.
    let sizes = [(90, 24), (102, 28), (160, 24), (186, 64), (186, 388)];
    for &(left, top, scale) in corners {
        for size in sizes {
            let case = format!("{size:?} at {left},{top}, scale {scale}");
            let first = at(left + 40, top + 40, size);
            let shown = labels.show(first);
            hold(&format!("{case}: shown: {shown:?}"), shown.is_ok());
            hold(
                &format!("{case}: there"),
                labels.shown_at() == Ok(Some(first)),
            );
            let through = owner(first.left + 10, first.top + 10) != std::process::id();
            hold(&format!("{case}: clicks go through"), through);

            let next = at(left + 60, top + 90, (size.0 + 12, size.1 + 7));
            let moved = labels.move_to(next);
            hold(&format!("{case}: moved: {moved:?}"), moved.is_ok());
            hold(
                &format!("{case}: followed"),
                labels.shown_at() == Ok(Some(next)),
            );
            hold(&format!("{case}: put back"), labels.put_back() == Ok(()));
            hold(
                &format!("{case}: still there"),
                labels.shown_at() == Ok(Some(next)),
            );
            hold(&format!("{case}: hidden"), labels.hide() == Ok(()));
            hold(&format!("{case}: gone"), labels.shown_at() == Ok(None));
        }
    }
    hold("the window in front stays", in_front() == before);
    wrong
}

#[test]
#[ignore = "opens a window on the real screen"]
fn the_label_window_and_the_screens_calls() {
    let mut context: tauri::Context = tauri::generate_context!();
    let windows = &mut context.config_mut().app.windows;
    windows.retain(|w| w.label == LABELS);
    windows[0].url = WebviewUrl::External("about:blank".parse().unwrap());
    let (tell, wrong) = std::sync::mpsc::channel();
    let app = tauri::Builder::default()
        .any_thread()
        .setup(move |app| {
            let labels = Arc::new(LabelWindow::new(app.handle()));
            let main = MainThread::new(app.handle());
            let mut screen = GameScreen::new(main, Arc::clone(&labels));
            let game = game_window::game_in_front();
            let game = game.map(place_of);
            let corners: Vec<_> = app
                .available_monitors()?
                .iter()
                .map(|m| (m.position().x, m.position().y, m.scale_factor()))
                .filter(|&(x, y, _)| {
                    let corner = at(x + 40, y + 40, (400, 500));
                    !game.is_some_and(|g| g.intersects(&corner))
                })
                .collect();
            println!("displays: {corners:?}");
            assert!(!corners.is_empty(), "the game is on every display");
            let app = app.handle().clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(500));
                let mut wrong = check_the_window(&labels, &corners);
                wrong.extend(check_the_screen(&mut screen));
                let _ = tell.send(wrong);
                app.exit(0);
            });
            Ok(())
        })
        .on_window_event(|_, event| {
            if let WindowEvent::ScaleFactorChanged { .. } = event {
                println!("the window came to another scale");
            }
        })
        .build(context)
        .unwrap();
    assert_eq!(app.run_return(|_, _| {}), 0);
    let wrong = wrong.recv().expect("the check ended");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
