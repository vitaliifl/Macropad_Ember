//! Updates from GitHub releases. A release carries `latest.json`, signed with the author's key,
//! so nobody who only gets hold of the GitHub account or the connection can slip in another program.
use crate::i18n::tr;
use crate::proto::{self, Pad, Saved};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub const REPO: &str = "https://github.com/vitaliifl/Macropad_Ember";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const KEY: &str = include_str!("../release.pub");
const RP2040: u32 = 0xE48B_FF56;

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Release {
    pub app: String,
    app_sha256: String,
    pub firmware: u8,
    firmware_sha256: String,
    /// Empty in releases without a program for the Mac
    #[serde(default)]
    mac_sha256: String,
}
fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
fn unhex(s: &str) -> Vec<u8> { (0..s.len() / 2).filter_map(|i| u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()).collect() }
/// A candidate such as 1.3.0-rc.1 comes before 1.3.0
fn numbers(v: &str) -> (Vec<u32>, bool) {
    let (n, tail) = v.split_once('-').map_or((v, false), |(n, _)| (n, true));
    (n.split('.').map(|n| n.parse().unwrap_or(0)).collect(), !tail)
}
pub fn newer(a: &str, than: &str) -> bool { numbers(a) > numbers(than) }

pub fn open(json: &[u8], sig: &str, key: &str) -> Option<Release> {
    let key = ed25519_compact::PublicKey::from_slice(&unhex(key.trim())).ok()?;
    let sig = ed25519_compact::Signature::from_slice(&unhex(sig.trim())).ok()?;
    key.verify(json, &sig).ok()?;
    let r: Release = serde_json::from_slice(json).ok()?;
    // The version becomes a part of the address and of a file name
    r.app.bytes().all(|c| c.is_ascii_digit() || c == b'.').then_some(r)
}
impl Release {
    pub fn newer_app(&self) -> bool { newer(&self.app, VERSION) && (!cfg!(target_os = "macos") || !self.mac_sha256.is_empty()) }
    fn file(&self, name: &str, sha: &str) -> Result<Vec<u8>, String> {
        let b = get(&format!("{REPO}/releases/download/v{}/{name}", self.app), 64 << 20)?;
        if hex(&Sha256::digest(&b)) != sha.to_lowercase() { return Err(tr("завантажений файл пошкоджено").into()); }
        Ok(b)
    }
    pub fn firmware_file(&self) -> Result<Vec<u8>, String> { self.file("MacropadEmber.uf2", &self.firmware_sha256) }
    /// Saves the new program next to other temporary files
    pub fn app_file(&self) -> Result<PathBuf, String> {
        let mac = cfg!(target_os = "macos");
        let b = if mac { self.file("MacropadEmber-mac.zip", &self.mac_sha256)? } else { self.file("MacropadEmber.exe", &self.app_sha256)? };
        let d = std::env::temp_dir().join(format!("MacropadEmber-{}", std::process::id()));
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let p = d.join(if mac { "MacropadEmber-mac.zip" } else { "MacropadEmber.exe" });
        std::fs::write(&p, b).map_err(|e| e.to_string())?;
        if !mac { return Ok(p); }
        let s = std::process::Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&p).arg(&d).status().map_err(|e| e.to_string())?;
        if s.success() { Ok(d.join("Macropad Ember.app/Contents/MacOS/macropad9")) } else { Err(tr("завантажений файл пошкоджено").into()) }
    }
}
pub fn check() -> Result<Release, String> {
    let get = |n: &str| get(&format!("{REPO}/releases/latest/download/{n}"), 1 << 16);
    let (json, sig) = (get("latest.json")?, get("latest.json.sig")?);
    open(&json, &String::from_utf8_lossy(&sig), KEY).ok_or(tr("підпис оновлення не збігається, його не встановлено").into())
}
#[cfg(windows)]
fn get(url: &str, max: usize) -> Result<Vec<u8>, String> {
    crate::win::http_get(url, max).ok_or(tr("немає зв'язку з GitHub").into())
}
#[cfg(not(windows))]
fn get(url: &str, max: usize) -> Result<Vec<u8>, String> {
    let o = std::process::Command::new("curl").args(["-sfL", "--max-time", "60", url]).output().map_err(|e| e.to_string())?;
    (o.status.success() && o.stdout.len() <= max).then_some(o.stdout).ok_or(tr("немає зв'язку з GitHub").into())
}

/// Whole blocks, all of them for the chip of the pad
pub fn is_firmware(b: &[u8]) -> bool {
    let n = |c: &[u8], at: usize| u32::from_le_bytes([c[at], c[at + 1], c[at + 2], c[at + 3]]);
    !b.is_empty() && b.len() % 512 == 0 && b.chunks(512).all(|c| n(c, 0) == 0x0A32_4655 && n(c, 4) == 0x9E5D_5157 && n(c, 508) == 0x0AB1_6F30 && n(c, 28) == RP2040)
}
/// The computer around the pad. Tests have a pretend one.
pub trait Rig {
    /// Drives of boards that wait for a firmware
    fn drives(&mut self) -> Vec<PathBuf>;
    fn pad(&mut self) -> Option<Box<dyn Pad>>;
    fn wait(&mut self);
}
/// `able`: the pad can go to the bootloader by itself. `want`: number of the firmware being written, if known.
pub fn flash(rig: &mut dyn Rig, file: &[u8], able: bool, want: Option<u8>, saved: &Saved, say: &dyn Fn(&'static str)) -> Result<(), String> {
    if !is_firmware(file) { return Err(tr("це не прошивка для Raspberry Pi Pico").into()); }
    let mut strangers = vec![];
    if able {
        strangers = rig.drives(); // another Pico that is no business of ours
        say(tr("Макропад перезапускається для оновлення…"));
        let mut p = rig.pad().ok_or(tr("макропад не під'єднано"))?;
        p.ask(&proto::bootloader(), 6)?;
    } else {
        say(tr("Від'єднайте USB, затисніть першу клавішу (круг) і під'єднайте знову."));
    }
    let mut left = if able { 100 } else { 720 }; // quarters of a second
    let drive = loop {
        let mut d = rig.drives();
        d.retain(|d| !strangers.contains(d));
        if d.len() > 1 { return Err(tr("під'єднано кілька дисків RPI-RP2, лишіть один").into()); }
        if let Some(d) = d.pop() { break d; }
        if left == 0 { return Err(tr("диск RPI-RP2 не з'явився").into()); }
        left -= 1;
        rig.wait();
    };
    say(tr("Записую прошивку. Не від'єднуйте макропад."));
    // The board restarts on the last block, and Windows may call that an error. Whether the pad comes back tells the truth.
    let written = std::fs::write(drive.join("macropad.uf2"), file);
    say(tr("Чекаю на макропад…"));
    for _ in 0..140 {
        rig.wait();
        let Some(mut p) = rig.pad() else { continue };
        let Ok(h) = p.ask(&proto::hello(), 2).map(|m| proto::parse_hello(&m)) else { continue };
        if want.is_some_and(|w| w != h.firmware) { continue; }
        say(tr("Повертаю ваші клавіші та світло…"));
        return saved.put(p.as_mut(), h.firmware);
    }
    Err(written.err().map_or_else(|| tr("макропад не повернувся після запису, від'єднайте й під'єднайте його").into(), |e| e.to_string()))
}
