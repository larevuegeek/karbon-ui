//! Une combinaison de touches : écriture (`Ctrl+Alt+J`), lecture, et construction depuis
//! une touche saisie (`KeyPress`).
use crate::ui::runtime::{KeyCode, KeyPress};
use std::fmt;

/// A key combination for a global hotkey: one key and the modifiers held with it.
///
/// Its text form is the one of [`fmt::Display`] and [`Hotkey::parse`]: the modifiers in
/// the order `Ctrl`, `Alt`, `Shift`, `Meta`, then the key, joined by `+`
/// (`Ctrl+Alt+J`, `Meta+F9`, `Shift+ArrowUp`). `Meta` is the Windows key, or Cmd on a
/// Mac keyboard.
///
/// ```
/// use karbon_ui::{hotkeys::Hotkey, ui::runtime::KeyCode};
///
/// let hotkey = Hotkey::parse("ctrl + alt + j").unwrap();
/// assert_eq!(hotkey, Hotkey::new(KeyCode::J).control().alt());
/// assert_eq!(hotkey.to_string(), "Ctrl+Alt+J");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hotkey {
    /// The key.
    pub key: KeyCode,
    /// Ctrl is held.
    pub control: bool,
    /// Alt (Option on a Mac keyboard) is held.
    pub alt: bool,
    /// Shift is held.
    pub shift: bool,
    /// The Windows key (Cmd on a Mac keyboard) is held.
    pub meta: bool,
}

