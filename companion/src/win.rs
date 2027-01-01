//! Everything asked of Windows itself.
use crate::config::Action;
use crate::i18n::tr;
use std::os::windows::ffi::OsStrExt;
use windows::core::{Interface, BOOL, PCWSTR, PWSTR};
use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Sessions, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Win32::Foundation::{WPARAM, CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{eConsole, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{GetCurrentThreadId, CreateEventW, CreateMutexW, OpenMutexW, OpenProcess, QueryFullProcessImageNameW, ResetEvent, SetEvent, WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, SYNCHRONIZATION_SYNCHRONIZE};
use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, VIRTUAL_KEY, VK_RETURN};
use windows::Win32::UI::Shell::{IShellLinkW, ShellExecuteW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, EnumWindows, GetMessageW, PostThreadMessageW, TranslateMessage, MSG, WM_APP, GetForegroundWindow, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, SW_SHOWNORMAL};

fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain([0]).collect()
}
fn quit_event() -> Option<HANDLE> {
    unsafe { CreateEventW(None, false, false, windows::core::w!("Local\\Macropad9Quit")) }.ok()
}
/// Set by `install` in another process to make the tray part leave
pub struct QuitRequest(Option<HANDLE>);
impl QuitRequest {
    pub fn new() -> Self { Self(quit_event()) }
    pub fn asked(&self) -> bool { self.0.is_some_and(|h| unsafe { WaitForSingleObject(h, 0) } == WAIT_OBJECT_0) }
}
fn tray_runs() -> bool {
    match unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, windows::core::w!("Local\\Macropad9Tray")) } {
        Ok(h) => { unsafe { let _ = CloseHandle(h); } true }
        Err(_) => false,
    }
}
fn home() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("Programs").join("Macropad9").join("macropad9.exe"))
}
pub fn installed() -> bool {
    match (home().and_then(|h| h.canonicalize().ok()), std::env::current_exe().and_then(|e| e.canonicalize())) {
        (Some(a), Ok(b)) => a == b,
        _ => false,
    }
}
/// Copies the program to the user's own folder, for a first install and for updates alike, and starts it from there
pub fn install() -> Result<(), String> {
    let to = home().ok_or(tr("немає теки користувача"))?;
    let from = std::env::current_exe().map_err(|e| e.to_string())?;
    let quit = quit_event();
    if tray_runs() {
        if let Some(h) = quit { unsafe { let _ = SetEvent(h); } }
        for _ in 0..50 {
            if !tray_runs() { break; }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if tray_runs() {
            if let Some(h) = quit { unsafe { let _ = ResetEvent(h); } }
            return Err(tr("закрийте стару програму: значок біля годинника, «Вийти»").into());
        }
    }
    std::fs::create_dir_all(to.parent().ok_or(tr("немає теки"))?).map_err(|e| e.to_string())?;
    // A running program can't be overwritten, but Windows lets it be renamed
    let old = to.with_extension("old");
    let _ = std::fs::remove_file(&old);
    let moved = std::fs::rename(&to, &old).is_ok();
    if let Err(e) = std::fs::copy(&from, &to) {
        if moved {
            let _ = std::fs::rename(&old, &to);
        }
        return Err(e.to_string());
    }
    // An update leaves the choice alone, also the choice not to start
    if !moved || autostart() { set_autostart_to(&to).map_err(|e| e.to_string())?; }
    let _ = start_menu(&to); // handy, but not worth failing for
    std::process::Command::new(&to).spawn().map_err(|e| e.to_string())?;
    Ok(())
}
fn start_menu(exe: &std::path::Path) -> windows::core::Result<()> {
    let Some(d) = std::env::var_os("APPDATA") else { return Ok(()) };
    let menu = std::path::PathBuf::from(d).join(r"Microsoft\Windows\Start Menu\Programs");
    let _ = std::fs::remove_file(menu.join("Macropad 9.lnk")); // its name up to 1.1
    let lnk = menu.join("Macropad Ember.lnk");
    let (e, l) = (wide(&exe.to_string_lossy()), wide(&lnk.to_string_lossy()));
    unsafe {
        let s: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        s.SetPath(PCWSTR(e.as_ptr()))?;
        s.cast::<IPersistFile>()?.Save(PCWSTR(l.as_ptr()), true)
    }
}
/// True for the first tray part. The mutex lives as long as the process.
pub fn only_instance() -> bool {
    let n = wide("Local\\Macropad9Tray");
    unsafe {
        match CreateMutexW(None, true, PCWSTR(n.as_ptr())) {
            Ok(h) => {
                let first = GetLastError() != ERROR_ALREADY_EXISTS;
                if !first {
                    let _ = CloseHandle(h);
                }
                first
            }
            Err(_) => true,
        }
    }
}
// ---- Messages of the main thread
use crate::tray::Tell;
static MAIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub fn tell_main(what: Tell) {
    unsafe { let _ = PostThreadMessageW(MAIN.load(std::sync::atomic::Ordering::Relaxed), WM_APP + 1 + what as u32, WPARAM(0), LPARAM(0)); }
}
pub struct Messages;
impl Messages {
    pub fn new() -> Self {
        MAIN.store(unsafe { GetCurrentThreadId() }, std::sync::atomic::Ordering::Relaxed);
        Self
    }
    /// Waits for one. Some(None) means nothing for us, None is the end.
    pub fn next(&mut self) -> Option<Option<Tell>> {
        let mut m = MSG::default();
        if unsafe { GetMessageW(&mut m, None, 0, 0) }.0 <= 0 { return None; }
        for t in [Tell::Quit, Tell::NewVersion, Tell::Rename] {
            if m.message == WM_APP + 1 + t as u32 { return if t == Tell::Quit { None } else { Some(Some(t)) }; }
        }
        unsafe {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        Some(None)
    }
}
pub const HOST: u8 = 1;
pub fn natural_scroll() -> bool { false }
pub fn com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}
fn exe_of(w: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(w, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(crate::keys::file_name(&String::from_utf16_lossy(&b[..n as usize])).to_string())
    }
}
/// Remembers the last window, so an unchanged one costs a single call
#[derive(Default)]
pub struct Front {
    window: isize,
    exe: Option<String>,
}
impl Front {
    pub fn exe(&mut self) -> Option<&str> {
        let w = unsafe { GetForegroundWindow() };
        if w.0 as isize != self.window {
            self.window = w.0 as isize;
            self.exe = if w.0.is_null() { None } else { exe_of(w) };
        }
        self.exe.as_deref()
    }
}
/// Our own file, in small letters
pub fn own_name() -> String {
    std::env::current_exe().ok().and_then(|e| e.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default()
}
/// The body of a page, if it answers 200 and is not longer than `max`
pub fn http_get(url: &str, max: usize) -> Option<Vec<u8>> {
    use std::ffi::c_void;
    use windows::Win32::Networking::WinHttp::*;
    struct Net(*mut c_void);
    impl Drop for Net { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
    let some = |h: *mut c_void| (!h.is_null()).then_some(Net(h));
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;
    let (host, path, agent) = (wide(host), wide(&format!("/{path}")), wide(&format!("MacropadEmber/{}", crate::update::VERSION)));
    unsafe {
        let s = some(WinHttpOpen(PCWSTR(agent.as_ptr()), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(s.0, 10000, 10000, 20000, 20000).ok()?;
        let c = some(WinHttpConnect(s.0, PCWSTR(host.as_ptr()), 443, 0))?;
        let r = some(WinHttpOpenRequest(c.0, windows::core::w!("GET"), PCWSTR(path.as_ptr()), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as *mut c_void), &mut n, std::ptr::null_mut()).ok()?;
        if code != 200 { return None; }
        let (mut body, mut part) = (vec![], vec![0u8; 65536]);
        loop {
            let mut got = 0;
            WinHttpReadData(r.0, part.as_mut_ptr() as *mut c_void, part.len() as u32, &mut got).ok()?;
            if got == 0 { return Some(body); }
            body.extend_from_slice(&part[..got as usize]);
            if body.len() > max { return None; }
        }
    }
}
/// Drives of Picos that wait for a firmware
pub fn pico_drives() -> Vec<std::path::PathBuf> {
    use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    use windows::Win32::System::Diagnostics::Debug::{SetThreadErrorMode, SEM_FAILCRITICALERRORS};
    let bits = unsafe {
        let _ = SetThreadErrorMode(SEM_FAILCRITICALERRORS, None); // no "insert a disk" window for an empty card reader
        GetLogicalDrives()
    };
    (0..26u8).filter(|i| bits >> i & 1 != 0).map(|i| format!("{}:\\", (b'A' + i) as char))
        .filter(|d| unsafe { GetDriveTypeW(PCWSTR(wide(d).as_ptr())) } == 2) // removable
        .filter(|d| std::fs::read_to_string(format!("{d}INFO_UF2.TXT")).is_ok_and(|t| t.contains("RPI-RP2")))
        .map(Into::into).collect()
}
/// Programs that have a window now, for the picker
pub fn open_programs() -> Vec<String> {
    unsafe extern "system" fn each(w: HWND, p: LPARAM) -> BOOL {
        let v = unsafe { &mut *(p.0 as *mut Vec<String>) };
        if unsafe { IsWindowVisible(w).as_bool() && GetWindowTextLengthW(w) > 0 } {
            v.extend(exe_of(w));
        }
        BOOL(1)
    }
    let mut v: Vec<String> = vec![];
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    let own = own_name();
    v.retain(|e| !["explorer.exe", own.as_str(), "textinputhost.exe", "applicationframehost.exe"].contains(&e.to_lowercase().as_str()));
    v.sort_by_key(|e| e.to_lowercase());
    v.dedup();
    v
}
#[derive(Default)]
pub struct Volume {
    dev: Option<IAudioEndpointVolume>,
    age: u32,
}
impl Volume {
    pub fn get(&mut self) -> Option<(u8, bool)> {
        unsafe {
            // The default output can change at any time, so look it up again now and then
            self.age += 1;
            if self.dev.is_none() || self.age > 15 {
                self.age = 0;
                let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                self.dev = e.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| d.Activate(CLSCTX_ALL, None)).ok();
            }
            let d = self.dev.as_ref()?;
            match (d.GetMasterVolumeLevelScalar(), d.GetMute()) {
                (Ok(v), Ok(m)) => Some(((v * 100.0).round().clamp(0.0, 100.0) as u8, m.as_bool())),
                _ => {
                    self.dev = None;
                    None
                }
            }
        }
    }
}
#[derive(Default)]
pub struct Player {
    all: Option<Sessions>,
}
impl Player {
    /// "Artist - Title" while something plays
    pub fn track(&mut self) -> Option<String> {
        if self.all.is_none() {
            self.all = Sessions::RequestAsync().ok()?.join().ok();
        }
        let s = self.all.as_ref()?.GetCurrentSession().ok()?;
        if s.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? != Status::Playing {
            return None;
        }
        let p = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let (artist, title) = (p.Artist().ok()?.to_string(), p.Title().ok()?.to_string());
        match (artist.trim(), title.trim()) {
            ("", "") => None,
            ("", t) => Some(t.into()),
            (a, t) => Some(format!("{a} - {t}")),
        }
    }
}
pub fn run(a: &Action) {
    match a {
        Action::None => {}
        Action::Run { path, args } => shell(path, args),
        Action::Open { target } => shell(target, ""),
        Action::Text { text } => type_text(text),
    }
}
fn shell(what: &str, args: &str) {
    if what.trim().is_empty() {
        return;
    }
    let (f, a) = (wide(what.trim()), wide(args));
    // Programs often look for their files next to themselves
    let dir = std::path::Path::new(what.trim()).parent().filter(|d| d.is_dir()).map(|d| wide(&d.to_string_lossy()));
    unsafe {
        ShellExecuteW(None, windows::core::w!("open"), PCWSTR(f.as_ptr()), PCWSTR(a.as_ptr()), dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())), SW_SHOWNORMAL);
    }
}
fn type_text(t: &str) {
    let key = |vk: VIRTUAL_KEY, scan: u16, fl: KEYBD_EVENT_FLAGS| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: fl, time: 0, dwExtraInfo: 0 } } };
    let mut v = vec![];
    for u in t.replace("\r\n", "\n").encode_utf16() {
        if u == 10 {
            v.push(key(VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)));
            v.push(key(VK_RETURN, 0, KEYEVENTF_KEYUP));
        } else {
            v.push(key(VIRTUAL_KEY(0), u, KEYEVENTF_UNICODE));
            v.push(key(VIRTUAL_KEY(0), u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
        }
    }
    for c in v.chunks(64) {
        unsafe {
            SendInput(c, std::mem::size_of::<INPUT>() as i32);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub fn autostart() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(RUN_KEY).and_then(|k| k.get_value::<String, _>("Macropad9")).is_ok()
}
fn run_key() -> std::io::Result<winreg::RegKey> {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(RUN_KEY).map(|(k, _)| k)
}
fn set_autostart_to(exe: &std::path::Path) -> std::io::Result<()> {
    run_key()?.set_value("Macropad9", &format!("\"{}\" --tray", exe.display()))
}
pub fn set_autostart(on: bool) -> std::io::Result<()> {
    if on { set_autostart_to(&std::env::current_exe()?) } else { run_key()?.delete_value("Macropad9") }
}
