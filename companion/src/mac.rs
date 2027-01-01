//! Everything asked of macOS itself. The same functions as in win.rs.
use crate::config::Action;
use crate::i18n::tr;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSEventMask, NSRunningApplication, NSWorkspace};
use objc2_foundation::{ns_string, NSDate, NSDefaultRunLoopMode, NSDictionary, NSDistributedNotificationCenter, NSNotification, NSObject, NSObjectProtocol, NSString, NSUserDefaults};
use std::ffi::c_void;
use std::io;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;

const ID: &str = "com.vitaliifl.macropad-ember";
const APP: &str = "Macropad Ember.app";

fn user_dir() -> Option<PathBuf> { std::env::var_os("HOME").map(PathBuf::from) }
fn state(name: &str) -> PathBuf {
    let d = crate::config::path().parent().map(Path::to_path_buf).unwrap_or_else(std::env::temp_dir);
    let _ = std::fs::create_dir_all(&d);
    d.join(name)
}

// ---- One tray part at a time

fn lock() -> Option<std::fs::File> {
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(state("tray.lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}
/// True for the first tray part. The lock lives as long as the process.
pub fn only_instance() -> bool { lock().map(std::mem::forget).is_some() }
/// A file that `install` leaves to make the running tray part go
pub struct QuitRequest;
impl QuitRequest {
    pub fn new() -> Self {
        let _ = std::fs::remove_file(state("quit"));
        Self
    }
    pub fn asked(&self) -> bool { std::fs::remove_file(state("quit")).is_ok() }
}

// ---- Installing

/// The .app folder that this program sits in
fn bundle() -> Option<PathBuf> {
    std::env::current_exe().ok()?.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).map(Path::to_path_buf)
}
pub fn installed() -> bool {
    bundle().is_some_and(|b| b.parent().is_some_and(|d| d == Path::new("/Applications") || user_dir().is_some_and(|h| d == h.join("Applications"))))
}
fn sh(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let o = Command::new(program).args(args).output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
}
/// Copies the program to Applications, for a first install and for updates alike, and starts it from there
pub fn install() -> Result<(), String> {
    let from = bundle().ok_or(tr("немає теки"))?;
    if lock().is_none() {
        std::fs::write(state("quit"), "").map_err(|e| e.to_string())?;
        let gone = (0..60).any(|_| { std::thread::sleep(std::time::Duration::from_millis(100)); lock().is_some() });
        if !gone {
            let _ = std::fs::remove_file(state("quit"));
            return Err(tr("закрийте стару програму: значок біля годинника, «Вийти»").into());
        }
    }
    let own = user_dir().ok_or(tr("немає теки користувача"))?.join("Applications");
    // An update stays where the program is now
    let common = PathBuf::from("/Applications");
    let first = if own.join(APP).exists() { [own.clone(), common] } else { [common, own.clone()] };
    let mut last = String::new();
    for d in first {
        if d == own { let _ = std::fs::create_dir_all(&d); }
        match put(&from, &d.join(APP)) {
            Ok(moved) => {
                let to = d.join(APP);
                // An update leaves the choice alone, also the choice not to start
                if !moved || autostart() { set_autostart_to(&program_in(&to)).map_err(|e| e.to_string())?; }
                return sh("/usr/bin/open", &["-n".as_ref(), to.as_os_str()]);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}
fn program_in(app: &Path) -> PathBuf { app.join("Contents/MacOS/macropad9") }
/// True if there was an older one
fn put(from: &Path, to: &Path) -> Result<bool, String> {
    if from == to { return Ok(true); }
    let (new, old) = (to.with_extension("new"), to.with_extension("old"));
    let _ = std::fs::remove_dir_all(&new);
    let _ = std::fs::remove_dir_all(&old);
    // The user has already allowed the program to run, so the copy needs no second question
    if let Err(e) = sh("/usr/bin/ditto", &["--noqtn".as_ref(), from.as_os_str(), new.as_os_str()]) {
        let _ = std::fs::remove_dir_all(&new);
        return Err(e);
    }
    let moved = std::fs::rename(to, &old).is_ok();
    if let Err(e) = std::fs::rename(&new, to) {
        if moved { let _ = std::fs::rename(&old, to); }
        let _ = std::fs::remove_dir_all(&new);
        return Err(e.to_string());
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(moved)
}
fn agent() -> Option<PathBuf> { user_dir().map(|h| h.join("Library/LaunchAgents").join(format!("{ID}.plist"))) }
pub fn autostart() -> bool { agent().is_some_and(|p| p.exists()) }
pub fn agent_text(exe: &Path) -> String {
    let e = exe.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>{ID}</string>
<key>ProgramArguments</key><array><string>{e}</string><string>--tray</string></array>
<key>RunAtLoad</key><true/>
<key>LimitLoadToSessionType</key><string>Aqua</string>
<key>ProcessType</key><string>Interactive</string>
</dict></plist>
"#)
}
fn set_autostart_to(exe: &Path) -> io::Result<()> {
    let p = agent().ok_or(io::ErrorKind::NotFound)?;
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(p, agent_text(exe))
}
pub fn set_autostart(on: bool) -> io::Result<()> {
    if on { set_autostart_to(&std::env::current_exe()?) } else { agent().map_or(Ok(()), std::fs::remove_file) }
}

// ---- Messages of the main thread

static TOLD: AtomicU8 = AtomicU8::new(0); // bit per message
pub use crate::tray::Tell;
pub fn tell_main(what: Tell) { TOLD.fetch_or(1 << what as u8, Relaxed); }

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MacropadEmberDelegate"]
    struct Delegate;
    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl NSApplicationDelegate for Delegate {
        // The user started the program once more: the same process gets this instead
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _app: &NSApplication, _visible: bool) -> bool {
            crate::tray::open_settings();
            false
        }
    }
);
pub struct Messages {
    app: Retained<NSApplication>,
    _delegate: Retained<Delegate>,
}
impl Messages {
    pub fn new() -> Self {
        let mtm = MainThreadMarker::new().expect("main thread");
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
        app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        app.finishLaunching();
        listen_to_players();
        Self { app, _delegate: delegate }
    }
    /// Lets the system work for a moment. Some(None) means nothing for us, None is the end.
    pub fn next(&mut self) -> Option<Option<Tell>> {
        objc2::rc::autoreleasepool(|_| {
            let until = NSDate::dateWithTimeIntervalSinceNow(0.2);
            while let Some(e) = self.app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, true) {
                self.app.sendEvent(&e);
                if until.timeIntervalSinceNow() <= 0.0 { break; }
            }
            let f = NSWorkspace::sharedWorkspace().frontmostApplication().and_then(|a| name_of(&a));
            if let Ok(mut g) = FRONT.lock() { *g = f; }
        });
        for t in [Tell::Quit, Tell::NewVersion, Tell::Rename] {
            let bit = 1 << t as u8;
            if TOLD.fetch_and(!bit, Relaxed) & bit != 0 {
                return if t == Tell::Quit { None } else { Some(Some(t)) };
            }
        }
        Some(None)
    }
}

/// The bundle hides in the menu bar, but its window should behave like any other
pub fn show_in_dock() {
    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        #[allow(deprecated)] // the new one needs macOS 14
        app.activateIgnoringOtherApps(true);
    }
}

// ---- Programs

static FRONT: Mutex<Option<String>> = Mutex::new(None);
/// "Google Chrome" for /Applications/Google Chrome.app: the same in every language
fn name_of(a: &NSRunningApplication) -> Option<String> {
    let file = a.bundleURL().and_then(|u| u.lastPathComponent()).map(|n| n.to_string());
    file.map(|f| f.strip_suffix(".app").map(str::to_string).unwrap_or(f)).or_else(|| a.localizedName().map(|n| n.to_string()))
}
#[derive(Default)]
pub struct Front { name: Option<String> }
impl Front {
    pub fn exe(&mut self) -> Option<&str> {
        // The main thread keeps it up to date
        if let Ok(g) = FRONT.lock() { if *g != self.name { self.name = g.clone(); } }
        self.name.as_deref()
    }
}
pub fn own_name() -> String {
    bundle().or_else(|| std::env::current_exe().ok()).and_then(|p| p.file_stem().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default()
}
/// Programs with a place in the Dock, for the picker
pub fn open_programs() -> Vec<String> {
    let own = own_name();
    let mut v: Vec<String> = NSWorkspace::sharedWorkspace().runningApplications().iter().filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular).filter_map(|a| name_of(&a)).collect();
    v.retain(|n| n.to_lowercase() != own && n != "Finder");
    v.sort_by_key(|e| e.to_lowercase());
    v.dedup();
    v
}
pub fn pico_drives() -> Vec<PathBuf> {
    let Ok(d) = std::fs::read_dir("/Volumes") else { return vec![] };
    // Only by name first: looking into other disks would make macOS ask the user
    d.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("RPI-RP2")).map(|e| e.path())
        .filter(|p| std::fs::read_to_string(p.join("INFO_UF2.TXT")).is_ok_and(|t| t.contains("RPI-RP2"))).collect()
}
pub fn ukrainian() -> bool {
    objc2_foundation::NSLocale::preferredLanguages().firstObject().is_some_and(|l| l.to_string().starts_with("uk"))
}
/// The wheel moves the page instead of the view, as macOS has it at first
pub fn natural_scroll() -> bool {
    let (d, k) = (NSUserDefaults::standardUserDefaults(), ns_string!("com.apple.swipescrolldirection"));
    d.objectForKey(k).is_none() || d.boolForKey(k)
}

// ---- Volume

#[repr(C)]
struct Address { selector: u32, scope: u32, element: u32 }
#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyData(id: u32, a: *const Address, qn: u32, q: *const c_void, size: *mut u32, data: *mut c_void) -> i32;
    fn AudioObjectHasProperty(id: u32, a: *const Address) -> u8;
}
#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {}
const fn four(s: &[u8; 4]) -> u32 { u32::from_be_bytes(*s) }
fn audio<T: Default>(id: u32, selector: &[u8; 4], scope: &[u8; 4], element: u32) -> Option<T> {
    let a = Address { selector: four(selector), scope: four(scope), element };
    let (mut v, mut n) = (T::default(), std::mem::size_of::<T>() as u32);
    unsafe { AudioObjectHasProperty(id, &a) != 0 && AudioObjectGetPropertyData(id, &a, 0, null(), &mut n, &mut v as *mut T as *mut c_void) == 0 }.then_some(v)
}
#[derive(Default)]
pub struct Volume;
impl Volume {
    /// None for outputs without a volume of their own, such as many HDMI screens
    pub fn get(&mut self) -> Option<(u8, bool)> {
        let dev: u32 = audio(1, b"dOut", b"glob", 0).filter(|d| *d != 0)?;
        let v: f32 = audio(dev, b"vmvc", b"outp", 0).or_else(|| audio(dev, b"volm", b"outp", 0)).or_else(|| audio(dev, b"volm", b"outp", 1))?;
        let m: u32 = audio(dev, b"mute", b"outp", 0).unwrap_or(0);
        Some(((v * 100.0).round().clamp(0.0, 100.0) as u8, m != 0))
    }
}

