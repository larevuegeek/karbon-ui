//! Raccourcis globaux hors des trois systèmes : aucun.
use crate::hotkeys::{Binding, Handler, HotkeySupport};

pub(crate) fn support() -> HotkeySupport {
    HotkeySupport::None
}

pub(crate) struct Service;

impl Service {
    pub fn start(_app_id: &str, _handler: Handler) -> crate::Result<Self> {
        Err(crate::Error::Unsupported {
            reason: "global hotkeys are not available on this system",
        })
    }
    pub fn set(&self, _bindings: Vec<Binding>) {}
    pub fn configure(&self) -> bool {
        false
    }
}
