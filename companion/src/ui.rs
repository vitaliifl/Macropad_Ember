//! The settings window. A process of its own: closing it frees everything it used.
use crate::config::{Action, Config, Light, Rule, ACTIONS, LAYERS, SETUP_LAYER};
use crate::keys::{self, *};
use crate::i18n::{self, tr};
use crate::proto::{self, Idle, Keymap, Pad};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui};
use crate::update::{self, Release};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const BG: Color32 = Color32::from_rgb(24, 25, 29);
const CARD: Color32 = Color32::from_rgb(33, 35, 41);
const LINE: Color32 = Color32::from_rgb(56, 59, 68);
const TEXT: Color32 = Color32::from_rgb(232, 233, 237);
const DIM: Color32 = Color32::from_rgb(158, 162, 173);
const AMBER: Color32 = Color32::from_rgb(255, 176, 46);
const GOOD: Color32 = Color32::from_rgb(98, 200, 140);
const OLED: Color32 = Color32::from_rgb(172, 224, 248);

const EFFECTS: [&str; 18] = [
    "Один колір", "Дихання", "Плавна зміна кольору", "Веселка зліва направо", "Веселка згори вниз", "Веселкова стрілка", "Кола з центру", "Дзиґа", "Спіраль",
    "Дихання кольором", "Маятник", "Хвиля кольору", "Спалах натиснутої", "Перефарбовує натиснуту", "Спалах довкола", "Кола від натискання", "Багато кіл", "Однотонні кола",
];
#[derive(Clone, Copy, PartialEq)]
enum Tab { Keys, Programs, Screen, Light, More }
#[derive(Clone, Copy, PartialEq)]
enum Sel { Key(usize), Left, Right, Press }
#[derive(Clone, Copy, PartialEq)]
enum Kind { Key, Media, Mouse, Action, Pad }

