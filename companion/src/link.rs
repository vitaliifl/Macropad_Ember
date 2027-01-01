//! USB connection. The system lets the tray part and the settings window have the pad open together:
//! each gets a copy of every answer, so `ask` skips those that don't repeat its own question.
use crate::i18n::tr;
use crate::proto::{Msg, Pad};
use std::time::{Duration, Instant};

pub struct Usb {
    dev: hidapi::HidDevice,
}
impl Usb {
    pub fn open(api: &mut hidapi::HidApi) -> Option<Self> {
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
