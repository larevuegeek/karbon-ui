//! Codes de touches virtuels macOS (`kVK_*`) et `KeyCode` : les touches sans caractère
//! par leur code, les autres par le caractère que la disposition active leur donne
//! (comme sous Windows, la touche marquée Z donne `KeyCode::Z` sur un clavier français).
use crate::ui::runtime::KeyCode;

/// Touches nommées par leur code, quel que soit la disposition.
const FIXED: &[(u16, KeyCode)] = &[
    (0x24, KeyCode::Enter),
    (0x4C, KeyCode::Enter),
    (0x30, KeyCode::Tab),
    (0x31, KeyCode::Space),
    (0x33, KeyCode::Backspace),
    (0x35, KeyCode::Escape),
    (0x75, KeyCode::Delete),
    (0x72, KeyCode::Insert),
    (0x73, KeyCode::Home),
    (0x77, KeyCode::End),
    (0x74, KeyCode::PageUp),
    (0x79, KeyCode::PageDown),
    (0x7B, KeyCode::Left),
    (0x7C, KeyCode::Right),
    (0x7D, KeyCode::Down),
    (0x7E, KeyCode::Up),
    (0x7A, KeyCode::F1),
    (0x78, KeyCode::F2),
    (0x63, KeyCode::F3),
    (0x76, KeyCode::F4),
    (0x60, KeyCode::F5),
    (0x61, KeyCode::F6),
    (0x62, KeyCode::F7),
    (0x64, KeyCode::F8),
    (0x65, KeyCode::F9),
    (0x6D, KeyCode::F10),
    (0x67, KeyCode::F11),
    (0x6F, KeyCode::F12),
    (0x69, KeyCode::F13),
    (0x6B, KeyCode::F14),
    (0x71, KeyCode::F15),
    (0x6A, KeyCode::F16),
    (0x40, KeyCode::F17),
    (0x4F, KeyCode::F18),
    (0x50, KeyCode::F19),
    (0x5A, KeyCode::F20),
    (0x52, KeyCode::Numpad0),
    (0x53, KeyCode::Numpad1),
    (0x54, KeyCode::Numpad2),
    (0x55, KeyCode::Numpad3),
    (0x56, KeyCode::Numpad4),
    (0x57, KeyCode::Numpad5),
    (0x58, KeyCode::Numpad6),
    (0x59, KeyCode::Numpad7),
    (0x5B, KeyCode::Numpad8),
    (0x5C, KeyCode::Numpad9),
    (0x45, KeyCode::NumpadAdd),
    (0x4E, KeyCode::NumpadSubtract),
    (0x43, KeyCode::NumpadMultiply),
    (0x4B, KeyCode::NumpadDivide),
    (0x41, KeyCode::NumpadDecimal),
    (0x6E, KeyCode::ContextMenu),
    (0x37, KeyCode::Meta),
    (0x36, KeyCode::Meta),
    (0x38, KeyCode::Shift),
    (0x3C, KeyCode::Shift),
    (0x3A, KeyCode::Alt),
    (0x3D, KeyCode::Alt),
    (0x3B, KeyCode::Control),
    (0x3E, KeyCode::Control),
    (0x39, KeyCode::CapsLock),
    (0x47, KeyCode::NumLock),
];

/// Place des touches à caractère sur un clavier américain (`kVK_ANSI_*`) : repli quand la
/// disposition ne donne pas le caractère (chiffres d'un clavier français, sans Maj).
const ANSI: &[(u16, KeyCode)] = &[
    (0x00, KeyCode::A),
    (0x0B, KeyCode::B),
    (0x08, KeyCode::C),
    (0x02, KeyCode::D),
    (0x0E, KeyCode::E),
    (0x03, KeyCode::F),
    (0x05, KeyCode::G),
    (0x04, KeyCode::H),
    (0x22, KeyCode::I),
    (0x26, KeyCode::J),
    (0x28, KeyCode::K),
    (0x25, KeyCode::L),
    (0x2E, KeyCode::M),
    (0x2D, KeyCode::N),
    (0x1F, KeyCode::O),
    (0x23, KeyCode::P),
    (0x0C, KeyCode::Q),
    (0x0F, KeyCode::R),
    (0x01, KeyCode::S),
    (0x11, KeyCode::T),
    (0x20, KeyCode::U),
    (0x09, KeyCode::V),
    (0x0D, KeyCode::W),
    (0x07, KeyCode::X),
    (0x10, KeyCode::Y),
    (0x06, KeyCode::Z),
    (0x1D, KeyCode::Digit0),
    (0x12, KeyCode::Digit1),
    (0x13, KeyCode::Digit2),
    (0x14, KeyCode::Digit3),
    (0x15, KeyCode::Digit4),
    (0x17, KeyCode::Digit5),
    (0x16, KeyCode::Digit6),
    (0x1A, KeyCode::Digit7),
    (0x1C, KeyCode::Digit8),
    (0x19, KeyCode::Digit9),
    (0x1B, KeyCode::Minus),
    (0x18, KeyCode::Equal),
    (0x21, KeyCode::BracketLeft),
    (0x1E, KeyCode::BracketRight),
    (0x2A, KeyCode::Backslash),
    (0x29, KeyCode::Semicolon),
    (0x27, KeyCode::Quote),
    (0x32, KeyCode::Backquote),
    (0x2B, KeyCode::Comma),
    (0x2F, KeyCode::Period),
    (0x2C, KeyCode::Slash),
];

