//! Symboles XKB (keysyms) et `KeyCode`, dans les deux sens, avec leur nom XKB : touches
//! données à `Application::key`, touches saisies sur la fenêtre racine (raccourcis
//! globaux sous X11) et combinaisons proposées au portail (Wayland).
use crate::{platform::linux::ffi::xkb::Keysym, ui::runtime::KeyCode};

/// Symbole principal, nom XKB et touche ; les symboles suivants d'une même touche
/// (pavé numérique sans Verr. Num., Entrée du pavé) ne sont lus que dans un sens.
const TABLE: &[(Keysym, &str, KeyCode)] = &[
    (0xff1b, "Escape", KeyCode::Escape),
    (0xff0d, "Return", KeyCode::Enter),
    (0xff09, "Tab", KeyCode::Tab),
    (0x20, "space", KeyCode::Space),
    (0xff08, "BackSpace", KeyCode::Backspace),
    (0xffff, "Delete", KeyCode::Delete),
    (0xff63, "Insert", KeyCode::Insert),
    (0xff50, "Home", KeyCode::Home),
    (0xff57, "End", KeyCode::End),
    (0xff55, "Page_Up", KeyCode::PageUp),
    (0xff56, "Page_Down", KeyCode::PageDown),
    (0xff51, "Left", KeyCode::Left),
    (0xff53, "Right", KeyCode::Right),
    (0xff52, "Up", KeyCode::Up),
    (0xff54, "Down", KeyCode::Down),
    (0x2d, "minus", KeyCode::Minus),
    (0x3d, "equal", KeyCode::Equal),
    (0x5b, "bracketleft", KeyCode::BracketLeft),
    (0x5d, "bracketright", KeyCode::BracketRight),
    (0x5c, "backslash", KeyCode::Backslash),
    (0x3b, "semicolon", KeyCode::Semicolon),
    (0x27, "apostrophe", KeyCode::Quote),
    (0x60, "grave", KeyCode::Backquote),
    (0x2c, "comma", KeyCode::Comma),
    (0x2e, "period", KeyCode::Period),
    (0x2f, "slash", KeyCode::Slash),
    (0xffab, "KP_Add", KeyCode::NumpadAdd),
    (0xffad, "KP_Subtract", KeyCode::NumpadSubtract),
    (0xffaa, "KP_Multiply", KeyCode::NumpadMultiply),
    (0xffaf, "KP_Divide", KeyCode::NumpadDivide),
    (0xffae, "KP_Decimal", KeyCode::NumpadDecimal),
    (0xff61, "Print", KeyCode::PrintScreen),
    (0xff13, "Pause", KeyCode::Pause),
    (0xff67, "Menu", KeyCode::ContextMenu),
    (0x1008ff26, "XF86Back", KeyCode::BrowserBack),
    (0x1008ff27, "XF86Forward", KeyCode::BrowserForward),
    (0xff14, "Scroll_Lock", KeyCode::ScrollLock),
    (0xff7f, "Num_Lock", KeyCode::NumLock),
    (0xffe5, "Caps_Lock", KeyCode::CapsLock),
    (0xffe1, "Shift_L", KeyCode::Shift),
    (0xffe2, "Shift_R", KeyCode::Shift),
    (0xffe3, "Control_L", KeyCode::Control),
    (0xffe4, "Control_R", KeyCode::Control),
    (0xffe9, "Alt_L", KeyCode::Alt),
    (0xffea, "Alt_R", KeyCode::Alt),
    (0xfe03, "ISO_Level3_Shift", KeyCode::Alt),
    (0xffeb, "Super_L", KeyCode::Meta),
    (0xffec, "Super_R", KeyCode::Meta),
    // Lus seulement : variantes d'une touche déjà nommée.
    (0xff8d, "KP_Enter", KeyCode::Enter),
    (0xfe20, "ISO_Left_Tab", KeyCode::Tab),
    (0xff80, "KP_Space", KeyCode::Space),
    (0xff95, "KP_Home", KeyCode::Home),
    (0xff96, "KP_Left", KeyCode::Left),
    (0xff97, "KP_Up", KeyCode::Up),
    (0xff98, "KP_Right", KeyCode::Right),
    (0xff99, "KP_Down", KeyCode::Down),
    (0xff9a, "KP_Prior", KeyCode::PageUp),
    (0xff9b, "KP_Next", KeyCode::PageDown),
    (0xff9c, "KP_End", KeyCode::End),
    (0xff9e, "KP_Insert", KeyCode::Insert),
    (0xff9f, "KP_Delete", KeyCode::Delete),
];

