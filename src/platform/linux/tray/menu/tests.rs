use super::{
    Value, clicked,
    lines::{entry, mnemonic_free},
    numbers, properties,
};
use crate::window::{TrayEvent, TrayMenuItem};
use std::{cell::RefCell, collections::HashMap};

fn item(id: u32, label: &str, enabled: bool) -> TrayMenuItem {
    TrayMenuItem::Item {
        id,
        label: label.into(),
        enabled,
    }
}

/// Menu de RustMusic sans morceau, puis avec (RustMusic #113).
fn idle() -> Vec<TrayMenuItem> {
    vec![
        item(3, "Nothing playing", false),
        TrayMenuItem::Separator,
        item(1, "Show", true),
        TrayMenuItem::Separator,
        item(2, "Quit", true),
    ]
}
fn playing() -> Vec<TrayMenuItem> {
    vec![
        item(3, "One of Two", false),
        item(4, "Pause", true),
        item(5, "Previous", true),
        item(6, "Next", true),
        TrayMenuItem::Separator,
        item(1, "Show", true),
        TrayMenuItem::Separator,
        item(2, "Quit", true),
    ]
}

/// Choix remis à l'application pour un événement sur ce numéro.
fn choice(menu: &[TrayMenuItem], number: i32, event: &str) -> Vec<TrayEvent> {
    let events = RefCell::new(Vec::new());
    clicked(menu, number, event, &|event| {
        events.borrow_mut().push(event)
    });
    events.into_inner()
}