// ---- The playing track

/// From the notices that Spotify and Music send to everyone. They need no permission.
static TOLD_TRACK: Mutex<Option<String>> = Mutex::new(None);
/// From the system's own player. Since macOS 15.4 it answers Apple's programs only.
static SYSTEM_TRACK: Mutex<Option<String>> = Mutex::new(None);
fn artist_title(artist: &str, title: &str) -> Option<String> {
    match (artist.trim(), title.trim()) {
        ("", "") => None,
        ("", t) => Some(t.into()),
        (a, t) => Some(format!("{a} - {t}")),
    }
}
fn text_at(d: &NSDictionary, k: &NSString) -> String {
    let v: Option<Retained<AnyObject>> = unsafe { msg_send![d, objectForKey: k] };
    v.and_then(|v| v.downcast::<NSString>().ok()).map(|s| s.to_string()).unwrap_or_default()
}
fn listen_to_players() {
    let c = NSDistributedNotificationCenter::defaultCenter();
    for name in [ns_string!("com.spotify.client.PlaybackStateChanged"), ns_string!("com.apple.Music.playerInfo"), ns_string!("com.apple.iTunes.playerInfo")] {
        let b = RcBlock::new(|n: std::ptr::NonNull<NSNotification>| {
            let t = unsafe { n.as_ref() }.userInfo().and_then(|i| {
                (text_at(&i, ns_string!("Player State")) == "Playing").then(|| artist_title(&text_at(&i, ns_string!("Artist")), &text_at(&i, ns_string!("Name"))))?
            });
            if let Ok(mut g) = TOLD_TRACK.lock() { *g = t; }
        });
        std::mem::forget(unsafe { c.addObserverForName_object_queue_usingBlock(Some(name), None, None, &b) });
    }
}
type AskPlayer = unsafe extern "C" fn(*const c_void, &block2::Block<dyn Fn(*const NSDictionary)>);
extern "C" {
    fn dispatch_get_global_queue(kind: isize, flags: usize) -> *const c_void;
}
#[derive(Default)]
pub struct Player { ask: Option<Option<AskPlayer>> }
impl Player {
    /// "Artist - Title" while something plays
    pub fn track(&mut self) -> Option<String> {
        let ask = *self.ask.get_or_insert_with(|| unsafe {
            let h = libc::dlopen(c"/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote".as_ptr(), libc::RTLD_LAZY);
            if h.is_null() { return None; }
            let f = libc::dlsym(h, c"MRMediaRemoteGetNowPlayingInfo".as_ptr());
            (!f.is_null()).then(|| std::mem::transmute::<*mut c_void, AskPlayer>(f))
        });
        if let Some(f) = ask {
            // The answer comes a little later, so it is for the next time
            let b = RcBlock::new(|d: *const NSDictionary| {
                let t = unsafe { d.as_ref() }.and_then(|d| {
                    let rate: Option<Retained<AnyObject>> = unsafe { msg_send![d, objectForKey: ns_string!("kMRMediaRemoteNowPlayingInfoPlaybackRate")] };
                    let rate: f64 = rate.and_then(|r| r.downcast::<objc2_foundation::NSNumber>().ok()).map_or(0.0, |r| r.doubleValue());
                    (rate > 0.0).then(|| artist_title(&text_at(d, ns_string!("kMRMediaRemoteNowPlayingInfoArtist")), &text_at(d, ns_string!("kMRMediaRemoteNowPlayingInfoTitle"))))?
                });
                if let Ok(mut g) = SYSTEM_TRACK.lock() { *g = t; }
            });
            unsafe { f(dispatch_get_global_queue(0, 0), &b) };
        }
        SYSTEM_TRACK.lock().ok().and_then(|g| g.clone()).or_else(|| TOLD_TRACK.lock().ok().and_then(|g| g.clone()))
    }
}