/// Work in a thread of its own: what it does now, and how it ended
#[derive(Default)]
struct Job { now: &'static str, end: Option<Result<Done, String>> }
enum Done { Checked(Release), App, Pad }
#[cfg(any(windows, target_os = "macos"))]
#[derive(Default)]
struct Desk { api: crate::link::Finder }
#[cfg(any(windows, target_os = "macos"))]
impl update::Rig for Desk {
    fn drives(&mut self) -> Vec<std::path::PathBuf> { crate::win::pico_drives() }
    fn pad(&mut self) -> Option<Box<dyn Pad>> {
        self.api.open().map(|u| Box::new(u) as _)
    }
    fn wait(&mut self) { std::thread::sleep(Duration::from_millis(250)); }
}
#[cfg(not(any(windows, target_os = "macos")))]
use demo::Desk;

pub struct App {
    firmware: u8,
    /// How the pad finds the system out: 0 by itself, 1 Windows, 2 macOS
    system: u8,
    idle: Idle,
    release: Option<Release>,
    job: Option<Arc<Mutex<Job>>>,
    flash: bool,
    /// The check at the start doesn't complain when there is no network
    quiet: bool,
    cfg: Config,
    stamp: Option<SystemTime>,
    save_at: Option<Instant>,
    pad: Option<Box<dyn Pad>>,
    #[cfg(any(windows, target_os = "macos"))]
    api: crate::link::Finder,
    try_at: Instant,
    map: Keymap,
    offer_backup: bool,
    tab: Tab,
    layer: usize,
    sel: Sel,
    /// 0 one press, 1 two, 2 three
    tap: usize,
    kind: Kind,
    capture: bool,
    win_mod: bool,
    light: Light,
    light_shown: bool,
    programs: Vec<String>,
    note: Option<(String, bool, Instant)>,
    autostart: bool,
}
/// Same as in the firmware, to tell a freshly flashed pad from one that was set up
pub fn factory() -> Keymap {
    let c = |k| CTRL | k;
    let hold = HOLD_SETUP | 0xAE;
    let l = |k: [u16; 9]| std::array::from_fn(|i| if i < 9 { k[i] } else { hold });
    let mut keys: Vec<[u16; 10]> = vec![
        l([0xA8, WIN | 7, WIN | 25, c(6), c(25), c(29), WIN | 15, WIN | SHIFT | 22, 0xB2]),
        l([6, 15, 21, 7, 23, 8, 9, c(29), 20]),
        l([0x68, 0x69, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70]),
        l([0x5200, 0x5201, 0x5202, 0x7842, 0x7E01, 0x7E02, 0x7E03, 0x7E04, 0x7E00]),
        l([c(12), 4, c(21), 16, 21, 22, 0x2B, c(29), c(10)]),
        l([ALT | 0x50, 0x3E, ALT | 0x4F, c(23), c(26), CTRL | SHIFT | 23, CTRL | SHIFT | 0x2B, c(15), c(0x2B)]),
        l([0; 9]),
        l([0; 9]),
    ];
    keys[SETUP_LAYER][9] = 1;
    let mut taps = vec![[[0; 2]; 10]; LAYERS];
    for (l, t) in taps.iter_mut().enumerate() {
        if l != SETUP_LAYER {
            t[9] = [0xAB, 0xAC];
        }
    }
    Keymap { taps, keys, knob: vec![[0xAA, 0xA9], [0xDA, 0xD9], [0x71, 0x72], [0x7E06, 0x7E05], [0xDA, 0xD9], [0xD9, 0xDA], [0xAA, 0xA9], [0xAA, 0xA9]] }
}

/// A copy made with firmware v4 had no second and third press. Keys that nobody changed take today's meaning.
pub fn from_v4(mut m: Keymap) -> Keymap {
    if m.keys.len() != LAYERS || m.taps.len() == LAYERS {
        return m;
    }
    let new = factory();
    for (k, old) in [(0, 0xAC), (1, 0xAE), (2, 0xAB)] {
        if m.keys[0][k] == old {
            m.keys[0][k] = new.keys[0][k];
        }
    }
    for l in 0..LAYERS {
        if m.keys[l][9] == HOLD_SETUP | 0xA8 {
            m.keys[l][9] = new.keys[l][9];
        }
    }
    m.taps = new.taps;
    m
}

impl App {
    pub fn new() -> Self {
        Self {
            firmware: 0, system: 0, idle: Idle::default(), release: None, job: None, flash: false, quiet: true,
            cfg: Config::load(), stamp: None, save_at: None, pad: None,
            #[cfg(any(windows, target_os = "macos"))]
            api: Default::default(),
            try_at: Instant::now(), map: factory(), offer_backup: false, tab: Tab::Keys, layer: 0, sel: Sel::Key(0), tap: 0, kind: Kind::Media, capture: false, win_mod: false,
            light: Light::default(), light_shown: false, programs: vec![], note: None,
            #[cfg(any(windows, target_os = "macos"))]
            autostart: crate::win::autostart(),
            #[cfg(not(any(windows, target_os = "macos")))]
            autostart: false,
        }
        .started()
    }
    fn started(mut self) -> Self {
        self.stamp = Self::file_time();
        self.kind = Self::kind_of(self.current());
        if self.cfg.check_updates && std::env::var_os("M9_SHOT").is_none() { self.check_updates(); }
        self
    }
    fn file_time() -> Option<SystemTime> { std::fs::metadata(crate::config::path()).and_then(|m| m.modified()).ok() }
    fn say(&mut self, s: impl Into<String>, good: bool) { self.note = Some((s.into(), good, Instant::now())); }
    fn touch(&mut self) { self.save_at = Some(Instant::now() + Duration::from_millis(500)); }
    fn save(&mut self) {
        self.save_at = None;
        match self.cfg.save() {
            Ok(()) => self.stamp = Self::file_time(),
            Err(e) => self.say(format!("{}: {e}", tr("Не вдалося зберегти налаштування")), false),
        }
    }
    #[cfg(any(windows, target_os = "macos"))]
    fn find(&mut self) -> Option<Box<dyn Pad>> {
        #[cfg(target_os = "macos")]
        if std::env::var_os("M9_DEMO").is_some() { return Some(Box::new(demo::Demo(factory()))); }
        self.api.open().map(|u| Box::new(u) as _)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    fn find(&mut self) -> Option<Box<dyn Pad>> {
        std::env::var_os("M9_DEMO").map(|_| Box::new(crate::ui::demo::Demo(factory())) as _)
    }
    /// Connects, or notices that the pad is gone
    fn care(&mut self) {
        if self.try_at > Instant::now() || self.flashing() {
            return;
        }
        self.try_at = Instant::now() + Duration::from_millis(2500);
        if let Some(p) = &mut self.pad {
            match p.ask(&proto::hello(), 2).map(|m| proto::parse_hello(&m)) {
                Ok(h) => keys::set_mac(h.mac),
                Err(_) => self.pad = None,
            }
            return;
        }
        let Some(mut p) = self.find() else { return };
        let r = p.ask(&proto::hello(), 2).map(|m| proto::parse_hello(&m)).and_then(|h| {
            if h.protocol != proto::PROTOCOL || h.layers as usize != LAYERS {
                return Err(if h.protocol < proto::PROTOCOL { tr("у ньому стара прошивка: залийте новішу") } else { tr("програма застаріла: візьміть новішу") }.into());
            }
            let idle = if h.firmware >= 6 { proto::parse_idle(&p.ask(&proto::get_idle(), 2)?) } else { Idle::default() };
            Ok((h, idle, proto::read_keymap(p.as_mut())?))
        });
        match r {
            Ok((h, idle, m)) => {
                self.light = h.light;
                self.idle = idle;
                self.firmware = h.firmware;
                self.system = h.system;
                keys::set_mac(h.mac);
                self.offer_backup = m == factory() && self.cfg.backup.as_ref().is_some_and(|b| *b != m);
                self.map = m;
                self.pad = Some(p);
                self.kind = Self::kind_of(self.current());
                self.remember();
            }
            Err(e) => self.say(format!("{} {e}", tr("Макропад знайдено, але")), false),
        }
    }
    /// Notes what the pad has now, to put it back after a firmware update
    fn remember(&mut self) {
        if self.offer_backup { return; }
        let idle = if self.firmware >= 6 { Some(self.idle) } else { self.cfg.pad_idle };
        let light = if self.light_shown { self.cfg.pad_light } else { Some(self.light) };
        if self.cfg.backup.as_ref() != Some(&self.map) || self.cfg.pad_light != light || self.cfg.pad_idle != idle {
            (self.cfg.backup, self.cfg.pad_light, self.cfg.pad_idle) = (Some(self.map.clone()), light, idle);
            self.touch();
        }
    }
    fn saved(&self) -> proto::Saved { proto::Saved { map: self.cfg.backup.clone(), light: self.cfg.pad_light, idle: self.cfg.pad_idle, ukrainian: i18n::ukrainian() } }
    fn work(&mut self, now: &'static str, f: impl FnOnce(&dyn Fn(&'static str)) -> Result<Done, String> + Send + 'static) {
        let job = Arc::new(Mutex::new(Job { now, end: None }));
        self.job = Some(job.clone());
        std::thread::spawn(move || {
            let end = f(&|s| if let Ok(mut j) = job.lock() { j.now = s; });
            if let Ok(mut j) = job.lock() { j.end = Some(end); }
        });
    }
    fn check_updates(&mut self) { self.work(tr("Перевіряю…"), |_| update::check().map(Done::Checked)); }
    fn flashing(&self) -> bool { self.job.is_some() && self.flash }
    fn flash(&mut self, want: Option<u8>, file: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static) {
        if self.save_at.is_some() { self.save(); }
        let (saved, able) = (self.saved(), self.pad.is_some() && self.firmware >= 6);
        self.pad = None; // the thread has it now
        self.flash = true;
        self.quiet = false;
        self.work(tr("Завантажую…"), move |say| {
            let f = file()?;
            update::flash(&mut Desk::default(), &f, able, want, &saved, say).map(|_| Done::Pad)
        });
    }
    fn job_end(&mut self) {
        let Some(end) = self.job.as_ref().and_then(|j| j.lock().ok()?.end.take()) else { return };
        self.job = None;
        self.flash = false;
        self.try_at = Instant::now();
        match end {
            Ok(Done::Checked(r)) => {
                let (app, pad) = self.news(&r);
                if !self.quiet && !app && !pad { self.say(tr("Усе найновіше"), true); }
                self.release = Some(r);
            }
            Ok(Done::App) => std::process::exit(0),
            Ok(Done::Pad) => { self.offer_backup = false; self.say(tr("Макропад оновлено"), true); }
            Err(e) if !self.quiet => self.say(format!("{}: {e}", tr("Не оновлено")), false),
            Err(_) => {}
        }
        self.quiet = false;
    }
    fn news(&self, r: &Release) -> (bool, bool) { (r.newer_app(), self.pad.is_some() && r.firmware > self.firmware) }
    fn send(&mut self, m: proto::Msg, echo: usize) -> bool {
        let r = self.pad.as_mut().map_or(Err(tr("макропад не під'єднано").to_string()), |p| p.ask(&m, echo).map(|_| ()));
        if let Err(e) = r {
            self.say(format!("{}: {e}", tr("Не записано")), false);
            return false;
        }
        true
    }
    fn raw(&self) -> u16 {
        match self.sel {
            Sel::Key(k) if self.tap > 0 => self.map.taps[self.layer][k][self.tap - 1],
            Sel::Press if self.tap > 0 => self.map.taps[self.layer][9][self.tap - 1],
            Sel::Key(k) => self.map.keys[self.layer][k],
            Sel::Press => self.map.keys[self.layer][9],
            Sel::Left => self.map.knob[self.layer][0],
            Sel::Right => self.map.knob[self.layer][1],
        }
    }
    fn current(&self) -> u16 {
        let k = self.raw();
        if self.sel == Sel::Press && self.tap == 0 && k & 0xFF00 == HOLD_SETUP { k & 0xFF } else { k }
    }
    fn assign(&mut self, kc: u16) {
        let l = self.layer;
        let many = match self.sel { Sel::Key(k) if self.tap > 0 => Some(k), Sel::Press if self.tap > 0 => Some(9), _ => None };
        if let Some(k) = many {
            if self.send(proto::set_tap(l, k, self.tap == 2, kc), 5) {
                self.map.taps[l][k][self.tap - 1] = kc;
                self.assigned();
            }
            return;
        }
        let (m, kc) = match self.sel {
            Sel::Key(k) => (proto::set_key(l, k, kc), kc),
            Sel::Press => (proto::set_key(l, 9, HOLD_SETUP | (kc & 0xFF)), HOLD_SETUP | (kc & 0xFF)),
            Sel::Left => (proto::set_knob(l, false, kc), kc),
            Sel::Right => (proto::set_knob(l, true, kc), kc),
        };
        if !self.send(m, 4) {
            return;
        }
        match self.sel {
            Sel::Key(k) => self.map.keys[l][k] = kc,
            Sel::Press => self.map.keys[l][9] = kc,
            Sel::Left => self.map.knob[l][0] = kc,
            Sel::Right => self.map.knob[l][1] = kc,
        }
        self.assigned();
    }
    fn assigned(&mut self) {
        self.offer_backup = false;
        self.cfg.backup = Some(self.map.clone());
        self.touch();
    }
    fn free_action(&self) -> Option<usize> {
        let used = |i: usize| self.map.keys.iter().flatten().chain(self.map.knob.iter().flatten()).chain(self.map.taps.iter().flatten().flatten()).any(|k| keys::action_index(*k) == Some(i));
        (0..ACTIONS).find(|i| !used(*i))
    }
    fn kind_of(kc: u16) -> Kind {
        let has = |t: &[(u16, &str, &str)]| t.iter().any(|(k, ..)| *k == kc);
        if has(MEDIA) || (keys::mac() && has(keys::MAC_ONLY)) { Kind::Media } else if has(MOUSE) { Kind::Mouse } else if has(PAD) { Kind::Pad } else if keys::action_index(kc).is_some() { Kind::Action } else { Kind::Key }
    }
    fn select(&mut self, s: Sel) {
        if self.sel != s { self.tap = 0; }
        self.sel = s;
        self.capture = false;
        self.kind = Self::kind_of(self.current());
        self.win_mod = self.current() < 0x2000 && self.current() & WIN != 0;
    }
    fn layer_title(&self, l: usize) -> String {
        let t = self.cfg.layers[l].title.trim();
        if t.is_empty() { tr(LAYER_NAMES[l]).into() } else { t.into() }
    }
    fn label(&self, l: usize, k: usize) -> String {
        let s = self.cfg.layers[l].labels[k].trim();
        if s.is_empty() { keys::auto_label(self.map.keys[l][k], l) } else { s.into() }
    }
}