/// La touche d'un caractère sans modificateur.
fn from_character(character: char) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [
        A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    ];
    const DIGITS: [KeyCode; 10] = [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    let lower = character.to_ascii_lowercase();
    Some(match lower {
        'a'..='z' => LETTERS[(lower as u8 - b'a') as usize],
        '0'..='9' => DIGITS[(lower as u8 - b'0') as usize],
        '-' => Minus,
        '=' => Equal,
        '[' => BracketLeft,
        ']' => BracketRight,
        '\\' => Backslash,
        ';' => Semicolon,
        '\'' => Quote,
        '`' => Backquote,
        ',' => Comma,
        '.' => Period,
        '/' => Slash,
        _ => return None,
    })
}

/// La touche de code `code` qui donne `character` (sans modificateur) dans la disposition
/// active.
pub(in crate::platform::macos) fn key_code(code: u16, character: Option<char>) -> KeyCode {
    if let Some((_, key)) = FIXED.iter().find(|(c, _)| *c == code) {
        return *key;
    }
    if let Some(key) = character.and_then(from_character) {
        return key;
    }
    // Un chiffre de la rangée du haut qui donne un autre caractère sans Maj (« & »).
    match ANSI.iter().find(|(c, _)| *c == code) {
        Some((_, key))
            if matches!(
                key,
                KeyCode::Digit0
                    | KeyCode::Digit1
                    | KeyCode::Digit2
                    | KeyCode::Digit3
                    | KeyCode::Digit4
                    | KeyCode::Digit5
                    | KeyCode::Digit6
                    | KeyCode::Digit7
                    | KeyCode::Digit8
                    | KeyCode::Digit9
            ) =>
        {
            *key
        }
        _ => KeyCode::Unidentified,
    }
}

/// Le code de la touche `key` : par sa place pour une touche sans caractère, sinon la
/// touche dont `character` (le caractère d'un code dans la disposition active) donne
/// `key`, sinon sa place sur un clavier américain.
pub(in crate::platform::macos) fn virtual_key(
    key: KeyCode,
    character: impl Fn(u16) -> Option<char>,
) -> Option<u16> {
    if let Some((code, _)) = FIXED.iter().find(|(_, k)| *k == key) {
        return Some(*code);
    }
    (0..0x80u16)
        .filter(|code| !FIXED.iter().any(|(c, _)| c == code))
        .find(|&code| character(code).and_then(from_character) == Some(key))
        .or_else(|| ANSI.iter().find(|(_, k)| *k == key).map(|(c, _)| *c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Caractères d'un clavier français (AZERTY) pour quelques codes.
    fn azerty(code: u16) -> Option<char> {
        Some(match code {
            0x00 => 'q',
            0x0C => 'a',
            0x0D => 'z',
            0x06 => 'w',
            0x12 => '&',
            0x13 => 'é',
            _ => return None,
        })
    }

    #[test]
    fn letters_follow_the_layout() {
        assert_eq!(key_code(0x0C, Some('a')), KeyCode::A);
        assert_eq!(virtual_key(KeyCode::A, azerty), Some(0x0C));
        assert_eq!(virtual_key(KeyCode::Q, azerty), Some(0x00));
    }

    #[test]
    fn digits_keep_their_place_when_the_layout_shifts_them() {
        assert_eq!(key_code(0x12, Some('&')), KeyCode::Digit1);
        assert_eq!(virtual_key(KeyCode::Digit1, azerty), Some(0x12));
    }

    #[test]
    fn keys_without_character_go_by_their_code() {
        assert_eq!(key_code(0x65, None), KeyCode::F9);
        assert_eq!(virtual_key(KeyCode::F9, |_| None), Some(0x65));
        assert_eq!(key_code(0x53, Some('1')), KeyCode::Numpad1);
        assert_eq!(key_code(0x2A, Some('$')), KeyCode::Unidentified);
    }
}