type Properties = Vec<(&'static str, Value)>;
type Layout = Vec<(i32, Properties)>;

fn layout(menu: &[TrayMenuItem]) -> Layout {
    numbers(menu)
        .into_iter()
        .map(|number| (number, properties(menu, number)))
        .collect()
}

/// Ce que publiait la version 0.3.50 : rang + 1, sans `type` sur une entrée.
fn old_layout(menu: &[TrayMenuItem]) -> Layout {
    let old = |item: &TrayMenuItem| match item {
        TrayMenuItem::Separator => vec![("type", Value::Text("separator".into()))],
        TrayMenuItem::Item { label, enabled, .. } => vec![
            ("label", Value::Text(label.clone())),
            ("enabled", Value::Flag(*enabled)),
            ("visible", Value::Flag(true)),
        ],
    };
    (1..).zip(menu.iter().map(old)).collect()
}

/// Cache de l'extension AppIndicator de GNOME (`dbusMenu.js`) : une ligne connue garde ses
/// anciennes propriétés, et n'est refaite (trait ou entrée) que si `type` est envoyé.
#[derive(Default)]
struct GnomeHost {
    lines: HashMap<i32, (HashMap<&'static str, Value>, bool)>,
    order: Vec<i32>,
}
impl GnomeHost {
    fn update(&mut self, layout: Layout) {
        self.order = layout.iter().map(|(number, _)| *number).collect();
        for (number, properties) in layout {
            let typed = properties.iter().any(|(name, _)| *name == "type");
            let known = self.lines.contains_key(&number);
            let (store, separator) = self.lines.entry(number).or_default();
            store.extend(properties);
            if typed || !known {
                *separator = store.get("type") == Some(&Value::Text("separator".into()));
            }
        }
        self.lines.retain(|number, _| self.order.contains(number));
    }
    /// Lignes à l'écran : texte, et si un clic y est possible.
    fn shown(&self) -> Vec<(String, bool)> {
        let line = |number| {
            let (store, separator) = &self.lines[number];
            let label = match store.get("label") {
                Some(Value::Text(label)) => label.clone(),
                _ => String::new(),
            };
            let enabled = store.get("enabled") != Some(&Value::Flag(false));
            (label, enabled && !separator)
        };
        self.order.iter().map(line).collect()
    }
}

/// Ce que l'hôte doit montrer.
fn expected(menu: &[TrayMenuItem]) -> Vec<(String, bool)> {
    menu.iter()
        .map(|item| match item {
            TrayMenuItem::Separator => (String::new(), false),
            TrayMenuItem::Item { label, enabled, .. } => (label.clone(), *enabled),
        })
        .collect()
}

#[test]
fn a_number_keeps_its_role_from_one_menu_to_the_next() {
    let mut roles = HashMap::new();
    for menu in [idle(), playing(), idle()] {
        let numbers = numbers(&menu);
        assert!(!numbers.contains(&0), "0 est la racine");
        for (number, line) in numbers.iter().zip(&menu) {
            let role = match line {
                TrayMenuItem::Item { id, .. } => Some(*id),
                TrayMenuItem::Separator => None,
            };
            assert_eq!(*roles.entry(*number).or_insert(role), role);
        }
    }
    assert_eq!(numbers(&idle())[0], 4);
}

#[test]
fn gnome_shows_every_entry_when_playback_starts_and_stops() {
    let mut host = GnomeHost::default();
    for menu in [idle(), playing(), idle(), playing()] {
        host.update(layout(&menu));
        assert_eq!(host.shown(), expected(&menu));
    }
}

/// Le constat de #113 : « Pause » et « Next » inertes, un « Quit » fantôme.
#[test]
fn ranks_as_numbers_reproduce_the_greyed_entries() {
    let mut host = GnomeHost::default();
    host.update(old_layout(&idle()));
    host.update(old_layout(&playing()));
    let shown = host.shown();
    let shown: Vec<(&str, bool)> = shown.iter().map(|(l, on)| (l.as_str(), *on)).collect();
    assert_eq!(
        shown,
        [
            ("One of Two", false),
            ("Pause", false),
            ("Previous", true),
            ("Next", false),
            ("Quit", false),
            ("Show", true),
            ("", false),
            ("Quit", true),
        ]
    );
}

#[test]
fn a_click_reports_the_application_id() {
    let menu = playing();
    let click = |index: usize| choice(&menu, numbers(&menu)[index], "clicked");
    assert_eq!(click(1), [TrayEvent::MenuItem(4)]);
    assert_eq!(click(3), [TrayEvent::MenuItem(6)]);
    assert_eq!(click(7), [TrayEvent::MenuItem(2)]);
    // Grisée, séparateur, racine, numéro inconnu, survol.
    assert_eq!(click(0), []);
    assert_eq!(click(4), []);
    assert_eq!(choice(&menu, 0, "clicked"), []);
    assert_eq!(choice(&menu, -1, "clicked"), []);
    assert_eq!(choice(&menu, numbers(&menu)[1], "hovered"), []);
}

#[test]
fn unusual_application_ids_stay_distinct_and_clickable() {
    let ids = [
        0,
        7,
        7,
        u32::MAX,
        0x3fff_fffe,
        0x3fff_ffff,
        0x4000_0000,
        0x5fff_ffff,
        0x7fff_ffff,
    ];
    let mut menu: Vec<TrayMenuItem> = ids.iter().map(|id| item(*id, "x", true)).collect();
    menu.insert(3, TrayMenuItem::Separator);
    menu.push(TrayMenuItem::Separator);
    let numbers = numbers(&menu);
    let mut unique = numbers.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), menu.len());
    assert!(unique[0] > 0);
    for (number, line) in numbers.iter().zip(&menu) {
        assert_eq!(entry(&menu, *number), Some(line));
        let wanted = match line {
            TrayMenuItem::Item { id, .. } => vec![TrayEvent::MenuItem(*id)],
            TrayMenuItem::Separator => Vec::new(),
        };
        assert_eq!(choice(&menu, *number, "clicked"), wanted);
    }
}

#[test]
fn every_line_states_its_type_and_label() {
    let menu = [item(40, "Show_all", true), TrayMenuItem::Separator];
    let text = |text: &str| Value::Text(text.into());
    assert_eq!(
        properties(&menu, 0),
        [("children-display", text("submenu"))]
    );
    assert_eq!(
        properties(&menu, 41),
        [
            ("type", text("standard")),
            ("label", text("Show__all")),
            ("enabled", Value::Flag(true)),
            ("visible", Value::Flag(true)),
        ]
    );
    assert_eq!(
        properties(&menu, numbers(&menu)[1]),
        [
            ("type", text("separator")),
            ("label", text("")),
            ("visible", Value::Flag(true)),
        ]
    );
    assert_eq!(properties(&menu, 9), []);
    assert_eq!(mnemonic_free("a_b"), "a__b");
}