fn symbol(p: &egui::Painter, k: usize, c: egui::Pos2, r: f32, col: Color32) {
    let at = |x: f32, y: f32| pos2(c.x + x * r, c.y - y * r);
    let poly = |v: Vec<egui::Pos2>| p.add(Shape::convex_polygon(v, col, Stroke::NONE));
    match k {
        0 => { p.circle_filled(c, r * 0.85, col); }
        1 => { poly(vec![at(0.0, 0.95), at(0.95, -0.75), at(-0.95, -0.75)]); }
        2 => { p.rect_filled(Rect::from_center_size(c, vec2(r * 1.6, r * 1.6)), 0.0, col); }
        3 => { poly(vec![at(0.0, 1.05), at(0.8, 0.0), at(0.0, -1.05), at(-0.8, 0.0)]); }
        4 => for s in [1.0, -1.0] { p.line_segment([at(-0.7, -0.7 * s), at(0.7, 0.7 * s)], Stroke::new(r * 0.55, col)); },
        5 => {
            let q = |i: usize, f: f32| { let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0; at(a.cos() * f, a.sin() * f) };
            for i in 0..5 { poly(vec![c, q(i * 2 + 9, 0.45), q(i * 2, 1.05), q(i * 2 + 1, 0.45)]); }
        }
        6 => { p.circle_filled(c, r * 0.95, col); p.circle_filled(at(0.45, 0.12), r * 0.78, Color32::from_rgb(44, 46, 53)); }
        7 => { poly(vec![at(-0.85, 0.9), at(0.85, 0.9), at(0.0, 0.0)]); poly(vec![at(-0.85, -0.9), at(0.85, -0.9), at(0.0, 0.0)]); }
        _ => { poly(vec![at(0.45, 1.05), at(-0.75, -0.2), at(0.1, -0.05)]); poly(vec![at(-0.45, -1.05), at(0.75, 0.2), at(-0.1, 0.05)]); }
    }
}
fn chip(ui: &mut Ui, on: bool, text: &str) -> bool {
    let t = RichText::new(text).color(if on { Color32::from_rgb(28, 22, 8) } else { TEXT });
    ui.add(egui::Button::new(t).fill(if on { AMBER } else { Color32::from_rgb(46, 49, 57) }).corner_radius(8.0)).clicked()
}
fn head(ui: &mut Ui, s: &str) { ui.label(RichText::new(s).size(17.0).strong().color(TEXT)); }
fn hint(ui: &mut Ui, s: &str) { ui.label(RichText::new(s).size(13.0).color(DIM)); }
fn card<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new().fill(CARD).corner_radius(12.0).inner_margin(16.0).show(ui, f).inner
}
/// Colour on the wheel of the pad: hue 0..255
fn hsv(h: u8, s: u8, v: u8) -> Color32 { egui::ecolor::Hsva::new(h as f32 / 255.0, s as f32 / 255.0, v as f32 / 255.0, 1.0).into() }

fn light_editor(ui: &mut Ui, id: &str, l: &mut Light) -> bool {
    let old = *l;
    ui.horizontal(|ui| {
        ui.label(tr("Ефект"));
        let i = (l.mode.max(1) as usize - 1).min(EFFECTS.len() - 1);
        egui::ComboBox::from_id_salt(id).width(230.0).selected_text(tr(EFFECTS[i])).show_ui(ui, |ui| {
            for (n, e) in EFFECTS.iter().enumerate() {
                ui.selectable_value(&mut l.mode, n as u8 + 1, tr(e));
            }
        });
    });
    egui::Grid::new((id, "g")).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        ui.label(tr("Колір"));
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(230.0, 20.0), Sense::click_and_drag());
            for x in 0..46 {
                ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(x as f32 * 5.0, 3.0), vec2(5.5, 14.0)), 0.0, hsv((x * 255 / 45) as u8, l.sat, 255));
            }
            if let Some(p) = resp.interact_pointer_pos() {
                l.hue = ((p.x - r.left()) / r.width() * 255.0).clamp(0.0, 255.0) as u8;
            }
            let x = r.left() + l.hue as f32 / 255.0 * r.width();
            ui.painter().rect(Rect::from_center_size(pos2(x, r.center().y), vec2(8.0, 20.0)), 4.0, hsv(l.hue, l.sat, 255), Stroke::new(2.0, Color32::WHITE), StrokeKind::Inside);
        });
        ui.end_row();
        for (n, v) in [(tr("Насиченість"), &mut l.sat), (tr("Яскравість"), &mut l.val), (tr("Швидкість"), &mut l.speed)] {
            ui.label(n);
            ui.spacing_mut().slider_width = 180.0;
            let mut p = (*v as f32 / 2.55).round();
            if ui.add(egui::Slider::new(&mut p, 0.0..=100.0).suffix(" %").fixed_decimals(0)).changed() {
                *v = (p * 2.55).round() as u8;
            }
            ui.end_row();
        }
    });
    old != *l
}

