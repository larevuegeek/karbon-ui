//! Choix du service : le portail dans une session Wayland (XWayland ne voit que les
//! fenêtres X11), la saisie X11 sinon.
use super::x11;
use crate::{
    hotkeys::{Binding, Handler, HotkeySupport},
    platform::linux::portal::{GlobalShortcuts, global_shortcuts_version},
};

/// Session Wayland : un compositeur annoncé.
fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
        || std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v == "wayland")
}

pub(crate) fn support() -> HotkeySupport {
    if wayland() {
        match global_shortcuts_version() {
            Some(version) => HotkeySupport::Portal {
                configurable: version >= 2,
            },
            None => HotkeySupport::None,
        }
    } else if std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty()) {
        HotkeySupport::Native
    } else {
        HotkeySupport::None
    }
}

pub(crate) struct Service(Inner);
enum Inner {
    X11(x11::Service),
    Portal(GlobalShortcuts),
}

impl Service {
    pub fn start(app_id: &str, handler: Handler) -> crate::Result<Self> {
        let inner = if wayland() {
            Inner::Portal(GlobalShortcuts::start(app_id, handler)?)
        } else {
            Inner::X11(x11::Service::start(handler)?)
        };
        Ok(Self(inner))
    }
    pub fn set(&self, bindings: Vec<Binding>) {
        match &self.0 {
            Inner::X11(service) => service.set(bindings),
            Inner::Portal(service) => service.set(bindings),
        }
    }
    pub fn configure(&self) -> bool {
        match &self.0 {
            Inner::X11(_) => false,
            Inner::Portal(service) => service.configure(),
        }
    }
}
