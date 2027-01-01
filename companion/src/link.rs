//! USB connection. The system lets the tray part and the settings window have the pad open together:
//! each gets a copy of every answer, so `ask` skips those that don't repeat its own question.
use crate::i18n::tr;
use crate::proto::{Msg, Pad};
use std::time::{Duration, Instant};

pub struct Usb {
    dev: hidapi::HidDevice,
}
impl Usb {
    fn open(api: &mut hidapi::HidApi) -> Option<Self> {
        api.refresh_devices().ok()?;
        let info = api.device_list().find(|d| d.vendor_id() == 0xFEED && d.product_id() == 0x3909 && d.usage_page() == 0xFF60 && d.usage() == 0x61)?;
        info.open_device(api).ok().map(|dev| Self { dev })
    }
    pub fn send(&self, m: &Msg) -> Result<(), String> {
        let mut b = [0u8; 33]; // report id 0 comes first
        b[1..].copy_from_slice(m);
        self.dev.write(&b).map(|_| ()).map_err(|e| e.to_string())
    }
    pub fn read(&self, ms: i32) -> Result<Option<Msg>, String> {
        let mut m = [0u8; 32];
        match self.dev.read_timeout(&mut m, ms) {
            Ok(0) => Ok(None),
            Ok(_) => Ok(Some(m)),
            Err(e) => Err(e.to_string()),
        }
    }
}
/// Looks for the pad
#[derive(Default)]
pub struct Finder {
    #[cfg(not(target_os = "macos"))]
    api: Option<hidapi::HidApi>,
}
#[cfg(not(target_os = "macos"))]
impl Finder {
    pub fn open(&mut self) -> Option<Usb> {
        if self.api.is_none() { self.api = hidapi::HidApi::new().ok(); }
        self.api.as_mut().and_then(Usb::open)
    }
}
/// On a Mac each search runs the event loop of its thread. In the thread of the window that would be a loop inside a loop,
/// and the window library stops the program then. So one thread does nothing but search.
#[cfg(target_os = "macos")]
impl Finder {
    pub fn open(&mut self) -> Option<Usb> {
        use std::sync::{mpsc::{channel, Sender}, Mutex, OnceLock};
        static ASK: OnceLock<Mutex<Sender<Sender<Option<Usb>>>>> = OnceLock::new();
        let ask = ASK.get_or_init(|| {
            let (ask, asked) = channel::<Sender<Option<Usb>>>();
            std::thread::spawn(move || {
                let mut api = None;
                for back in asked {
                    if api.is_none() { api = hidapi::HidApi::new().ok(); }
                    let _ = back.send(api.as_mut().and_then(Usb::open));
                }
            });
            Mutex::new(ask)
        });
        let (back, found) = channel();
        ask.lock().ok()?.send(back).ok()?;
        found.recv().ok()?
    }
}
impl Pad for Usb {
    fn ask(&mut self, m: &Msg, echo: usize) -> Result<Msg, String> {
        while self.read(0)?.is_some() {}
        for _ in 0..3 {
            self.send(m)?;
            let until = Instant::now() + Duration::from_millis(400);
            while Instant::now() < until {
                if let Some(r) = self.read(50)? {
                    if r[..echo] == m[..echo] {
                        return Ok(r);
                    }
                    if r[0] == 0xFF && r[1..echo] == m[1..echo] {
                        return Err(tr("стара прошивка: залийте новішу").into());
                    }
                }
            }
        }
        Err(tr("макропад не відповідає").into())
    }
}