impl App {
    /// The pad as it looks on the desk. Clicking a part selects it.
    fn draw_pad(&mut self, ui: &mut Ui) {
        let s = 3.55;
        let (r, _) = ui.allocate_exact_size(vec2(80.0 * s, 116.0 * s), Sense::hover());
        let p = ui.painter().clone();
        let at = |x: f32, y: f32| r.min + vec2(x * s, y * s);
        p.rect_filled(r.translate(vec2(0.0, 5.0)), 34.0, Color32::from_rgb(14, 15, 18));
        p.rect(r, 34.0, Color32::from_rgb(38, 40, 46), Stroke::new(1.5, Color32::from_rgb(66, 69, 78)), StrokeKind::Inside);
        // Screen
        let o = Rect::from_min_size(at(6.0, 17.0), vec2(27.0 * s, 15.5 * s));
        p.rect(o, 8.0, Color32::from_rgb(8, 9, 12), Stroke::new(1.0, Color32::from_rgb(70, 74, 84)), StrokeKind::Outside);
        p.rect_filled(Rect::from_min_size(o.min + vec2(4.0, 4.0), vec2(o.width() - 8.0, 13.0)), 4.0, OLED);
        let scr = p.with_clip_rect(o.shrink(4.0));
        scr.text(o.min + vec2(9.0, 10.5), Align2::LEFT_CENTER, self.layer_title(self.layer), FontId::proportional(10.5), Color32::from_rgb(10, 14, 18));
        for k in 0..9 {
            let c = o.min + vec2(o.width() * (0.5 + (k % 3) as f32) / 3.0, 25.0 + (k / 3) as f32 * 11.0);
            let f = p.with_clip_rect(Rect::from_center_size(c, vec2(o.width() / 3.0 - 2.0, 11.0)));
            f.text(c, Align2::CENTER_CENTER, self.label(self.layer, k), FontId::proportional(7.5), OLED);
        }
        // Knob
        let c = at(55.5, 24.0);
        let (kr, ring) = (17.5 * s, 21.0 * s);
        let glow = if self.light.mode == 1 { hsv(self.light.hue, self.light.sat, 255) } else { AMBER };
        p.circle(c, ring, Color32::from_rgb(30, 31, 36), Stroke::new(5.0, glow));
        p.circle(c, kr, Color32::from_rgb(27, 28, 32), Stroke::new(1.0, Color32::from_rgb(70, 74, 84)));
        for (sel, name, off, size) in [(Sel::Left, "left", vec2(-kr * 0.62, 0.0), vec2(kr * 0.62, kr * 1.1)), (Sel::Right, "right", vec2(kr * 0.62, 0.0), vec2(kr * 0.62, kr * 1.1)), (Sel::Press, "press", vec2(0.0, 0.0), vec2(kr * 0.55, kr * 0.55))] {
            let q = Rect::from_center_size(c + off, size);
            let resp = ui.interact(q, ui.scope_id().with(name), Sense::click()).on_hover_text(match sel { Sel::Left => tr("Крутити ліворуч"), Sel::Right => tr("Крутити праворуч"), _ => tr("Натиснути") });
            let on = self.sel == sel;
            if on || resp.hovered() {
                p.rect_filled(q, 12.0, if on { AMBER.gamma_multiply(0.28) } else { Color32::from_white_alpha(14) });
            }
            let col = if on { AMBER } else { DIM };
            if sel == Sel::Press {
                p.circle(q.center(), 6.0, col, Stroke::NONE);
            } else {
                // A bent arrow that shows which way to turn
                let d = if sel == Sel::Right { 1.0 } else { -1.0 };
                let on_arc = |deg: f32| { let a = deg.to_radians(); c + vec2(d * a.cos(), -a.sin()) * kr * 0.66 };
                p.add(Shape::line((0..=14).map(|i| on_arc(42.0 - i as f32 * 5.0)).collect(), Stroke::new(3.0, col)));
                let (tip, back) = (on_arc(-46.0), on_arc(-26.0));
                let (v, n) = ((tip - back).normalized(), (tip - back).normalized().rot90());
                p.add(Shape::convex_polygon(vec![tip, tip - v * 11.0 + n * 6.5, tip - v * 11.0 - n * 6.5], col, Stroke::NONE));
            }
            if resp.clicked() { self.select(sel); }
        }
        // Keys
        let w = Rect::from_min_size(at(11.0, 52.0), vec2(58.0 * s, 58.0 * s));
        p.rect_filled(w, 9.0, Color32::from_rgb(18, 19, 22));
        for k in 0..9 {
            let q = Rect::from_center_size(w.min + vec2((9.95 + (k % 3) as f32 * 19.05) * s, (9.95 + (k / 3) as f32 * 19.05) * s), vec2(17.6 * s, 17.6 * s));
            let resp = ui.interact(q, ui.scope_id().with(("key", k)), Sense::click()).on_hover_text(self.all_presses(k));
            let on = self.sel == Sel::Key(k);
            p.rect_filled(q, 7.0, if resp.hovered() { Color32::from_rgb(50, 52, 60) } else { Color32::from_rgb(35, 37, 43) });
            p.rect(q.shrink2(vec2(6.0, 5.0)).translate(vec2(0.0, -2.0)), 6.0, Color32::from_rgb(44, 46, 53), if on { Stroke::new(2.5, AMBER) } else { Stroke::NONE }, StrokeKind::Outside);
            symbol(&p, k, q.center() - vec2(0.0, 9.0), 9.0, if on { AMBER } else { Color32::WHITE });
            p.with_clip_rect(q).text(q.center() + vec2(0.0, 14.0), Align2::CENTER_CENTER, self.label(self.layer, k), FontId::proportional(12.0), if on { AMBER } else { DIM });
            // A dot for each of two and three presses
            for (n, t) in self.map.taps[self.layer][k].iter().enumerate() {
                if *t != 0 { p.circle_filled(pos2(q.right() - 12.0 - n as f32 * 7.0, q.top() + 9.0), 2.2, AMBER); }
            }
            if resp.clicked() { self.select(Sel::Key(k)); }
        }
    }
    fn all_presses(&self, k: usize) -> String {
        let mut s = keys::describe(self.map.keys[self.layer][k], &self.cfg);
        for (n, t) in self.map.taps[self.layer][k].iter().enumerate() {
            if *t != 0 { s += &format!("\n{} {}: {}", n + 2, tr("кліки"), keys::describe(*t, &self.cfg)); }
        }
        s
    }
    fn page_keys(&mut self, ui: &mut Ui) {
        ui.horizontal_top(|ui| {
            // Layers
            ui.vertical(|ui| {
                ui.set_width(168.0);
                head(ui, tr("Шари"));
                for l in 0..LAYERS {
                    let on = l == self.layer;
                    let b = egui::Button::new(RichText::new(self.layer_title(l)).color(if on { Color32::from_rgb(28, 22, 8) } else { TEXT })).fill(if on { AMBER } else { CARD }).corner_radius(8.0).min_size(vec2(162.0, 32.0));
                    if ui.add(b).clicked() {
                        self.layer = l;
                        self.select(self.sel);
                        if l != SETUP_LAYER && self.pad.is_some() { self.send(proto::layer(l), 2); }
                    }
                }
                ui.add_space(6.0);
                hint(ui, tr("Назва на екрані"));
                let ph = tr(LAYER_NAMES[self.layer]);
                if ui.add(egui::TextEdit::singleline(&mut self.cfg.layers[self.layer].title).hint_text(ph).char_limit(12).desired_width(150.0)).changed() { self.touch(); }
                if self.layer == SETUP_LAYER {
                    hint(ui, tr("Діє, поки утримуєте крутилку."));
                }
            });
            ui.add_space(14.0);
            self.draw_pad(ui);
            ui.add_space(14.0);
            // Editor
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(380.0);
                    self.editor(ui);
                });
            });
        });
    }
    fn editor(&mut self, ui: &mut Ui) {
        const NAMES: [&str; 9] = ["Круг", "Трикутник", "Квадрат", "Ромб", "Хрест", "Зірка", "Місяць", "Пісочний годинник", "Блискавка"];
        let title = match self.sel {
            Sel::Key(k) => format!("{} {}: {}", tr("Клавіша"), k + 1, tr(NAMES[k])),
            Sel::Left => tr("Крутити ліворуч").into(),
            Sel::Right => tr("Крутити праворуч").into(),
            Sel::Press => tr("Натиснути крутилку").into(),
        };
        head(ui, &title);
        let many = matches!(self.sel, Sel::Key(_)) || (self.sel == Sel::Press && self.layer != SETUP_LAYER);
        if !many { self.tap = 0; }
        if many {
            ui.horizontal(|ui| {
                for (n, t) in [tr("1 клік"), tr("2 кліки"), tr("3 кліки")].iter().enumerate() {
                    if chip(ui, self.tap == n, t) { self.tap = n; self.select(self.sel); }
                }
            });
        }
        ui.label(RichText::new(keys::describe(self.current(), &self.cfg)).size(15.0).color(AMBER));
        if self.tap > 0 {
            hint(ui, tr("Клавіша з кількома діями чекає чверть секунди, чи не клацнете ще раз. Інші спрацьовують миттєво."));
        }
        ui.add_space(4.0);
        if let (Sel::Key(k), 0) = (self.sel, self.tap) {
            ui.horizontal(|ui| {
                ui.label(tr("Підпис"));
                let ph = keys::auto_label(self.map.keys[self.layer][k], self.layer);
                if ui.add(egui::TextEdit::singleline(&mut self.cfg.layers[self.layer].labels[k]).hint_text(ph).char_limit(7).desired_width(110.0)).changed() { self.touch(); }
            });
            hint(ui, tr("До 7 літер. Порожньо: підпише сам макропад."));
        } else if self.sel == Sel::Press && self.tap == 0 {
            hint(ui, tr("Утримання завжди відкриває налаштування на макропаді, тому сюди можна лише просту клавішу, без сполучень."));
        }
        ui.separator();
        let press = self.sel == Sel::Press && self.tap == 0;
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [(Kind::Key, tr("Клавіші")), (Kind::Media, tr("Медіа")), (Kind::Mouse, tr("Миша")), (Kind::Action, tr("Дія на ПК")), (Kind::Pad, tr("Макропад"))] {
                if press && matches!(k, Kind::Action | Kind::Pad) { continue; }
                if chip(ui, self.kind == k, n) { self.kind = k; self.capture = false; }
            }
            if chip(ui, false, tr("Очистити")) { self.assign(0); }
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.kind {
            Kind::Key => self.pick_key(ui, press),
            Kind::Media => {
                self.pick_list(ui, MEDIA);
                if keys::mac() { ui.add_space(6.0); self.pick_list(ui, keys::MAC_ONLY); }
            }
            Kind::Mouse => self.pick_list(ui, MOUSE),
            Kind::Pad => self.pick_list(ui, PAD),
            Kind::Action => self.pick_action(ui),
        });
    }
    fn pick_list(&mut self, ui: &mut Ui, list: &'static [(u16, &'static str, &'static str)]) {
        let cur = self.current();
        ui.horizontal_wrapped(|ui| {
            for (k, n, _) in list {
                if chip(ui, cur == *k, tr(n)) { self.assign(*k); }
            }
        });
    }
    fn pick_key(&mut self, ui: &mut Ui, press: bool) {
        let cur = self.current();
        let (mut mods, base) = if cur < 0x2000 { (cur & 0x0F00, cur & 0xFF) } else { (0, 0) };
        if !press {
            let t = if self.capture { tr("Натисніть потрібне сполучення…") } else { tr("Записати з клавіатури") };
            if chip(ui, self.capture, t) { self.capture = !self.capture; }
            if self.capture {
                if !cfg!(target_os = "macos") { hint(ui, tr("Win тут не ловиться, позначте його нижче.")); }
                let got = ui.input_mut(|i| {
                    let mut got = None;
                    i.events.retain(|e| match e {
                        egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers, .. } => {
                            if let Some(h) = hid(physical_key.unwrap_or(*key)) {
                                got = Some(h | keys::pressed(modifiers.ctrl, modifiers.mac_cmd) | if modifiers.shift { SHIFT } else { 0 } | if modifiers.alt { ALT } else { 0 });
                            }
                            false
                        }
                        egui::Event::Text(_) | egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) => {
                            // The system turns these three into commands before the key itself arrives
                            match e {
                                egui::Event::Copy => got = Some(CTRL | 6),
                                egui::Event::Cut => got = Some(CTRL | 27),
                                egui::Event::Paste(_) => got = Some(CTRL | 25),
                                _ => {}
                            }
                            false
                        }
                        _ => true,
                    });
                    got
                });
                if let Some(k) = got {
                    self.capture = false;
                    self.assign(keys::shortcut(k | if self.win_mod { WIN } else { 0 }));
                }
            }
            ui.horizontal(|ui| {
                for (b, n) in keys::mods() {
                    if chip(ui, mods & b != 0 || (b == WIN && self.win_mod), n) {
                        mods ^= b;
                        self.win_mod = mods & WIN != 0;
                        if base > 1 { self.assign(keys::shortcut(mods | base)); }
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for (k, n) in keys::basic() {
                if chip(ui, base == k, &n) { self.assign(if press { k } else { keys::shortcut(mods | k) }); }
            }
        });
    }
    fn pick_action(&mut self, ui: &mut Ui) {
        let mut idx = keys::action_index(self.current());
        let kind = match idx.map(|i| &self.cfg.actions[i]) { None | Some(Action::None) => 0, Some(Action::Run { .. }) => 1, Some(Action::Open { .. }) => 2, Some(Action::Text { .. }) => 3 };
        ui.horizontal_wrapped(|ui| {
            for (n, t) in [(1, tr("Запустити програму")), (2, tr("Відкрити теку, файл чи сайт")), (3, tr("Вставити текст"))] {
                if chip(ui, kind == n, t) && kind != n {
                    if idx.is_none() {
                        match self.free_action() {
                            Some(i) => { self.assign(ACT + i as u16); idx = keys::action_index(self.current()); }
                            None => self.say(tr("Усі 24 дії вже зайняті"), false),
                        }
                    }
                    if let Some(i) = idx {
                        self.cfg.actions[i] = match n { 1 => Action::Run { path: String::new(), args: String::new() }, 2 => Action::Open { target: String::new() }, _ => Action::Text { text: String::new() } };
                        self.touch();
                    }
                }
            }
        });
        let Some(i) = idx else { return hint(ui, tr("Виберіть, що має зробити комп'ютер.")) };
        let w = ui.available_width() - 10.0;
        let mut changed = false;
        ui.add_space(6.0);
        match &mut self.cfg.actions[i] {
            Action::None => {}
            Action::Run { path, args } => {
                ui.label(tr("Програма"));
                changed |= ui.add(egui::TextEdit::singleline(path).hint_text(if cfg!(target_os = "macos") { "/Applications/Program.app" } else { r"C:\Program Files\…\program.exe" }).desired_width(w)).changed();
                #[cfg(any(windows, target_os = "macos"))]
                if ui.button(tr("Вибрати файл…")).clicked() {
                    if let Some(f) = rfd::FileDialog::new().add_filter(tr("Програми"), if cfg!(target_os = "macos") { &["app", "command", "sh"][..] } else { &["exe", "lnk", "bat", "cmd"][..] }).pick_file() { *path = f.display().to_string(); changed = true; }
                }
                ui.label(tr("Параметри, якщо треба"));
                changed |= ui.add(egui::TextEdit::singleline(args).desired_width(w)).changed();
            }
            Action::Open { target } => {
                ui.label(tr("Тека, файл або адреса"));
                changed |= ui.add(egui::TextEdit::singleline(target).hint_text(if cfg!(target_os = "macos") { tr("~/Проєкти або https://…") } else { tr("D:\\Проєкти або https://…") }).desired_width(w)).changed();
                #[cfg(any(windows, target_os = "macos"))]
                ui.horizontal(|ui| {
                    if ui.button(tr("Тека…")).clicked() { if let Some(f) = rfd::FileDialog::new().pick_folder() { *target = f.display().to_string(); changed = true; } }
                    if ui.button(tr("Файл…")).clicked() { if let Some(f) = rfd::FileDialog::new().pick_file() { *target = f.display().to_string(); changed = true; } }
                });
            }
            Action::Text { text } => {
                ui.label(tr("Текст, який надрукує макропад"));
                changed |= ui.add(egui::TextEdit::multiline(text).desired_rows(4).desired_width(w)).changed();
                hint(ui, tr("Працює за будь-якої розкладки. Паролі сюди не пишіть: файл налаштувань не зашифрований."));
                if cfg!(target_os = "macos") { hint(ui, tr("Щоб друкувати, дозвольте Macropad Ember у параметрах Mac: «Приватність і безпека», «Доступність».")); }
            }
        }
        if changed { self.touch(); }
        hint(ui, tr("Дії виконуються, лише поки програма працює біля годинника."));
    }
    fn page_programs(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut ch = ui.checkbox(&mut self.cfg.auto_layer, tr("Перемикати шар, коли відкриваю програму")).changed();
            ui.horizontal(|ui| {
                ui.label(tr("Для всіх інших програм:"));
                let mut l = self.cfg.default_layer;
                ch |= self.layer_box(ui, "def", &mut l);
                self.cfg.default_layer = l;
            });
            if ch { self.touch(); }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            head(ui, tr("Програми"));
            let b = ui.menu_button(tr("Додати з відкритих"), |ui| {
                if self.programs.is_empty() { hint(ui, tr("Відкрийте потрібну програму й спробуйте ще раз.")); }
                for e in self.programs.clone() {
                    if ui.button(&e).clicked() { self.add_rule(e); ui.close(); }
                }
            });
            if b.response.clicked() {
                #[cfg(any(windows, target_os = "macos"))]
                { self.programs = crate::win::open_programs(); }
                self.programs.retain(|e| self.cfg.rule_for(e).is_none());
            }
            if ui.button(tr("Додати за назвою")).clicked() { self.cfg.rules.insert(0, Rule::default()); self.touch(); }
        });
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let mut del = None;
            for i in 0..self.cfg.rules.len() {
                let mut r = self.cfg.rules[i].clone();
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut r.exe).hint_text(if cfg!(target_os = "macos") { "Safari" } else { "program.exe" }).desired_width(240.0));
                        ui.label(tr("шар"));
                        self.layer_box(ui, ("rule", i), &mut r.layer);
                        let mut own = r.light.is_some();
                        if ui.checkbox(&mut own, tr("своє світло")).changed() { r.light = own.then(|| Light { mode: 1, ..self.light }); }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.button(tr("Прибрати")).clicked() { del = Some(i); });
                    });
                    if let Some(l) = &mut r.light { ui.add_space(6.0); light_editor(ui, &format!("rl{i}"), l); }
                });
                ui.add_space(6.0);
                if r != self.cfg.rules[i] { self.cfg.rules[i] = r; self.touch(); }
            }
            if let Some(i) = del { self.cfg.rules.remove(i); self.touch(); }
        });
    }
    fn add_rule(&mut self, exe: String) { self.cfg.rules.insert(0, Rule { exe, layer: 6, light: None }); self.touch(); }
    fn layer_box(&self, ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, l: &mut usize) -> bool {
        let old = *l;
        egui::ComboBox::from_id_salt(id).width(150.0).selected_text(self.layer_title(*l)).show_ui(ui, |ui| {
            for n in (0..LAYERS).filter(|n| *n != SETUP_LAYER) { ui.selectable_value(l, n, self.layer_title(n)); }
        });
        old != *l
    }
    fn time_row(ui: &mut Ui, name: &str, t: &mut u16) {
        let text = |t: u16| match t { 0 => tr("ніколи").to_string(), 1..=59 => format!("{t} {}", tr("с#")), 60..=3599 => format!("{} {}", t / 60, tr("хв#")), _ => format!("{} {}", t / 3600, tr("год#")) };
        ui.label(name);
        egui::ComboBox::from_id_salt(name).width(120.0).selected_text(text(*t)).show_ui(ui, |ui| {
            for v in [0, 3, 10, 25, 60, 120, 300, 600, 900, 1800, 3600, 7200, 14400, 28800] { ui.selectable_value(t, v, text(v)); }
        });
        ui.end_row();
    }
    fn set_idle(&mut self, i: Idle) {
        if i != self.idle && self.send(proto::set_idle(&i), 13) { self.idle = i; self.remember(); }
    }
    /// Explains why the settings below are grey
    fn can_idle(&self, ui: &mut Ui) -> bool {
        let ok = self.pad.is_some() && self.firmware >= 6;
        if self.pad.is_some() && !ok { ui.label(RichText::new(tr("Для цього потрібна прошивка v6 або новіша: вкладка «Інше».")).color(AMBER)); }
        ok
    }
    fn page_screen(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            head(ui, tr("Що показувати"));
            let a = ui.checkbox(&mut self.cfg.show_volume, tr("Гучність у відсотках")).changed();
            let b = ui.checkbox(&mut self.cfg.show_track, tr("Назва треку, що грає")).changed();
            if a || b { self.touch(); }
        });
        ui.add_space(10.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            head(ui, tr("Коли макропад ніхто не чіпає"));
            let on = self.can_idle(ui);
            let mut i = self.idle;
            ui.add_enabled_ui(on, |ui| {
                ui.horizontal(|ui| {
                    for (n, face, sleep, dark) in [(tr("Завжди оглядається"), 3, 0, 0), (tr("Дрімає, але не гасне"), 25, 120, 0), (tr("Дрімає й гасне"), 25, 120, 300), (tr("Завжди підписи клавіш"), 0, 0, 0)] {
                        if chip(ui, (i.face, i.sleep, i.dark) == (face, sleep, dark), n) { (i.face, i.sleep, i.dark) = (face, sleep, dark); }
                    }
                });
                ui.add_space(4.0);
                egui::Grid::new("idle").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    Self::time_row(ui, tr("Почне оглядатися через"), &mut i.face);
                    Self::time_row(ui, tr("Засне через"), &mut i.sleep);
                    Self::time_row(ui, tr("Екран згасне через"), &mut i.dark);
                });
            });
            self.set_idle(i);
            if (i.face, i.sleep, i.dark) == (0, 0, 0) { ui.label(RichText::new(tr("Підписи, що світять постійно, з часом вигорають на такому екрані. Краще лишіть хоч якийсь сон.")).size(13.0).color(AMBER)); }
            else if i.dark == 0 { hint(ui, tr("Якщо екран не гасне, обличчя за 5 хвилин тьмянішає й повільно блукає, щоб екран не вигорав.")); }
        });
    }
    fn page_light(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            head(ui, tr("Звичайне світло"));
            hint(ui, tr("Зміни видно на макропаді одразу. Щоб лишилися назавжди, збережіть."));
            ui.add_space(8.0);
            let on = self.pad.is_some();
            ui.add_enabled_ui(on, |ui| {
                let mut l = self.light;
                if light_editor(ui, "main", &mut l) { self.light = l; self.light_shown = true; self.send(proto::light(&l, false), 2); }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if chip(ui, self.light_shown, tr("Зберегти в макропаді")) && self.send(proto::light(&self.light.clone(), true), 2) { self.light_shown = false; self.remember(); self.say(tr("Світло збережено"), true); }
                    if self.light_shown && chip(ui, false, tr("Скасувати")) {
                        self.send(proto::light_saved(), 2);
                        self.light_shown = false;
                        if let Some(Ok(m)) = self.pad.as_mut().map(|p| p.ask(&proto::hello(), 2)) { self.light = proto::parse_hello(&m).light; }
                    }
                });
            });
        });
        ui.add_space(10.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            head(ui, tr("Коли макропад ніхто не чіпає"));
            let on = self.can_idle(ui);
            let mut i = self.idle;
            ui.add_enabled_ui(on, |ui| {
                egui::Grid::new("lidle").num_columns(4).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label(tr("Пригасити до"));
                    egui::ComboBox::from_id_salt("dim").width(120.0).selected_text(format!("{} %", i.dim)).show_ui(ui, |ui| {
                        for v in [5, 10, 25, 50, 75] { ui.selectable_value(&mut i.dim, v, format!("{v} %")); }
                    });
                    ui.end_row();
                    Self::time_row(ui, tr("Пригасити через"), &mut i.dim_after);
                    Self::time_row(ui, tr("Вимкнути через"), &mut i.light_off);
                });
            });
            self.set_idle(i);
            hint(ui, tr("Будь-який дотик одразу повертає повне світло."));
        });
        ui.add_space(10.0);
        hint(ui, tr("Своє світло для окремої програми: вкладка «Програми», позначка «своє світло»."));
        hint(ui, tr("Насичені кольори яскравіші за білий: струм USB обмежений, і прошивка за цим стежить."));
    }
    fn page_more(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            self.updates(ui);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                head(ui, tr("Мова"));
                for (l, n) in [("", tr("Як у системі")), ("uk", "Українська"), ("en", "English")] {
                    if chip(ui, self.cfg.lang == l, n) {
                        self.cfg.lang = l.into();
                        i18n::choose(l);
                        self.touch();
                        if self.firmware >= 6 && self.pad.is_some() { self.send(proto::language(i18n::ukrainian()), 3); }
                    }
                }
                hint(ui, tr("Макропад перемикається разом із програмою."));
            });
            ui.add_space(10.0);
            ui.add_enabled_ui(self.pad.is_some() && self.firmware >= 7, |ui| ui.horizontal(|ui| {
                head(ui, tr("Клавіші для#sys"));
                for (n, t) in [(0, tr("Автоматично")), (1, "Windows"), (2, "macOS")] {
                    if chip(ui, self.system == n, t) && self.system != n && self.send(proto::system(n), 3) { self.system = n; self.try_at = Instant::now(); }
                }
                hint(ui, if keys::mac() { tr("Зараз: macOS. Ctrl стає Cmd, сполучення звичні для Mac.") } else { tr("Зараз: Windows.") });
            }));
            ui.add_space(10.0);
            head(ui, tr("Програма"));
            #[cfg(any(windows, target_os = "macos"))]
            if crate::win::installed() {
                hint(ui, tr("Встановлено в систему, файл із завантажень більше не потрібен."));
            } else {
                if chip(ui, true, tr("Встановити на цей комп'ютер")) {
                    if self.save_at.is_some() { self.save(); }
                    match crate::win::install() {
                        Ok(()) => std::process::exit(0),
                        Err(e) => self.say(format!("{}: {e}", tr("Не встановлено")), false),
                    }
                }
                hint(ui, if cfg!(target_os = "macos") { tr("Скопіює програму в теку «Програми» й запускатиме разом із системою.") } else { tr("Покладе програму у вашу теку, додасть у меню «Пуск» і запускатиме разом із Windows. Права адміністратора не потрібні.") });
            }
            if ui.checkbox(&mut self.autostart, tr("Запускати разом із системою")).changed() {
                #[cfg(any(windows, target_os = "macos"))]
                if let Err(e) = crate::win::set_autostart(self.autostart) { self.autostart = !self.autostart; self.say(format!("{}: {e}", tr("Система не дозволила")), false); }
            }
            ui.add_space(10.0);
            head(ui, tr("Клавіші"));
            hint(ui, tr("Копія розкладки зберігається на комп'ютері, щоб повернути її після оновлення прошивки."));
            ui.horizontal(|ui| {
                let (on, same) = (self.pad.is_some(), self.cfg.backup.as_ref() == Some(&self.map));
                if ui.add_enabled(on && self.cfg.backup.is_some() && !same, egui::Button::new(tr("Повернути мою розкладку"))).clicked() { self.restore(); }
                if ui.add_enabled(on && self.map != factory(), egui::Button::new(tr("Скинути до заводської"))).clicked() { self.write_all(factory()); }
            });
        });
    }
    fn updates(&mut self, ui: &mut Ui) {
        head(ui, tr("Оновлення"));
        ui.horizontal(|ui| {
            ui.label(format!("{} {}", tr("Програма#v"), update::VERSION));
            ui.add_space(12.0);
            if self.pad.is_some() { ui.label(format!("{} {}", tr("Прошивка макропада"), if self.firmware >= 6 { format!("v{}", self.firmware) } else { tr("стара#fw").into() })); }
            ui.add_space(12.0);
            ui.hyperlink_to(RichText::new(tr("Сторінка проєкту")).color(AMBER), update::REPO);
        });
        let now = self.job.as_ref().and_then(|j| j.lock().ok().map(|j| j.now));
        if let Some(now) = now {
            ui.horizontal(|ui| { ui.spinner(); ui.label(RichText::new(now).color(AMBER)); });
        } else {
            ui.horizontal(|ui| {
                if let Some(r) = self.release.clone() {
                    let (app, pad) = self.news(&r);
                    if app && chip(ui, true, &format!("{} {}", tr("Оновити програму до"), r.app)) {
                        let r = r.clone();
                        if self.save_at.is_some() { self.save(); }
                        self.quiet = false;
                        self.work(tr("Завантажую…"), move |_| {
                            let s = std::process::Command::new(r.app_file()?).arg("--install").status().map_err(|e| e.to_string())?;
                            if s.success() { Ok(Done::App) } else { Err(tr("закрийте стару програму: значок біля годинника, «Вийти»").into()) }
                        });
                    }
                    // The program first: it may know more about the new firmware
                    if pad && !app && chip(ui, true, &format!("{} v{}", tr("Оновити макропад до"), r.firmware)) { self.flash(Some(r.firmware), move || r.firmware_file()); }
                }
                if ui.button(tr("Перевірити зараз")).clicked() { self.quiet = false; self.check_updates(); }
                #[cfg(any(windows, target_os = "macos"))]
                if ui.button(tr("Прошити з файлу…")).clicked() {
                    if let Some(f) = rfd::FileDialog::new().add_filter("UF2", &["uf2"]).pick_file() { self.flash(None, move || std::fs::read(f).map_err(|e| e.to_string())); }
                }
            });
        }
        if ui.checkbox(&mut self.cfg.check_updates, tr("Перевіряти оновлення раз на день")).changed() { self.touch(); }
        hint(ui, tr("Програма питає GitHub, чи є новіша версія, і нічого про вас не надсилає."));
    }
    fn write_all(&mut self, m: Keymap) {
        let r = self.pad.as_mut().map_or(Err(tr("макропад не під'єднано").into()), |p| proto::write_keymap(p.as_mut(), &m));
        match r {
            Ok(()) => { self.map = m; self.offer_backup = false; self.say(tr("Розкладку записано"), true); }
            Err(e) => { self.say(format!("{}: {e}", tr("Не записано")), false); self.pad = None; }
        }
    }
    fn restore(&mut self) {
        let Some(b) = self.cfg.backup.clone() else { return };
        let light_and_idle = proto::Saved { map: None, ..self.saved() };
        if let Some(p) = &mut self.pad {
            let _ = light_and_idle.put(p.as_mut(), self.firmware);
            if let Some(l) = light_and_idle.light { self.light = l; }
            if let (Some(i), true) = (light_and_idle.idle, self.firmware >= 6) { self.idle = i; }
        }
        self.write_all(b);
    }
}

