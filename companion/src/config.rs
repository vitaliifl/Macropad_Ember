//! Settings file, shared by the tray part and the settings window.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const LAYERS: usize = 8;
pub const SETUP_LAYER: usize = 3;
pub const ACTIONS: usize = 24;

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Layer {
    pub title: String,
    pub labels: [String; 9],
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Light {
    pub mode: u8,
    pub hue: u8,
    pub sat: u8,
    pub val: u8,
    pub speed: u8,
}
impl Default for Light {
    fn default() -> Self {
        Self { mode: 4, hue: 20, sat: 255, val: 255, speed: 60 }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Rule {
    pub exe: String,
    pub layer: usize,
    pub light: Option<Light>,
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub enum Action {
    #[default]
    None,
    Run { path: String, args: String },
    Open { target: String },
    Text { text: String },
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    pub layers: Vec<Layer>,
    pub rules: Vec<Rule>,
    pub default_layer: usize,
    pub auto_layer: bool,
    pub show_volume: bool,
    pub show_track: bool,
    pub actions: Vec<Action>,
    /// "uk", "en" or "" for the language of the system
    pub lang: String,
    pub check_updates: bool,
    /// What the pad had last time, for the same purpose as `backup`
    pub pad_light: Option<Light>,
    pub pad_idle: Option<crate::proto::Idle>,
    /// Copy of the pad's keys, to put back after a firmware update
    pub backup: Option<crate::proto::Keymap>,
}
impl Default for Config {
    fn default() -> Self {
        let rule = |exe: &str, layer| Rule { exe: exe.into(), layer, light: None };
        Self {
            layers: vec![Layer::default(); LAYERS],
            #[cfg(target_os = "macos")]
            rules: [("Autodesk Fusion", 1), ("Autodesk Fusion 360", 1), ("PrusaSlicer", 4), ("ElegooSlicer", 4), ("OrcaSlicer", 4), ("Safari", 5), ("Google Chrome", 5), ("Firefox", 5), ("Microsoft Edge", 5)].map(|(n, l)| rule(n, l)).into(),
            #[cfg(not(target_os = "macos"))]
            rules: vec![
                rule("Fusion360.exe", 1),
                rule("prusa-slicer.exe", 4),
                rule("elegoo-slicer.exe", 4),
                rule("orca-slicer.exe", 4),
                rule("chrome.exe", 5),
                rule("msedge.exe", 5),
                rule("firefox.exe", 5),
            ],
            default_layer: 0,
            auto_layer: true,
            show_volume: true,
            show_track: true,
            actions: vec![Action::None; ACTIONS],
            lang: String::new(),
            check_updates: true,
            pad_light: None,
            pad_idle: None,
            backup: None,
        }
    }
}
impl Config {
    /// Whatever was edited by hand, every index used later stays in range
    fn tidy(mut self) -> Self {
        self.layers.resize(LAYERS, Layer::default());
        self.actions.resize(ACTIONS, Action::None);
        self.default_layer = self.default_layer.min(LAYERS - 1);
        for r in &mut self.rules {
            r.layer = r.layer.min(LAYERS - 1);
        }
        self.backup = self.backup.map(crate::ui::from_v4);
        if self.backup.as_ref().is_some_and(|b| !b.valid()) {
            self.backup = None;
        }
        self
    }
    pub fn parse(s: &str) -> Option<Self> {
        serde_json::from_str::<Self>(s).ok().map(Self::tidy)
    }
    pub fn load() -> Self {
        let p = path();
        match std::fs::read_to_string(&p) {
            Ok(s) => Self::parse(&s).unwrap_or_else(|| {
                // Keep a broken file for the user, and don't overwrite it silently
                let _ = std::fs::copy(&p, p.with_extension("broken.json"));
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        let p = path();
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default())?;
        std::fs::rename(tmp, p)
    }
    pub fn rule_for(&self, exe: &str) -> Option<&Rule> {
        self.rules.iter().find(|r| !r.exe.is_empty() && r.exe.to_lowercase() == exe.to_lowercase())
    }
}
pub fn path() -> PathBuf {
    #[cfg(target_os = "macos")]
    if let Some(h) = std::env::var_os("HOME") { return PathBuf::from(h).join("Library/Application Support/Macropad Ember/config.json"); }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("Macropad9").join("config.json")
}
