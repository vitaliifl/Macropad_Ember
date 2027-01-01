use crate::{config::*, i18n, keys, proto, ui, update};
use std::path::PathBuf;
#[test]
fn keymap_round_trip() {
    let mut p = ui::demo::Demo(ui::factory());
    p.0.keys[7][8] = 0x1234;
    p.0.knob[5] = [0x0102, 0x7E1E];
    p.0.taps[7][5] = [1, 2];
    p.0.taps[7][6] = [0x0304, 0x7E08];
    p.0.taps[0][9] = [9, 10];
    let m = proto::read_keymap(&mut p).unwrap();
    assert_eq!(m, p.0);
    let mut q = ui::demo::Demo(ui::factory());
    proto::write_keymap(&mut q, &m).unwrap();
    assert_eq!(q.0, m);
}
#[test]
fn texts_fit() {
    let l = proto::label(1, 2, "Дуже довгий підпис клавіші");
    assert!(std::str::from_utf8(&l[4..23]).unwrap().starts_with("Дуже"));
    let long = "Їжак — «співає» ґречно… ".repeat(12);
    let parts = proto::track(&long);
    let mut b = vec![];
    for m in &parts {
        assert_eq!(m[2] as usize, b.len());
        b.extend_from_slice(&m[5..5 + m[3] as usize]);
    }
    assert_eq!(parts[0][4] as usize, b.len());
    assert!(b.len() <= 120 && String::from_utf8(b).unwrap().starts_with("Їжак - \"співає\" гречно..."));
    assert_eq!(proto::screen_text("Beyoncé – Déjà Vu"), "Beyonce - Deja Vu");
}
#[test]
fn settings() {
    let c = Config::parse(r#"{"rules":[{"exe":"A.EXE","layer":99}],"actions":[],"layers":[],"default_layer":50}"#).unwrap();
    assert_eq!((c.layers.len(), c.actions.len(), c.default_layer), (8, 24, 7));
    assert_eq!(c.rule_for("a.exe").unwrap().layer, 7);
    let d = Config { backup: Some(ui::factory()), ..Default::default() };
    assert_eq!(Config::parse(&serde_json::to_string(&d).unwrap()).unwrap(), d);
}
/// Names depend on the system that the pad works for, so the two don't run at once
static NAMES: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[test]
fn mac_names() {
    let _one = NAMES.lock();
    i18n::choose("uk");
    keys::set_mac(true);
    let c = Config::default();
    assert_eq!(keys::describe(0x0106, &c), "Cmd + C");
    assert_eq!(keys::describe(0x0806, &c), "Ctrl + C");
    assert_eq!(keys::describe(0x0807, &c), "Показати робочий стіл");
    assert_eq!(keys::describe(0x1807, &c), "Ctrl + D"); // the same keys, but really these
    assert_eq!(keys::describe(0x012B, &c), "Ctrl + Tab");
    assert_eq!(keys::describe(0x112B, &c), "Cmd + Tab");
    assert_eq!(keys::shortcut(keys::pressed(true, false) | 7), 0x1807);
    assert_eq!(keys::shortcut(keys::pressed(false, true) | 6), 0x0106);
    assert_eq!((keys::auto_label(0x0819, 0), keys::auto_label(0x010E, 0)), ("Пошук".into(), "C+K".into()));
    keys::set_mac(false);
    assert_eq!(keys::shortcut(0x1807), 0x0807);
}
#[test]
fn names() {
    let _one = NAMES.lock();
    i18n::choose("uk");
    keys::set_mac(false);
    let c = Config::default();
    assert_eq!(keys::describe(0x0A16, &c), "Shift + Win + S");
    assert_eq!(keys::describe(0x43A8, &c), "Вимкнути звук (утримати: налаштування)");
    assert_eq!(keys::auto_label(0x0A16, 0), "Знімок");
}
#[test]
fn dump_for_firmware() {
    let mut all = vec![proto::hello(), proto::layer(4), proto::layer(3), proto::volume(30, false), proto::volume(45, true)];
    all.extend(proto::track("Depeche Mode – Enjoy the Silence (Remastered) — дуже довга назва"));
    all.extend([proto::label(4, 8, "Відміняємо все"), proto::title(7, "Моя назва шару"), proto::set_knob(5, true, 0x7E08), proto::set_tap(6, 9, true, 0x0A16), proto::light(&Light { mode: 1, hue: 9, sat: 8, val: 7, speed: 6 }, false), proto::light_saved(), proto::language(true), proto::set_idle(&IDLE), proto::get_idle(), proto::bootloader(), proto::bye()]);
    let s: String = all.iter().map(|m| m.iter().map(|b| format!("{b:02x}")).collect::<String>() + "\n").collect();
    std::fs::write(std::env::temp_dir().join("m9msgs.txt"), s).unwrap();
}
#[test]
fn old_copy_is_brought_up_to_date() {
    let mut old = serde_json::to_value(ui::factory()).unwrap();
    old.as_object_mut().unwrap().remove("taps");
    old["keys"][0][0] = 0xAC.into();
    old["keys"][0][1] = 0xAE.into();
    old["keys"][0][2] = 0xAB.into();
    for l in [0, 1, 2, 4, 5, 6, 7] { old["keys"][l][9] = 0x43A8.into(); }
    old["keys"][1][3] = 77.into(); // changed by the user
    let c = Config::parse(&serde_json::json!({ "backup": old }).to_string()).unwrap();
    let mut want = ui::factory();
    want.keys[1][3] = 77;
    assert_eq!(c.backup, Some(want));
}

const IDLE: proto::Idle = proto::Idle { face: 3, sleep: 0, dark: 28800, dim_after: 600, light_off: 300, dim: 10 };
#[test]
fn idle_round_trip() { assert_eq!(proto::parse_idle(&proto::set_idle(&IDLE)), IDLE); }
/// Every Ukrainian text of the program has an English one, and no English text is left unused
#[test]
fn translated() {
    let src = [include_str!("ui.rs"), include_str!("win.rs"), include_str!("link.rs"), include_str!("tray.rs"), include_str!("keys.rs"), include_str!("update.rs"), include_str!("mac.rs")].concat();
    let mut texts = vec![];
    for line in src.lines().filter(|l| !l.trim_start().starts_with("//")) {
        let parts: Vec<&str> = line.split('"').collect();
        texts.extend(parts.iter().skip(1).step_by(2).map(|s| s.replace("\\\\", "\\")).filter(|s| s.chars().any(|c| ('\u{400}'..='\u{4ff}').contains(&c))));
    }
    for s in &texts {
        assert!(s == "Українська" || i18n::EN.iter().any(|(u, _)| u == s), "no English for: {s}");
    }
    for (n, (u, e)) in i18n::EN.iter().enumerate() {
        assert!(!e.chars().any(|c| ('\u{400}'..='\u{4ff}').contains(&c)), "{e}");
        assert!(!i18n::EN[..n].iter().any(|(v, _)| u == v), "twice: {u}");
        assert!(texts.iter().any(|s| s == u), "not used: {u}");
    }
}
#[test]
fn signature() {
    let k = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new([7; 32]));
    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let json = br#"{"app":"1.10.0","app_sha256":"aa","mac_sha256":"cc","firmware":7,"firmware_sha256":"bb"}"#;
    let (sig, key) = (hex(&*k.sk.sign(json, None)), hex(&*k.pk));
    assert!(update::open(json, &sig, &key).unwrap().newer_app());
    assert!(update::open(&json.map(|b| if b == b'7' { b'8' } else { b }), &sig, &key).is_none());
    assert!(update::open(json, &sig, include_str!("../release.pub")).is_none());
    assert!(update::open(json, "", &key).is_none());
    let bad = br#"{"app":"../1","app_sha256":"aa","firmware":7,"firmware_sha256":"bb"}"#;
    assert!(update::open(bad, &hex(&*k.sk.sign(bad, None)), &key).is_none());
}
/// A desk with a pad that reboots into a drive when asked, and comes back once a file is there
struct Desk { dir: PathBuf, boot: std::rc::Rc<std::cell::Cell<bool>>, got: std::rc::Rc<std::cell::RefCell<Vec<proto::Msg>>>, waits: u32, firmware: u8, extra: usize }
struct Fake(std::rc::Rc<std::cell::Cell<bool>>, std::rc::Rc<std::cell::RefCell<Vec<proto::Msg>>>, u8);
impl proto::Pad for Fake {
    fn ask(&mut self, m: &proto::Msg, _: usize) -> Result<proto::Msg, String> {
        self.1.borrow_mut().push(*m);
        if *m == proto::bootloader() { self.0.set(true); }
        let mut r = *m;
        if m[..2] == [0xD9, 1] { r[2] = 2; r[3] = 8; r[12] = self.2; }
        Ok(r)
    }
}
impl update::Rig for Desk {
    fn drives(&mut self) -> Vec<PathBuf> {
        let mut v = vec![self.dir.join("other"); self.extra];
        if self.boot.get() && !self.dir.join("macropad.uf2").exists() { v.push(self.dir.clone()); }
        v
    }
    fn pad(&mut self) -> Option<Box<dyn proto::Pad>> {
        let done = self.dir.join("macropad.uf2").exists();
        (!self.boot.get() || done).then(|| Box::new(Fake(self.boot.clone(), self.got.clone(), if done { 7 } else { self.firmware })) as _)
    }
    fn wait(&mut self) { self.waits += 1; if self.firmware < 6 && self.waits == 9 { self.boot.set(true); } }
}
#[test]
fn flashing() {
    let mut block = [0u8; 512];
    for (at, v) in [(0, 0x0A32_4655u32), (4, 0x9E5D_5157), (28, 0xE48B_FF56), (508, 0x0AB1_6F30)] { block[at..at + 4].copy_from_slice(&v.to_le_bytes()); }
    let file = [block, block].concat();
    let saved = proto::Saved { map: Some(ui::factory()), light: Some(Light::default()), idle: Some(IDLE), ukrainian: true };
    let run = |name: &str, firmware, want, extra, file: &[u8]| {
        let dir = std::env::temp_dir().join(format!("m9flash-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut d = Desk { dir: dir.clone(), boot: Default::default(), got: Default::default(), waits: 0, firmware, extra };
        let r = update::flash(&mut d, file, firmware >= 6, want, &saved, &|_| {});
        let written = std::fs::read(dir.join("macropad.uf2")).ok();
        let _ = std::fs::remove_dir_all(&dir);
        let got = d.got.borrow().clone();
        (r, written, got)
    };
    let (r, w, got) = run("a", 6, Some(7), 1, &file); // another Pico is there and stays alone
    assert_eq!((r, w.as_deref()), (Ok(()), Some(&file[..])));
    assert!(got.contains(&proto::set_idle(&IDLE)) && got.contains(&proto::light(&Light::default(), true)) && got.contains(&proto::set_key(7, 9, saved.map.as_ref().unwrap().keys[7][9])));
    assert_eq!(run("b", 5, Some(7), 0, &file).0, Ok(())); // the user holds the key while plugging in
    assert!(!run("b2", 5, Some(7), 0, &file).2.contains(&proto::bootloader()));
    assert!(run("c", 6, Some(8), 0, &file).0.is_err()); // came back with another firmware
    assert!(run("d", 5, None, 2, &file).0.is_err());
    let (r, w, got) = run("e", 6, None, 0, &file[..700]);
    assert!(r.is_err() && w.is_none() && got.is_empty());
}

#[test]
fn candidates() {
    assert!(update::newer("1.3.0", "1.3.0-rc.1") && update::newer("1.3.1", "1.3.0") && update::newer("1.10.0", "1.9.9"));
    assert!(!update::newer("1.2.0", "1.3.0-rc.1") && !update::newer("1.3.0", "1.3.0") && !update::newer("1.3.0-rc.1", "1.3.0"));
}
/// Writes the icon for the Mac bundle: M9_ICON=file cargo test icon_file
#[test]
fn icon_file() {
    if let Some(f) = std::env::var_os("M9_ICON") { std::fs::write(f, crate::icon(824)).unwrap(); }
}
