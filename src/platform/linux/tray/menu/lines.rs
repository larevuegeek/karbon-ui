//! Numéros dbusmenu des lignes et leurs propriétés. GNOME garde l'état d'une ligne par
//! numéro : un numéro désigne toujours la même commande, ou toujours un séparateur.
use crate::window::{TrayEvent, TrayMenuItem};

/// Premier numéro des entrées sans numéro propre (identifiant en double ou trop grand).
const EXTRAS: i32 = 0x4000_0000;
/// Premier numéro des séparateurs.
const SEPARATORS: i32 = 0x6000_0000;

/// Valeur d'une propriété, de signature `s` ou `b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum Value {
    Text(String),
    Flag(bool),
}

/// Numéro de chaque ligne (la racine est 0) : identifiant de l'application + 1.
pub(in super::super) fn numbers(menu: &[TrayMenuItem]) -> Vec<i32> {
    let mut numbers = Vec::with_capacity(menu.len());
    let (mut extras, mut separators) = (EXTRAS, SEPARATORS);
    for item in menu {
        let next = match item {
            TrayMenuItem::Separator => &mut separators,
            TrayMenuItem::Item { id, .. } => {
                let own = i32::try_from(*id)
                    .ok()
                    .filter(|id| *id < EXTRAS - 1)
                    .map(|id| id + 1)
                    .filter(|own| !numbers.contains(own));
                if let Some(own) = own {
                    numbers.push(own);
                    continue;
                }
                &mut extras
            }
        };
        numbers.push(*next);
        *next += 1;
    }
    numbers
}

/// Ligne de numéro `number` ; `None` pour la racine ou un numéro inconnu.
pub(in super::super) fn entry(menu: &[TrayMenuItem], number: i32) -> Option<&TrayMenuItem> {
    menu.get(numbers(menu).iter().position(|n| *n == number)?)
}

/// `clicked` sur une entrée active : son identifiant d'application.
pub(in super::super) fn clicked(
    menu: &[TrayMenuItem],
    number: i32,
    event: &str,
    notify: &dyn Fn(TrayEvent),
) {
    if event == "clicked"
        && let Some(TrayMenuItem::Item {
            id, enabled: true, ..
        }) = entry(menu, number)
    {
        notify(TrayEvent::MenuItem(*id));
    }
}

/// Propriétés de la ligne, valeurs par défaut comprises : l'hôte garde les anciennes sinon.
pub(in super::super) fn properties(
    menu: &[TrayMenuItem],
    number: i32,
) -> Vec<(&'static str, Value)> {
    let text = |text: &str| Value::Text(text.into());
    match entry(menu, number) {
        None if number == 0 => vec![("children-display", text("submenu"))],
        None => Vec::new(),
        Some(TrayMenuItem::Item { label, enabled, .. }) => vec![
            ("type", text("standard")),
            ("label", Value::Text(mnemonic_free(label))),
            ("enabled", Value::Flag(*enabled)),
            ("visible", Value::Flag(true)),
        ],
        Some(TrayMenuItem::Separator) => vec![
            ("type", text("separator")),
            ("label", text("")),
            ("visible", Value::Flag(true)),
        ],
    }
}

/// Texte affiché tel quel : `_` marque un raccourci clavier dans dbusmenu, il est doublé.
pub(in super::super) fn mnemonic_free(label: &str) -> String {
    label.replace('_', "__")
}
