//! Conversion des pixels de l'icône (menu : `menu/tests.rs`) et méthodes servies par
//! l'icône. Le service D-Bus se vérifie à la main (voir `docs/windows.md`, zone de
//! notification).
use super::{item, pixmap, service::UNKNOWN_METHOD};
use crate::ui::scene::Image;

#[test]
fn pixels_become_straight_argb() {
    // BGRA prémultiplié : rouge à moitié transparent, puis transparent.
    let image = Image::new(2, 1, vec![0, 0, 128, 128, 0, 0, 0, 0]).unwrap();
    let pixels: Vec<[u8; 4]> = pixmap::straight_pixels(&image).collect();
    assert_eq!(pixels, [[128, 255, 0, 0], [0, 0, 0, 0]]);
}

/// Jeton d'activation refusé par `UnknownMethod` : l'extension AppIndicator de GNOME
/// arrête son curseur d'attente et ne le redemande plus (RustMusic #113).
#[test]
fn activation_token_is_an_unknown_method() {
    assert_eq!(UNKNOWN_METHOD, "org.freedesktop.DBus.Error.UnknownMethod");
    assert!(!item::served("ProvideXdgActivationToken"));
    assert!(!item::served("Unknown"));
    for member in ["Activate", "SecondaryActivate", "ContextMenu", "Scroll"] {
        assert!(item::served(member), "{member}");
    }
}
