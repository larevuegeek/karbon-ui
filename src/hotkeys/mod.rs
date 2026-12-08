//! Global hotkeys: key combinations that reach the application while another one has
//! the keyboard. [`GlobalHotkeys`] runs them, [`Hotkey`] is one combination.
// Organisation : la combinaison et son écriture ici (`hotkey.rs`), le service commun
// (`service.rs`) ; l'enregistrement natif dans `platform` : `RegisterHotKey` (Windows),
// hotkeys Carbon (macOS), saisie des touches sur la fenêtre racine (X11) et portail
// `GlobalShortcuts` (Wayland) ; ailleurs, `Unsupported`.
mod hotkey;
mod service;
#[cfg(test)]
mod tests;

pub use hotkey::Hotkey;
pub(crate) use service::Handler;
pub use service::{Binding, GlobalHotkeys, HotkeyEvent, HotkeyStatus, HotkeySupport};
