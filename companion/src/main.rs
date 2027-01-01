#![cfg_attr(windows, windows_subsystem = "windows")]
mod config;
mod i18n;
mod keys;
#[cfg(any(windows, target_os = "macos"))]
mod link;
mod proto;
#[cfg(any(windows, target_os = "macos"))]
mod tray;
mod ui;
mod update;
#[cfg(windows)]
mod win;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod win;
#[cfg(test)]
mod tests;

/// Nine keys and a knob, drawn instead of loaded from a file
pub fn icon(n: usize) -> Vec<u8> {
    let mut v = vec![0; n * n * 4];
    let s = 32.0 / n as f32;
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = ((x as f32 + 0.5) * s, (y as f32 + 0.5) * s);
            let round = |x0: f32, y0: f32, w: f32, h: f32, r: f32| {
                let (dx, dy) = ((fx - x0 - w / 2.0).abs() - w / 2.0 + r, (fy - y0 - h / 2.0).abs() - h / 2.0 + r);
                dx.max(0.0).hypot(dy.max(0.0)) <= r
            };
            let mut c = [0, 0, 0, 0];
            if round(3.0, 0.0, 26.0, 32.0, 5.0) { c = [34, 36, 42, 255]; }
            let d = (fx - 21.0).hypot(fy - 8.0);
            if d <= 5.5 { c = [255, 176, 46, 255]; }
            if d <= 3.3 { c = [34, 36, 42, 255]; }
            if round(6.0, 5.0, 7.0, 5.0, 1.0) { c = [120, 200, 235, 255]; }
            for r in 0..3 { for k in 0..3 {
                if round(6.0 + k as f32 * 7.0, 15.0 + r as f32 * 5.0, 6.0, 4.0, 1.0) { c = [238, 238, 240, 255]; }
            } }
            v[(y * n + x) * 4..][..4].copy_from_slice(&c);
        }
    }
    v
}

fn main() {
    i18n::choose(&config::Config::load().lang);
    #[cfg(any(windows, target_os = "macos"))]
    {
        let arg = std::env::args().nth(1).unwrap_or_default();
        if arg == "--install" {
            win::com();
            std::process::exit(win::install().is_err() as i32);
        }
        if arg != "--ui" {
            if win::only_instance() {
                if arg != "--tray" {
                    tray::open_settings();
                }
                tray::run();
            } else if arg != "--tray" {
                tray::open_settings(); // already running: a second start just shows the window
            }
            return;
        }
        // The window library starts COM itself, in the mode that drag and drop needs
    }
    ui::run();
}
