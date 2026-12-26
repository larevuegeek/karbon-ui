//! Premier plan : aucun protocole Wayland ne le permet à une application, seul le menu de
//! fenêtre du compositeur le propose (`xdg_toplevel.wm_capabilities` dit s'il existe).
use crate::window::TopmostSupport;
use std::sync::atomic::{AtomicU8, Ordering};

const DIRECT: u8 = 0;
const WINDOW_MENU: u8 = 1;
const NONE: u8 = 2;
/// `xdg_toplevel.wm_capabilities.window_menu`.
const CAPABILITY_WINDOW_MENU: u32 = 1;

/// `DIRECT` tant que la boucle Wayland n'a pas démarré (X11, hors écran).
static SUPPORT: AtomicU8 = AtomicU8::new(DIRECT);

pub(crate) fn topmost_support() -> TopmostSupport {
    match SUPPORT.load(Ordering::Relaxed) {
        WINDOW_MENU => TopmostSupport::WindowMenu,
        NONE => TopmostSupport::None,
        _ => TopmostSupport::Direct,
    }
}
/// Boucle Wayland démarrée : menu supposé présent jusqu'à l'annonce du compositeur, que
/// ceux d'avant `xdg_wm_base` 5 n'envoient pas.
pub(super) fn started() {
    SUPPORT.store(WINDOW_MENU, Ordering::Relaxed);
}
/// Annonce du compositeur : tableau d'entiers de 32 bits.
pub(super) fn announced(capabilities: &[u8]) {
    let menu = has_window_menu(capabilities);
    SUPPORT.store(if menu { WINDOW_MENU } else { NONE }, Ordering::Relaxed);
}
fn has_window_menu(capabilities: &[u8]) -> bool {
    capabilities
        .as_chunks::<4>()
        .0
        .iter()
        .any(|c| u32::from_ne_bytes(*c) == CAPABILITY_WINDOW_MENU)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_window_menu_is_read_from_the_announced_capabilities() {
        let bytes =
            |values: &[u32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_ne_bytes()).collect() };
        assert!(has_window_menu(&bytes(&[1, 2, 3, 4])));
        assert!(has_window_menu(&bytes(&[4, 1])));
        assert!(!has_window_menu(&bytes(&[2, 3])));
        assert!(!has_window_menu(&[]));
    }
}