/// Nom de chaque touche admise, tel qu'écrit par `Display` ; les touches absentes
/// (modificateurs seuls, verrous, `Unidentified`) ne font pas un raccourci.
pub(crate) const KEY_NAMES: &[(KeyCode, &str)] = &[
    (KeyCode::A, "A"),
    (KeyCode::B, "B"),
    (KeyCode::C, "C"),
    (KeyCode::D, "D"),
    (KeyCode::E, "E"),
    (KeyCode::F, "F"),
    (KeyCode::G, "G"),
    (KeyCode::H, "H"),
    (KeyCode::I, "I"),
    (KeyCode::J, "J"),
    (KeyCode::K, "K"),
    (KeyCode::L, "L"),
    (KeyCode::M, "M"),
    (KeyCode::N, "N"),
    (KeyCode::O, "O"),
    (KeyCode::P, "P"),
    (KeyCode::Q, "Q"),
    (KeyCode::R, "R"),
    (KeyCode::S, "S"),
    (KeyCode::T, "T"),
    (KeyCode::U, "U"),
    (KeyCode::V, "V"),
    (KeyCode::W, "W"),
    (KeyCode::X, "X"),
    (KeyCode::Y, "Y"),
    (KeyCode::Z, "Z"),
    (KeyCode::Digit0, "0"),
    (KeyCode::Digit1, "1"),
    (KeyCode::Digit2, "2"),
    (KeyCode::Digit3, "3"),
    (KeyCode::Digit4, "4"),
    (KeyCode::Digit5, "5"),
    (KeyCode::Digit6, "6"),
    (KeyCode::Digit7, "7"),
    (KeyCode::Digit8, "8"),
    (KeyCode::Digit9, "9"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
    (KeyCode::F13, "F13"),
    (KeyCode::F14, "F14"),
    (KeyCode::F15, "F15"),
    (KeyCode::F16, "F16"),
    (KeyCode::F17, "F17"),
    (KeyCode::F18, "F18"),
    (KeyCode::F19, "F19"),
    (KeyCode::F20, "F20"),
    (KeyCode::F21, "F21"),
    (KeyCode::F22, "F22"),
    (KeyCode::F23, "F23"),
    (KeyCode::F24, "F24"),
    (KeyCode::Escape, "Escape"),
    (KeyCode::Enter, "Enter"),
    (KeyCode::Tab, "Tab"),
    (KeyCode::Space, "Space"),
    (KeyCode::Backspace, "Backspace"),
    (KeyCode::Delete, "Delete"),
    (KeyCode::Insert, "Insert"),
    (KeyCode::Home, "Home"),
    (KeyCode::End, "End"),
    (KeyCode::PageUp, "PageUp"),
    (KeyCode::PageDown, "PageDown"),
    (KeyCode::Left, "ArrowLeft"),
    (KeyCode::Right, "ArrowRight"),
    (KeyCode::Up, "ArrowUp"),
    (KeyCode::Down, "ArrowDown"),
    (KeyCode::Minus, "Minus"),
    (KeyCode::Equal, "Equal"),
    (KeyCode::BracketLeft, "BracketLeft"),
    (KeyCode::BracketRight, "BracketRight"),
    (KeyCode::Backslash, "Backslash"),
    (KeyCode::Semicolon, "Semicolon"),
    (KeyCode::Quote, "Quote"),
    (KeyCode::Backquote, "Backquote"),
    (KeyCode::Comma, "Comma"),
    (KeyCode::Period, "Period"),
    (KeyCode::Slash, "Slash"),
    (KeyCode::Numpad0, "Numpad0"),
    (KeyCode::Numpad1, "Numpad1"),
    (KeyCode::Numpad2, "Numpad2"),
    (KeyCode::Numpad3, "Numpad3"),
    (KeyCode::Numpad4, "Numpad4"),
    (KeyCode::Numpad5, "Numpad5"),
    (KeyCode::Numpad6, "Numpad6"),
    (KeyCode::Numpad7, "Numpad7"),
    (KeyCode::Numpad8, "Numpad8"),
    (KeyCode::Numpad9, "Numpad9"),
    (KeyCode::NumpadAdd, "NumpadAdd"),
    (KeyCode::NumpadSubtract, "NumpadSubtract"),
    (KeyCode::NumpadMultiply, "NumpadMultiply"),
    (KeyCode::NumpadDivide, "NumpadDivide"),
    (KeyCode::NumpadDecimal, "NumpadDecimal"),
    (KeyCode::PrintScreen, "PrintScreen"),
    (KeyCode::Pause, "Pause"),
    (KeyCode::ContextMenu, "ContextMenu"),
];

/// Autres noms admis à la lecture.
const KEY_ALIASES: &[(&str, KeyCode)] = &[
    ("left", KeyCode::Left),
    ("right", KeyCode::Right),
    ("up", KeyCode::Up),
    ("down", KeyCode::Down),
    ("esc", KeyCode::Escape),
    ("return", KeyCode::Enter),
    ("del", KeyCode::Delete),
    ("ins", KeyCode::Insert),
    ("pgup", KeyCode::PageUp),
    ("pgdn", KeyCode::PageDown),
    ("-", KeyCode::Minus),
    ("=", KeyCode::Equal),
    ("[", KeyCode::BracketLeft),
    ("]", KeyCode::BracketRight),
    ("\\", KeyCode::Backslash),
    (";", KeyCode::Semicolon),
    ("'", KeyCode::Quote),
    ("`", KeyCode::Backquote),
    (",", KeyCode::Comma),
    (".", KeyCode::Period),
    ("/", KeyCode::Slash),
];

impl Hotkey {
    /// `key` alone, without modifier; add them with [`control`](Self::control),
    /// [`alt`](Self::alt), [`shift`](Self::shift) and [`meta`](Self::meta).
    pub const fn new(key: KeyCode) -> Self {
        Self {
            key,
            control: false,
            alt: false,
            shift: false,
            meta: false,
        }
    }
    /// With Ctrl.
    pub const fn control(mut self) -> Self {
        self.control = true;
        self
    }
    /// With Alt (Option on a Mac keyboard).
    pub const fn alt(mut self) -> Self {
        self.alt = true;
        self
    }
    /// With Shift.
    pub const fn shift(mut self) -> Self {
        self.shift = true;
        self
    }
    /// With the Windows key (Cmd on a Mac keyboard).
    pub const fn meta(mut self) -> Self {
        self.meta = true;
        self
    }
    /// The combination of a key pressed in the window (for an application that lets the
    /// user type the hotkey); `None` for a modifier pressed alone, a lock key, or a key
    /// that has no name in the active layout.
    pub fn from_press(press: &KeyPress) -> Option<Self> {
        Self::name(press.key)?;
        Some(Self {
            key: press.key,
            control: press.control,
            alt: press.alt,
            shift: press.shift,
            meta: press.meta,
        })
    }
    /// Reads the text form (`Ctrl+Alt+J`). Case and spaces around `+` do not matter;
    /// `Control`, `Option`, `Cmd`, `Super` and `Win` are accepted for the modifiers,
    /// `Mod` means Cmd on macOS and Ctrl elsewhere, and a single character names its
    /// key (`Ctrl+-`). `None` when a part is unknown or the key is missing.
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('+').map(str::trim).collect();
        // `Ctrl++` : le dernier `+` est la touche… qui n'existe pas seule ; refusé.
        let (last, modifiers) = parts.split_last()?;
        let mut hotkey = Self::new(Self::key_named(last)?);
        for part in modifiers {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => hotkey.control = true,
                "alt" | "option" | "opt" => hotkey.alt = true,
                "shift" => hotkey.shift = true,
                "meta" | "cmd" | "command" | "super" | "win" | "logo" => hotkey.meta = true,
                "mod" if cfg!(target_os = "macos") => hotkey.meta = true,
                "mod" => hotkey.control = true,
                _ => return None,
            }
        }
        Some(hotkey)
    }
    /// At least one of Ctrl, Alt and the Windows/Cmd key is held: a hotkey without them
    /// would take a key from every other application (Shift alone only changes a
    /// letter's case). F13 to F24, Pause and Print Screen are left alone by programs and
    /// are accepted without modifier too.
    pub fn is_safe(&self) -> bool {
        self.control
            || self.alt
            || self.meta
            || matches!(
                self.key,
                KeyCode::F13
                    | KeyCode::F14
                    | KeyCode::F15
                    | KeyCode::F16
                    | KeyCode::F17
                    | KeyCode::F18
                    | KeyCode::F19
                    | KeyCode::F20
                    | KeyCode::F21
                    | KeyCode::F22
                    | KeyCode::F23
                    | KeyCode::F24
                    | KeyCode::Pause
                    | KeyCode::PrintScreen
            )
    }
    /// La touche peut faire un raccourci : ni un modificateur seul, ni un verrou, ni une
    /// touche sans nom.
    pub(crate) fn named(&self) -> bool {
        Self::name(self.key).is_some()
    }
    /// Nom de la touche, `None` pour une touche qui ne fait pas un raccourci.
    pub(crate) fn name(key: KeyCode) -> Option<&'static str> {
        KEY_NAMES.iter().find(|(k, _)| *k == key).map(|(_, n)| *n)
    }
    fn key_named(name: &str) -> Option<KeyCode> {
        if name.is_empty() {
            return None;
        }
        KEY_NAMES
            .iter()
            .find(|(_, n)| n.eq_ignore_ascii_case(name))
            .map(|(k, _)| *k)
            .or_else(|| {
                KEY_ALIASES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name))
                    .map(|(_, k)| *k)
            })
            .or_else(|| {
                let digit = name.strip_prefix("Digit").or(name.strip_prefix("digit"))?;
                Self::key_named(digit).filter(|_| digit.len() == 1)
            })
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [
            (self.control, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.meta, "Meta"),
        ] {
            if held {
                write!(f, "{name}+")?;
            }
        }
        f.write_str(Self::name(self.key).unwrap_or("?"))
    }
}