fn hid(k: egui::Key) -> Option<u16> {
    use egui::Key::*;
    let n = k.name();
    let b = n.as_bytes();
    if b.len() == 1 && b[0].is_ascii_uppercase() { return Some(4 + (b[0] - b'A') as u16); }
    if b.len() == 1 && b[0].is_ascii_digit() { return Some(if b[0] == b'0' { 0x27 } else { 0x1E + (b[0] - b'1') as u16 }); }
    if let Some(f) = n.strip_prefix('F').and_then(|f| f.parse::<u16>().ok()) { return match f { 1..=12 => Some(0x39 + f), 13..=24 => Some(0x5B + f), _ => None }; }
    Some(match k {
        Enter => 0x28, Escape => 0x29, Backspace => 0x2A, Tab => 0x2B, Space => 0x2C, Minus => 0x2D, Equals | Plus => 0x2E, OpenBracket => 0x2F, CloseBracket => 0x30, Backslash => 0x31,
        Semicolon => 0x33, Quote => 0x34, Backtick => 0x35, Comma => 0x36, Period => 0x37, Slash => 0x38, Insert => 0x49, Home => 0x4A, PageUp => 0x4B, Delete => 0x4C, End => 0x4D, PageDown => 0x4E,
        ArrowRight => 0x4F, ArrowLeft => 0x50, ArrowDown => 0x51, ArrowUp => 0x52,
        _ => return None,
    })
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.job_end();
        self.care();
        if self.save_at.is_some_and(|t| t <= Instant::now()) { self.save(); }
        if self.save_at.is_none() && Self::file_time() != self.stamp { self.stamp = Self::file_time(); self.cfg = Config::load(); } // changed from the tray menu
        ui.ctx().request_repaint_after(Duration::from_millis(500));
        egui::Frame::new().fill(BG).inner_margin(18.0).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.horizontal(|ui| {
                for (t, n) in [(Tab::Keys, tr("Клавіші")), (Tab::Programs, tr("Програми")), (Tab::Screen, tr("Екран")), (Tab::Light, tr("Світло")), (Tab::More, tr("Інше"))] {
                    if chip(ui, self.tab == t, n) { self.tab = t; self.capture = false; }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (c, s) = if self.pad.is_some() { (GOOD, tr("Макропад на зв'язку")) } else { (Color32::from_rgb(235, 110, 90), tr("Макропад не знайдено")) };
                    ui.label(RichText::new(s).color(TEXT));
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 5.0, c);
                    if let Some((s, good, t)) = &self.note {
                        if t.elapsed() < Duration::from_secs(6) { ui.add_space(12.0); ui.label(RichText::new(s).color(if *good { GOOD } else { AMBER })); }
                    }
                });
            });
            ui.add_space(6.0);
            if let (Some(r), true) = (&self.release, self.tab != Tab::More) {
                if self.news(r) != (false, false) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("Є новіша версія")).color(AMBER));
                        if chip(ui, true, tr("Показати")) { self.tab = Tab::More; }
                    });
                }
            }
            if self.offer_backup {
                ui.horizontal(|ui| {
                    ui.label(tr("Макропад щойно прошито, і клавіші в ньому заводські. Повернути ваші?"));
                    if chip(ui, true, tr("Повернути")) { self.restore(); }
                    if chip(ui, false, tr("Лишити заводські")) { self.offer_backup = false; self.cfg.backup = Some(self.map.clone()); self.touch(); }
                });
            }
            ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, LINE));
            ui.add_space(14.0);
            match self.tab { Tab::Keys => self.page_keys(ui), Tab::Programs => self.page_programs(ui), tab => {
                egui::ScrollArea::vertical().id_salt(tab as u8).auto_shrink([false, false]).show(ui, |ui| match tab { Tab::Screen => self.page_screen(ui), Tab::Light => self.page_light(ui), _ => self.page_more(ui) });
            } }
        });
        #[cfg(not(windows))]
        demo::shoot(self, ui);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if self.save_at.is_some() { self.save(); }
        if self.light_shown { self.send(proto::light_saved(), 2); }
    }
}
pub fn run() {
    let icon = egui::IconData { rgba: crate::icon(64), width: 64, height: 64 };
    let o = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Macropad Ember").with_inner_size([1040.0, 640.0]).with_min_inner_size([940.0, 580.0]).with_icon(icon),
        centered: true,
        // The bundle hides in the menu bar, but its window should behave like any other
        #[cfg(target_os = "macos")]
        event_loop_builder: Some(Box::new(|b| {
            use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
            b.with_activation_policy(ActivationPolicy::Regular).with_activate_ignoring_other_apps(true);
        })),
        ..Default::default()
    };
    let r = eframe::run_native("Macropad Ember", o, Box::new(|cc| {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.all_styles_mut(|s| {
            for (_, f) in s.text_styles.iter_mut() { f.size = f.size.max(14.5); }
            s.spacing.button_padding = vec2(11.0, 6.0);
            s.spacing.item_spacing = vec2(8.0, 7.0);
            s.spacing.interact_size.y = 28.0;
            let v = &mut s.visuals;
            v.panel_fill = BG;
            v.window_fill = CARD;
            v.override_text_color = Some(TEXT);
            v.text_edit_bg_color = Some(Color32::from_rgb(20, 21, 25));
            v.selection.bg_fill = Color32::from_rgb(150, 98, 12);
            for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] { w.corner_radius = CornerRadius::same(8); }
            v.widgets.inactive.weak_bg_fill = Color32::from_rgb(46, 49, 57);
            v.widgets.inactive.bg_fill = Color32::from_rgb(60, 64, 74);
        });
        Ok(Box::new(App::new()))
    }));
    if let Err(e) = r { eprintln!("window: {e}"); }
}