const LETTERS: [KeyCode; 26] = {
    use KeyCode::*;
    [
        A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    ]
};
const DIGITS: [KeyCode; 10] = {
    use KeyCode::*;
    [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ]
};
const PAD: [KeyCode; 10] = {
    use KeyCode::*;
    [
        Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9,
    ]
};
const FUNCTIONS: [KeyCode; 24] = {
    use KeyCode::*;
    [
        F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20,
        F21, F22, F23, F24,
    ]
};

/// La touche du symbole `sym`, `None` pour un symbole sans touche nommée (« é », « ù »).
pub(in crate::platform::linux) fn key_code(sym: Keysym) -> Option<KeyCode> {
    let at = |table: &[KeyCode], first: Keysym| table.get((sym - first) as usize).copied();
    match sym {
        0x61..=0x7a => at(&LETTERS, 0x61),
        0x41..=0x5a => at(&LETTERS, 0x41),
        0x30..=0x39 => at(&DIGITS, 0x30),
        0xffb0..=0xffb9 => at(&PAD, 0xffb0),
        0xffbe..=0xffd5 => at(&FUNCTIONS, 0xffbe),
        _ => TABLE.iter().find(|(s, _, _)| *s == sym).map(|(_, _, k)| *k),
    }
}

/// Le symbole principal de la touche `key` (en minuscule pour une lettre).
pub(in crate::platform::linux) fn keysym(key: KeyCode) -> Option<Keysym> {
    let index = |table: &[KeyCode]| table.iter().position(|k| *k == key).map(|i| i as Keysym);
    index(&LETTERS)
        .map(|i| 0x61 + i)
        .or_else(|| index(&DIGITS).map(|i| 0x30 + i))
        .or_else(|| index(&PAD).map(|i| 0xffb0 + i))
        .or_else(|| index(&FUNCTIONS).map(|i| 0xffbe + i))
        .or_else(|| TABLE.iter().find(|(_, _, k)| *k == key).map(|(s, _, _)| *s))
}

/// Le nom XKB du symbole principal de `key` (`a`, `F9`, `Page_Up`, `KP_5`).
pub(in crate::platform::linux) fn keysym_name(key: KeyCode) -> Option<String> {
    let sym = keysym(key)?;
    Some(match sym {
        0x61..=0x7a | 0x30..=0x39 => char::from(sym as u8).to_string(),
        0xffb0..=0xffb9 => format!("KP_{}", sym - 0xffb0),
        0xffbe..=0xffd5 => format!("F{}", sym - 0xffbe + 1),
        _ => TABLE.iter().find(|(s, _, _)| *s == sym)?.1.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_and_keys_go_both_ways() {
        for key in [
            KeyCode::A,
            KeyCode::Z,
            KeyCode::Digit7,
            KeyCode::Numpad3,
            KeyCode::F24,
            KeyCode::PageUp,
            KeyCode::Quote,
            KeyCode::BrowserBack,
        ] {
            assert_eq!(keysym(key).and_then(key_code), Some(key), "{key:?}");
        }
        assert_eq!(key_code(0x4a), Some(KeyCode::J));
        assert_eq!(key_code(0xff9c), Some(KeyCode::End));
        assert_eq!(key_code(0xe9), None);
    }

    #[test]
    fn names_follow_xkb() {
        assert_eq!(keysym_name(KeyCode::J).as_deref(), Some("j"));
        assert_eq!(keysym_name(KeyCode::F9).as_deref(), Some("F9"));
        assert_eq!(keysym_name(KeyCode::Numpad5).as_deref(), Some("KP_5"));
        assert_eq!(keysym_name(KeyCode::Space).as_deref(), Some("space"));
        assert_eq!(keysym_name(KeyCode::PageDown).as_deref(), Some("Page_Down"));
    }
}
