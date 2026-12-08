# Raccourcis globaux

Un raccourci global arrive à l'application même quand une autre a le clavier (un jeu, un
navigateur) : mettre la musique en pause sans quitter la partie, ou lier un bouton de
souris à une combinaison. Module `karbon_ui::hotkeys`, ajouté en 0.3.41.

Code : `src/hotkeys/` (types communs), `src/platform/windows/hotkeys.rs`,
`src/platform/macos/hotkeys.rs`, `src/platform/linux/hotkeys/` (X11) et
`src/platform/linux/portal/global_shortcuts.rs` (Wayland). Tests :
`src/hotkeys/tests.rs` et ceux de chaque système.

## Utilisation

```rust
use karbon_ui::hotkeys::{Binding, GlobalHotkeys, Hotkey, HotkeyEvent, HotkeyStatus};

let hotkeys = GlobalHotkeys::start("dev.exemple.App", move |event| match event {
    HotkeyEvent::Pressed(id) => inbox.post(Msg::Hotkey(id)),
    HotkeyEvent::Status(list) => inbox.post(Msg::HotkeyStatus(list)),
    _ => {}
})?;
hotkeys.set(vec![
    Binding::new("play-pause", "Lecture ou pause", Hotkey::parse("Ctrl+Alt+P").unwrap()),
    Binding::new("next", "Morceau suivant", Hotkey::parse("Ctrl+Alt+Right").unwrap()),
]);
```

- **`start(app_id, gestionnaire)`** démarre le service, sans raccourci. `app_id` est le
  nom du fichier `.desktop` sans l'extension : le portail Linux range les raccourcis
  sous ce nom. Rend `Unsupported` quand `support()` vaut `None`.
- **`set(liste)`** remplace tous les raccourcis (une liste vide les libère). Le résultat
  arrive plus tard au gestionnaire, en `HotkeyEvent::Status` : un état par raccourci.
- **Le gestionnaire est appelé depuis un autre thread** : il poste vers l'interface
  comme un travail de fond (une `Inbox`, un canal et un réveil).
- **Lâcher la valeur libère tous les raccourcis.**
- `Binding::id` : lettres, chiffres, `-` et `_` (le portail le garde). `description` :
  ce que fait l'action, dans la langue de l'utilisateur, montré par le bureau sous
  Wayland.

## `Hotkey`

- Une touche (`KeyCode`) et Ctrl, Alt, Maj, Meta (Cmd sous macOS, touche Windows,
  Super sous Linux). Constructeurs : `Hotkey::new(KeyCode::P).control().alt()`.
- `Hotkey::parse("Ctrl+Alt+P")` : sans casse ; accepte `Control`, `Option`, `Cmd`,
  `Super`, `Win`, `Mod` (Cmd sous macOS, Ctrl ailleurs), `ArrowLeft` ou `Left`, les chiffres et la ponctuation. `Display`
  écrit la forme lue par `parse` (`Ctrl+Alt+Shift+Meta+F9`).
- `Hotkey::from_press(&press)` : la combinaison d'un `KeyPress` (pour une saisie « tapez
  votre raccourci »), `None` pour une touche de modification seule, une touche de verrouillage ou une
  touche sans nom dans la disposition active.
- `is_safe()` : la combinaison ne vole pas une touche de frappe ordinaire. Il faut Ctrl,
  Alt ou Meta, sauf pour F13 à F24, Pause et Impr. écran. Une application refuse les
  autres avant `set`.

## États

- `Active { trigger }` : enregistré. Sous Wayland, `trigger` est la combinaison choisie
  par le bureau, à afficher à la place de celle demandée (l'utilisateur a pu la changer).
- `Taken` : une autre application tient déjà cette combinaison.
- `Unavailable` : le système la refuse (touche sans code, Option seule sous macOS 15,
  refusée par l'utilisateur sous Wayland).

## Par système

| Système | Moyen | Notes |
| --- | --- | --- |
| Windows | `RegisterHotKey`, thread à lui avec sa boucle de messages | Pas de répétition (`MOD_NOREPEAT`). |
| macOS | `RegisterEventHotKey` (Carbon) sur le thread principal | Aucune permission d'accessibilité. Le code de touche suit la disposition active. macOS 15 refuse les combinaisons avec Option seule (et Maj). |
| Linux X11 | `xcb_grab_key` sur la fenêtre racine, connexion et thread à lui | Saisi aussi avec Verr. Maj et Verr. Num ; ressaisi quand la disposition change. |
| Linux Wayland | portail `org.freedesktop.portal.GlobalShortcuts` | Le bureau demande confirmation et peut changer les combinaisons. `configure()` ouvre ses réglages (portail version 2). KDE Plasma, GNOME 48 et suivants, Hyprland. |

`GlobalHotkeys::support()` dit lequel s'applique : `Native` (l'application choisit),
`Portal { configurable }` (le bureau décide) ou `None` (Wayland sans portail, aucun
affichage). Sous Linux, le portail sert dès que `WAYLAND_DISPLAY` est défini ou que
`XDG_SESSION_TYPE` vaut `wayland`, sinon X11 si `DISPLAY` est défini.

## Ce qui n'est pas fait

- Pas de relâchement : seul l'appui arrive (le portail donne `Deactivated`, les autres
  systèmes non).
- Sous Wayland, la session du portail est refermée et recréée à chaque `set` : le
  bureau peut redemander confirmation.
