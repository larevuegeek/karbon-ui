use super::{hotkey::KEY_NAMES, *};
use crate::ui::runtime::{KeyCode, KeyPress};

#[test]
fn text_form_round_trips() {
    for text in [
        "Ctrl+Alt+J",
        "Meta+F9",
        "Shift+ArrowUp",
        "Ctrl+Alt+Shift+Meta+Numpad5",
        "Alt+Minus",
        "F13",
    ] {
        let hotkey = Hotkey::parse(text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(hotkey.to_string(), text);
    }
}

#[test]
fn parse_accepts_aliases_and_case() {
    let expected = Hotkey::new(KeyCode::Left).control().shift();
    assert_eq!(Hotkey::parse("control + shift + left"), Some(expected));
    assert_eq!(Hotkey::parse("CTRL+SHIFT+ARROWLEFT"), Some(expected));
    assert_eq!(
        Hotkey::parse("Win+1"),
        Some(Hotkey::new(KeyCode::Digit1).meta())
    );
    assert_eq!(
        Hotkey::parse("Super+Digit1"),
        Some(Hotkey::new(KeyCode::Digit1).meta())
    );
    assert_eq!(
        Hotkey::parse("Option+,"),
        Some(Hotkey::new(KeyCode::Comma).alt())
    );
    let modifier = if cfg!(target_os = "macos") {
        Hotkey::new(KeyCode::K).meta()
    } else {
        Hotkey::new(KeyCode::K).control()
    };
    assert_eq!(Hotkey::parse("Mod+K"), Some(modifier));
}

#[test]
fn parse_refuses_what_is_not_a_hotkey() {
    for text in [
        "",
        "Ctrl+",
        "Ctrl++",
        "Hyper+J",
        "Ctrl+Shift",
        "Ctrl+Digit12",
        "Ctrl+Plop",
    ] {
        assert_eq!(Hotkey::parse(text), None, "{text:?}");
    }
}

#[test]
fn a_pressed_key_becomes_a_hotkey_unless_it_is_a_modifier() {
    let press = KeyPress {
        control: true,
        alt: true,
        ..KeyPress::new(KeyCode::F9, true)
    };
    assert_eq!(
        Hotkey::from_press(&press),
        Some(Hotkey::new(KeyCode::F9).control().alt())
    );
    for key in [
        KeyCode::Control,
        KeyCode::Shift,
        KeyCode::CapsLock,
        KeyCode::Unidentified,
    ] {
        assert_eq!(Hotkey::from_press(&KeyPress::new(key, true)), None);
    }
}

#[test]
fn a_hotkey_without_modifier_is_not_safe() {
    assert!(!Hotkey::new(KeyCode::Space).is_safe());
    assert!(!Hotkey::new(KeyCode::A).shift().is_safe());
    assert!(Hotkey::new(KeyCode::A).alt().is_safe());
    assert!(Hotkey::new(KeyCode::F15).is_safe());
}

#[test]
fn every_named_key_has_one_name() {
    for (i, (key, name)) in KEY_NAMES.iter().enumerate() {
        assert!(
            KEY_NAMES[i + 1..]
                .iter()
                .all(|(k, n)| k != key && n != name),
            "{name}"
        );
        assert_eq!(Hotkey::parse(name).map(|h| h.key), Some(*key));
    }
}
