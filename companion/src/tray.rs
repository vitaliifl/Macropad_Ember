//! The part that always runs: an icon near the clock and one thread that talks to the pad.
use crate::{i18n::{self, tr}, update, config::{self, Config, SETUP_LAYER}, link::Usb, proto, win};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tray_icon::{menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem}, Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, PostThreadMessageW, TranslateMessage, MSG, WM_APP, WM_QUIT};
use windows::Win32::{Foundation::{LPARAM, WPARAM}, System::Threading::GetCurrentThreadId};

pub fn open_settings() {
    if let Ok(e) = std::env::current_exe() {
        let _ = std::process::Command::new(e).arg("--ui").spawn();
    }
}
pub fn run() {
    let quit = Arc::new(AtomicBool::new(false));
    let q = quit.clone();
    let main = unsafe { GetCurrentThreadId() };
    MAIN.store(main, Relaxed);
    let worker = std::thread::spawn(move || {
        work(&q, &win::QuitRequest::new());
        unsafe {
            let _ = PostThreadMessageW(main, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    });

    std::thread::spawn(watch_updates);
    let menu = Menu::new();
    let (set, auto, exit) = (MenuItem::new(tr("Налаштування"), true, None), CheckMenuItem::new(tr("Сам перемикає шари"), true, Config::load().auto_layer, None), MenuItem::new(tr("Вийти"), true, None));
    let new = MenuItem::new("", true, None);
    let _ = menu.append_items(&[&set, &auto, &PredefinedMenuItem::separator(), &exit]);
    let mut b = TrayIconBuilder::new().with_tooltip("Macropad Ember").with_menu(Box::new(menu.clone())).with_menu_on_left_click(false);
    if let Ok(i) = Icon::from_rgba(crate::icon(32), 32, 32) {
        b = b.with_icon(i);
    }
    let icon = b.build();
    let mut m = MSG::default();
    while unsafe { GetMessageW(&mut m, None, 0, 0) }.0 > 0 {
        if m.message == NEW_VERSION {
            let t = tr("Є новіша версія");
            new.set_text(t);
            let _ = menu.insert(&new, 0);
            if let Ok(i) = &icon { let _ = i.set_tooltip(Some(format!("Macropad Ember: {t}"))); }
        } else if m.message == RENAME {
            set.set_text(tr("Налаштування"));
            auto.set_text(tr("Сам перемикає шари"));
            exit.set_text(tr("Вийти"));
            new.set_text(tr("Є новіша версія"));
        }
        unsafe {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            if matches!(e, TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }) {
                open_settings();
            }
        }
        while let Ok(e) = MenuEvent::receiver().try_recv() {
            if e.id == set.id() || e.id == new.id() {
                open_settings();
            } else if e.id == auto.id() {
                let mut c = Config::load();
                c.auto_layer = !c.auto_layer;
                auto.set_checked(c.auto_layer);
                let _ = c.save();
            } else if e.id == exit.id() {
                quit.store(true, Relaxed);
                let _ = worker.join();
                return;
            }
        }
    }
}
const NEW_VERSION: u32 = WM_APP + 1;
const RENAME: u32 = WM_APP + 2;
static MAIN: AtomicU32 = AtomicU32::new(0);
static FIRMWARE: AtomicU8 = AtomicU8::new(0); // of the pad, 0 = not known
fn tell_main(what: u32) {
    unsafe { let _ = PostThreadMessageW(MAIN.load(Relaxed), what, WPARAM(0), LPARAM(0)); }
}
/// Asks GitHub soon after the start and then once a day, until there is something to tell
fn watch_updates() {
    std::thread::sleep(Duration::from_secs(90));
    loop {
        if Config::load().check_updates {
            if let Ok(r) = update::check() {
                let pad = FIRMWARE.load(Relaxed);
                if r.newer_app() || (pad > 0 && r.firmware > pad) { return tell_main(NEW_VERSION); }
            }
        }
        std::thread::sleep(Duration::from_secs(24 * 3600));
    }
}
fn stamp() -> Option<SystemTime> {
    std::fs::metadata(config::path()).and_then(|m| m.modified()).ok()
}
fn work(quit: &AtomicBool, ask: &win::QuitRequest) {
    win::com();
    let mut api = None;
    while !quit.load(Relaxed) && !ask.asked() {
        if api.is_none() {
            api = hidapi::HidApi::new().ok();
        }
        if let Some(u) = api.as_mut().and_then(Usb::open) {
            if serve(&u, quit, ask).is_ok() {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
}
fn push_texts(u: &Usb, c: &Config) -> Result<(), String> {
    u.send(&proto::language(i18n::ukrainian()))?;
    for (l, layer) in c.layers.iter().enumerate() {
        u.send(&proto::title(l, &layer.title))?;
        for (k, s) in layer.labels.iter().enumerate() {
            u.send(&proto::label(l, k, s))?;
            u.read(5)?; // take the answers out, so that they don't pile up
        }
    }
    Ok(())
}
/// Until the pad is unplugged (an error) or the user quits
fn serve(u: &Usb, quit: &AtomicBool, ask: &win::QuitRequest) -> Result<(), String> {
    let own = win::own_name();
    let mut cfg = Config::load();
    let mut seen = stamp();
    push_texts(u, &cfg)?;
    let (mut front, mut volume, mut player) = (win::Front::default(), win::Volume::default(), win::Player::default());
    let mut sent_layer = None;
    let mut sent_light = None;
    let mut sent_volume = None;
    let mut sent_track: Option<String> = None;
    let ago = |ms| Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now);
    let (mut fast, mut slow) = (ago(9000), ago(9000));
    while !quit.load(Relaxed) && !ask.asked() {
        // Sleeps here until the pad says something or 150 ms pass
        if let Some(m) = u.read(150)? {
            if m[..2] == proto::hello()[..2] { FIRMWARE.store(proto::parse_hello(&m).firmware, Relaxed); }
            if let Some(a) = proto::action_event(&m).and_then(|i| cfg.actions.get(i)) {
                let a = a.clone();
                std::thread::spawn(move || {
                    win::com();
                    win::run(&a);
                });
            }
        }
        if fast.elapsed() < Duration::from_millis(150) {
            continue;
        }
        fast = Instant::now();
        if let Some(exe) = front.exe() {
            // While the settings are open, the pad stays as it is
            if !exe.eq_ignore_ascii_case(&own) {
                let rule = cfg.rule_for(exe);
                let layer = rule.map_or(cfg.default_layer, |r| r.layer);
                if cfg.auto_layer && layer != SETUP_LAYER && sent_layer != Some(layer) {
                    u.send(&proto::layer(layer))?;
                    sent_layer = Some(layer);
                }
                let light = rule.and_then(|r| r.light);
                if light != sent_light {
                    u.send(&light.map_or_else(proto::light_saved, |l| proto::light(&l, false)))?;
                    sent_light = light;
                }
            }
        }
        if cfg.show_volume {
            let v = volume.get();
            if let (Some((p, m)), true) = (v, v != sent_volume) {
                u.send(&proto::volume(p, m))?;
                sent_volume = v;
            }
        }
        if slow.elapsed() < Duration::from_millis(2000) {
            continue;
        }
        slow = Instant::now();
        u.send(&proto::hello())?; // tells the pad that we are still here
        if cfg.show_track {
            let t = player.track();
            if t != sent_track {
                for m in proto::track(t.as_deref().unwrap_or("")) {
                    u.send(&m)?;
                }
                sent_track = t;
            }
        }
        let now = stamp();
        if now != seen {
            seen = now;
            let old = std::mem::replace(&mut cfg, Config::load());
            if old.lang != cfg.lang {
                i18n::choose(&cfg.lang);
                tell_main(RENAME);
            }
            if old.layers != cfg.layers || old.lang != cfg.lang {
                push_texts(u, &cfg)?;
            }
            if !cfg.show_track && sent_track.take().is_some() {
                u.send(&proto::track("")[0])?;
            }
            if old.auto_layer != cfg.auto_layer || old.rules != cfg.rules || old.default_layer != cfg.default_layer {
                sent_layer = None;
            }
            if old.show_volume && !cfg.show_volume {
                u.send(&proto::bye())?;
                push_texts(u, &cfg)?;
                (sent_volume, sent_track, sent_light) = (None, None, None);
            }
        }
    }
    u.send(&proto::bye())
}