#[cfg(not(windows))]
pub mod demo {
    //! Pretend pad and screenshots, for working on the window without the real ones
    use super::*;
    #[allow(dead_code)]
    #[derive(Default)]
    pub struct Desk;
    impl update::Rig for Desk {
        fn drives(&mut self) -> Vec<std::path::PathBuf> { vec![] }
        fn pad(&mut self) -> Option<Box<dyn Pad>> { None }
        fn wait(&mut self) { std::thread::sleep(Duration::from_millis(5)); }
    }
    pub struct Demo(pub Keymap);
    impl Pad for Demo {
        fn ask(&mut self, m: &proto::Msg, _: usize) -> Result<proto::Msg, String> {
            let mut r = *m;
            match (m[0], m[1]) {
                (0x12, _) => {
                    let off = u16::from_be_bytes([m[1], m[2]]) as usize;
                    for i in 0..m[3] as usize {
                        let (w, b) = ((off + i) / 2, (off + i) % 2);
                        let (l, k) = (w / 12, w % 12);
                        r[4 + i] = if k < 10 { self.0.keys[l][k].to_be_bytes()[b] } else { 0 };
                    }
                }
                (0xD9, 0x0D) => for i in 0..6 {
                    let k = m[3] as usize + i;
                    for n in 0..2 { let c = if k < 10 { self.0.taps[m[2] as usize][k][n] } else { 0 }; r[4 + i * 4 + n * 2..][..2].copy_from_slice(&c.to_be_bytes()); }
                },
                (0xD9, 0x0E) => self.0.taps[m[2] as usize][m[3] as usize][m[4] as usize] = u16::from_be_bytes([m[5], m[6]]),
                (5, l) => { let k = m[2] as usize * 3 + m[3] as usize; self.0.keys[l as usize][k] = u16::from_be_bytes([m[4], m[5]]); }
                (0xD9, 1) => r[2..16].copy_from_slice(&[2, 8, 0, 19, 4, 20, 255, 255, 60, 1, 7, 0, (cfg!(target_os = "macos") || std::env::var_os("M9_MAC").is_some()) as u8, 0]),
                (0xD9, 0x11) => r = proto::set_idle(&Idle::default()),
                (0xD9, 0x0B) => { let k = self.0.knob[m[2] as usize]; r[4..6].copy_from_slice(&k[0].to_be_bytes()); r[6..8].copy_from_slice(&k[1].to_be_bytes()); }
                (0xD9, 0x0C) => self.0.knob[m[2] as usize][m[3] as usize] = u16::from_be_bytes([m[4], m[5]]),
                _ => {}
            }
            Ok(r)
        }
    }
    pub fn shoot(app: &mut App, ui: &Ui) {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let Some(dir) = std::env::var_os("M9_SHOT") else { return };
        let ctx = ui.ctx();
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        ctx.request_repaint();
        let step = n / 12;
        match (step, n % 12) {
            (0, 1) => {}
            (1, 0) => { app.layer = 1; app.select(Sel::Key(4)); }
            (2, 0) => { app.layer = 6; app.select(Sel::Key(0)); app.assign(ACT); app.cfg.actions[0] = Action::Run { path: r"C:\Program Files\Elegoo\elegoo-slicer.exe".into(), args: "".into() }; app.cfg.layers[6].labels[0] = tr("Слайсер").into(); app.kind = Kind::Action; }
            (3, 0) => { app.layer = 0; app.map.taps[0][4][0] = 0x0119; app.select(Sel::Press); app.tap = 1; app.select(Sel::Press); }
            (4, 0) => { app.tab = Tab::Programs; app.cfg.rules[0].light = Some(Light { mode: 1, hue: 20, ..Default::default() }); }
            (5, 0) => app.tab = Tab::Light,
            (6, 0) => app.tab = Tab::Screen,
            (7, 0) => app.tab = Tab::More,
            (8, 0) => {
                // A window of the system over ours: it must come, and go by Escape
                #[cfg(target_os = "macos")]
                {
                    let to = std::path::Path::new(&dir).join("dialog.png");
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_secs(4));
                        let _ = std::process::Command::new("screencapture").arg("-x").arg(to).status();
                        let _ = std::process::Command::new("osascript").args(["-e", "tell application \"System Events\" to key code 53"]).status();
                    });
                    eprintln!("dialog gave {:?}", rfd::FileDialog::new().add_filter("UF2", &["uf2"]).pick_file());
                }
            }
            (9, _) => std::process::exit(0),
            (_, 9) => { let _ = std::process::Command::new(if cfg!(target_os = "macos") { "screencapture" } else { "import" }).args(if cfg!(target_os = "macos") { &["-x"][..] } else { &["-window", "root"][..] }).arg(std::path::Path::new(&dir).join(format!("s{step}.png"))).status(); }
            _ => {}
        }
    }
}
