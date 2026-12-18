//! Conversion des pixels de l'icône (menu : `menu/tests.rs`). Le service D-Bus
//! se vérifie à la main (voir `docs/windows.md`, zone de notification).
use super::pixmap;
use crate::ui::scene::Image;

#[test]
fn pixels_become_straight_argb() {
    // BGRA prémultiplié : rouge à moitié transparent, puis transparent.
    let image = Image::new(2, 1, vec![0, 0, 128, 128, 0, 0, 0, 0]).unwrap();
    let pixels: Vec<[u8; 4]> = pixmap::straight_pixels(&image).collect();
    assert_eq!(pixels, [[128, 255, 0, 0], [0, 0, 0, 0]]);
}
