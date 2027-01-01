//! Messages of the pad: 32 bytes each way. See link.h and via.h in the firmware.
use crate::config::{Light, LAYERS};
use serde::{Deserialize, Serialize};

pub type Msg = [u8; 32];
pub const LINK: u8 = 0xD9;
pub const PROTOCOL: u8 = 2;
const KEYS: usize = 12; // 4 rows of 3 in the pad's matrix, the last row holds the knob's button

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Keymap {
    /// [layer][0..9 keys, 9 knob press]
    pub keys: Vec<[u16; 10]>,
    /// [layer][left, right]
    pub knob: Vec<[u16; 2]>,
    /// [layer][key, 9 = knob press][two presses, three presses]
    #[serde(default)]
    pub taps: Vec<[[u16; 2]; 10]>,
}
impl Keymap {
    pub fn valid(&self) -> bool {
        self.keys.len() == LAYERS && self.knob.len() == LAYERS && self.taps.len() == LAYERS
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hello {
    /// 0 for v5 and older
    pub firmware: u8,
    pub protocol: u8,
    pub layers: u8,
    pub light: Light,
    /// The pad sends keys as a Mac has them
    pub mac: bool,
    /// 0 finds the system out by itself, 1 Windows, 2 macOS
    pub system: u8,
}

/// What the pad does while nobody touches it. Seconds, 0 = never.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Idle {
    pub face: u16,
    pub sleep: u16,
    pub dark: u16,
    pub dim_after: u16,
    pub light_off: u16,
    /// Percent of the usual light
    pub dim: u8,
}
impl Default for Idle {
    fn default() -> Self { Self { face: 25, sleep: 120, dark: 300, dim_after: 0, light_off: 0, dim: 25 } }
}
/// Everything of the user's in the pad, to put back after a firmware update
#[derive(Clone)]
pub struct Saved {
    pub map: Option<Keymap>,
    pub light: Option<Light>,
    pub idle: Option<Idle>,
    pub ukrainian: bool,
}
impl Saved {
    pub fn put(&self, p: &mut dyn Pad, firmware: u8) -> Result<(), String> {
        if firmware >= 6 {
            p.ask(&language(self.ukrainian), 3)?;
            if let Some(i) = &self.idle { p.ask(&set_idle(i), 13)?; }
        }
        if let Some(l) = &self.light { p.ask(&light(l, true), 7)?; }
        self.map.as_ref().map_or(Ok(()), |m| write_keymap(p, m))
    }
}

fn msg(b: &[u8]) -> Msg {
    let mut m = [0; 32];
    m[..b.len()].copy_from_slice(b);
    m
}
/// Cut to `max` bytes without splitting a letter
pub fn fit(s: &str, max: usize) -> &str {
    let mut n = s.len().min(max);
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    &s[..n]
}
/// The pad's font has ASCII and Cyrillic only
pub fn screen_text(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            'ґ' => o.push('г'),
            'Ґ' => o.push('Г'),
            '’' | '‘' | 'ʼ' | '`' => o.push('\''),
            '“' | '”' | '«' | '»' | '„' => o.push('"'),
            '–' | '—' | '−' => o.push('-'),
            '…' => o.push_str("..."),
            '\u{a0}' | '\t' | '\n' | '\r' => o.push(' '),
            ' '..='~' | '\u{400}'..='\u{45f}' => o.push(c),
            c if c.is_alphanumeric() => o.push(latin(c)),
            _ => {}
        }
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn latin(c: char) -> char {
    const T: &[(&str, char)] = &[
        ("àáâãäåāăą", 'a'), ("çćč", 'c'), ("ďđ", 'd'), ("èéêëēęě", 'e'), ("ìíîïī", 'i'), ("łľ", 'l'), ("ñńň", 'n'), ("òóôõöøőō", 'o'),
        ("řŕ", 'r'), ("śšş", 's'), ("ťţ", 't'), ("ùúûüůűū", 'u'), ("ýÿ", 'y'), ("źżž", 'z'),
    ];
    let low = c.to_lowercase().next().unwrap_or(c);
    match T.iter().find(|(s, _)| s.contains(low)) {
        Some((_, a)) if c.is_uppercase() => a.to_ascii_uppercase(),
        Some((_, a)) => *a,
        None => '?',
    }
}

pub fn hello() -> Msg { msg(&[LINK, 0x01]) }
pub fn layer(n: usize) -> Msg { msg(&[LINK, 0x02, n as u8]) }
pub fn volume(p: u8, muted: bool) -> Msg { msg(&[LINK, 0x03, p, muted as u8]) }
pub fn track(s: &str) -> Vec<Msg> {
    let s = screen_text(s);
    let b = fit(&s, 120).as_bytes();
    if b.is_empty() {
        return vec![msg(&[LINK, 0x04, 0, 0, 0])];
    }
    b.chunks(27)
        .enumerate()
        .map(|(i, c)| {
            let mut m = msg(&[LINK, 0x04, (i * 27) as u8, c.len() as u8, b.len() as u8]);
            m[5..5 + c.len()].copy_from_slice(c);
            m
        })
        .collect()
}
pub fn label(layer: usize, key: usize, s: &str) -> Msg {
    let s = screen_text(s);
    let b = fit(&s, 19).as_bytes();
    let mut m = msg(&[LINK, 0x05, layer as u8, key as u8]);
    m[4..4 + b.len()].copy_from_slice(b);
    m
}
pub fn title(layer: usize, s: &str) -> Msg {
    let s = screen_text(s);
    let b = fit(&s, 27).as_bytes();
    let mut m = msg(&[LINK, 0x06, layer as u8]);
    m[3..3 + b.len()].copy_from_slice(b);
    m
}
pub fn light(l: &Light, store: bool) -> Msg {
    msg(&[LINK, if store { 0x09 } else { 0x07 }, l.mode, l.hue, l.sat, l.val, l.speed])
}
pub fn light_saved() -> Msg { msg(&[LINK, 0x08]) }
pub fn language(ukrainian: bool) -> Msg { msg(&[LINK, 0x0F, ukrainian as u8]) }
pub fn bootloader() -> Msg { msg(b"\xD9\x10BOOT") }
pub fn get_idle() -> Msg { msg(&[LINK, 0x11]) }
pub fn set_idle(i: &Idle) -> Msg {
    let mut m = msg(&[LINK, 0x12]);
    for (n, t) in [i.face, i.sleep, i.dark, i.dim_after, i.light_off].iter().enumerate() {
        m[2 + n * 2..][..2].copy_from_slice(&t.to_be_bytes());
    }
    m[12] = i.dim;
    m
}
pub fn parse_idle(m: &Msg) -> Idle {
    let t = |n: usize| u16::from_be_bytes([m[2 + n * 2], m[3 + n * 2]]);
    Idle { face: t(0), sleep: t(1), dark: t(2), dim_after: t(3), light_off: t(4), dim: m[12] }
}
pub fn bye() -> Msg { msg(&[LINK, 0x0A]) }
pub fn parse_hello(m: &Msg) -> Hello {
    Hello { firmware: m[12], protocol: m[2], layers: m[3], light: Light { mode: m[6], hue: m[7], sat: m[8], val: m[9], speed: m[10] }, mac: m[14] == 1 && m[12] >= 7, system: if m[12] >= 7 { m[15] } else { 0 } }
}
/// Which system the companion runs on: 1 Windows, 2 macOS
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
pub fn host(system: u8, natural_scroll: bool) -> Msg { msg(&[LINK, 0x13, system, natural_scroll as u8]) }
pub fn system(n: u8) -> Msg { msg(&[LINK, 0x14, n]) }
/// A key that only the computer can turn into something
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn open_event(m: &[u8]) -> Option<u8> { (m.len() >= 3 && m[0] == LINK && m[1] == 0x82).then_some(m[2]) }
/// Number of the action whose key was pressed
pub fn action_event(m: &[u8]) -> Option<usize> {
    (m.len() >= 3 && m[0] == LINK && m[1] == 0x81).then_some(m[2] as usize)
}
pub fn set_key(layer: usize, key: usize, kc: u16) -> Msg {
    msg(&[0x05, layer as u8, (key / 3) as u8, (key % 3) as u8, (kc >> 8) as u8, kc as u8])
}
pub fn set_knob(layer: usize, right: bool, kc: u16) -> Msg {
    msg(&[LINK, 0x0C, layer as u8, right as u8, (kc >> 8) as u8, kc as u8])
}
pub fn set_tap(layer: usize, key: usize, three: bool, kc: u16) -> Msg {
    msg(&[LINK, 0x0E, layer as u8, key as u8, three as u8, (kc >> 8) as u8, kc as u8])
}
/// One request to the pad. `echo` = how many first bytes of the answer repeat the question.
pub trait Pad {
    fn ask(&mut self, m: &Msg, echo: usize) -> Result<Msg, String>;
}
pub fn read_keymap(p: &mut dyn Pad) -> Result<Keymap, String> {
    let size = LAYERS * KEYS * 2;
    let mut raw = vec![];
    while raw.len() < size {
        let n = (size - raw.len()).min(28);
        let r = p.ask(&msg(&[0x12, (raw.len() >> 8) as u8, raw.len() as u8, n as u8]), 4)?;
        raw.extend_from_slice(&r[4..4 + n]);
    }
    let at = |l: usize, k: usize| u16::from_be_bytes([raw[(l * KEYS + k) * 2], raw[(l * KEYS + k) * 2 + 1]]);
    let mut map = Keymap { keys: vec![], knob: vec![], taps: vec![] };
    for l in 0..LAYERS {
        map.keys.push(std::array::from_fn(|k| at(l, k)));
        let r = p.ask(&msg(&[LINK, 0x0B, l as u8]), 3)?;
        map.knob.push([u16::from_be_bytes([r[4], r[5]]), u16::from_be_bytes([r[6], r[7]])]);
        let mut t = [[0; 2]; 10];
        for first in [0, 6] {
            let r = p.ask(&msg(&[LINK, 0x0D, l as u8, first as u8]), 4)?;
            for (i, t) in t.iter_mut().skip(first).take(6).enumerate() {
                *t = std::array::from_fn(|n| u16::from_be_bytes([r[4 + i * 4 + n * 2], r[5 + i * 4 + n * 2]]));
            }
        }
        map.taps.push(t);
    }
    Ok(map)
}
pub fn write_keymap(p: &mut dyn Pad, m: &Keymap) -> Result<(), String> {
    for l in 0..LAYERS {
        for k in 0..10 {
            p.ask(&set_key(l, k, m.keys[l][k]), 4)?;
            for t in 0..2 {
                p.ask(&set_tap(l, k, t == 1, m.taps[l][k][t]), 5)?;
            }
        }
        for r in 0..2 {
            p.ask(&set_knob(l, r == 1, m.knob[l][r]), 4)?;
        }
    }
    Ok(())
}