// ---- Actions

pub fn run(a: &Action) {
    match a {
        Action::None => {}
        Action::Run { path, args } => start(path.trim(), args),
        Action::Open { target } => open(target.trim()),
        Action::Text { text } => type_text(text),
    }
}
/// Keys of a keyboard that macOS doesn't know
pub fn open_known(n: u8) {
    match n {
        0 => { let _ = Command::new("/usr/bin/open").args(["-a", "Calculator"]).status(); }
        1 => if let Some(h) = user_dir() { let _ = Command::new("/usr/bin/open").arg(h).status(); },
        2 => open("mailto:"),
        3 => open("https://www.google.com"),
        _ => {}
    }
}
fn open(what: &str) {
    if what.is_empty() { return; }
    let what = match what.strip_prefix("~/") { Some(r) => user_dir().map(|h| h.join(r).display().to_string()).unwrap_or(what.into()), None => what.into() };
    let _ = Command::new("/usr/bin/open").arg("--").arg(what).status();
}
fn start(path: &str, args: &str) {
    if path.is_empty() { return; }
    let words = split(args);
    // A program, by its folder or just by its name. Anything else runs directly.
    if path.ends_with(".app") || !path.contains('/') {
        let mut c = Command::new("/usr/bin/open");
        c.args(["-a", path]);
        if !words.is_empty() { c.arg("--args").args(words); }
        let _ = c.status();
    } else if let Ok(mut c) = Command::new(path).args(words).spawn() {
        let _ = c.wait();
    }
}
/// Words, with "quotes" round those that have spaces
pub fn split(s: &str) -> Vec<String> {
    let (mut v, mut w, mut quoted, mut any) = (vec![], String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => { quoted = !quoted; any = true; }
            c if c.is_whitespace() && !quoted => {
                if any || !w.is_empty() { v.push(std::mem::take(&mut w)); }
                any = false;
            }
            c => w.push(c),
        }
    }
    if any || !w.is_empty() { v.push(w); }
    v
}
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventKeyboardSetUnicodeString(e: *mut c_void, n: usize, s: *const u16);
    fn CGEventSetFlags(e: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, e: *mut c_void);
    fn AXIsProcessTrustedWithOptions(o: *const c_void) -> u8;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(p: *const c_void);
}
fn type_text(t: &str) {
    // macOS lets a program type only after the user has said so. The first time this shows the question.
    let ask = NSDictionary::from_slices(&[ns_string!("AXTrustedCheckOptionPrompt")], &[&*objc2_foundation::NSNumber::new_bool(true)]);
    if unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&ask) as *const c_void) } == 0 { return; }
    let key = |code: u16, s: &[u16]| for down in [true, false] {
        unsafe {
            let e = CGEventCreateKeyboardEvent(null_mut(), code, down);
            if e.is_null() { return; }
            CGEventSetFlags(e, 0);
            if !s.is_empty() { CGEventKeyboardSetUnicodeString(e, s.len(), s.as_ptr()); }
            CGEventPost(0, e);
            CFRelease(e);
        }
        std::thread::sleep(std::time::Duration::from_millis(4));
    };
    for (i, line) in t.replace("\r\n", "\n").split('\n').enumerate() {
        if i > 0 { key(36, &[]); }
        // An event holds up to 20 units, and a letter must not be cut in two
        let mut part: Vec<u16> = vec![];
        for c in line.chars() {
            if part.len() + c.len_utf16() > 18 { key(0, &part); part.clear(); }
            part.extend_from_slice(c.encode_utf16(&mut [0; 2]));
        }
        if !part.is_empty() { key(0, &part); }
    }
}
pub fn com() {}
pub const HOST: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words() {
        assert_eq!(split(r#" a "b c"  d"e f" "" "#), ["a", "b c", "de f", ""]);
        assert!(split("  ").is_empty());
    }
    #[test]
    fn agent_is_a_valid_plist() {
        let p = std::env::temp_dir().join("m9-agent.plist");
        std::fs::write(&p, agent_text(Path::new("/Applications/A & B <x>.app/Contents/MacOS/macropad9"))).unwrap();
        let o = Command::new("/usr/bin/plutil").args(["-extract", "ProgramArguments.0", "raw", "-o", "-"]).arg(&p).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "/Applications/A & B <x>.app/Contents/MacOS/macropad9");
    }
    /// Nothing here may crash, whatever this Mac has
    #[test]
    fn asks_the_system() {
        let mut p = Player::default();
        for _ in 0..5 {
            println!("track {:?}", p.track());
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        println!("volume {:?}, natural {}, ukrainian {}, drives {:?}, programs {:?}, own {}", Volume.get(), natural_scroll(), ukrainian(), pico_drives(), open_programs(), own_name());
    }
}
