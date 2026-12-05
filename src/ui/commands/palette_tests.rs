//! La palette de commandes dans une fenêtre simulée (option `editor`).
use super::{tests::editor_keymap, *};
use crate::{
    application::Application,
    platform::headless::{HeadlessApp, HeadlessOptions},
    ui::{
        element::{Element, ElementId},
        prelude::{ViewContext, column, layers},
        runtime::Key,
        scene::PointF,
    },
};

/// Une application qui ouvre la palette et note la commande choisie.
#[derive(Default)]
struct Palette {
    state: PaletteState,
    items: Vec<PaletteItem>,
    chosen: Vec<String>,
}

impl Application for Palette {
    type Message = PaletteMsg;
    fn view(&self, _: &ViewContext) -> Element {
        let mut overlays = Vec::new();
        if self.state.is_open() {
            overlays.push(
                CommandPalette::new("palette", &self.state, &self.items, |m| m)
                    .at(PointF { x: 20., y: 20. })
                    .build(),
            );
        }
        layers("root", column("page", []), overlays)
    }
    fn update(&mut self, message: PaletteMsg) -> bool {
        let reply = self.state.update(message, &self.items);
        self.chosen.extend(reply.chosen);
        reply.rebuild
    }
}

fn palette_window() -> HeadlessApp<Palette> {
    let keymap = editor_keymap();
    let items = keymap
        .commands()
        .iter()
        .map(|c| PaletteItem {
            id: c.id.clone(),
            name: c.name.clone(),
            detail: keymap.shortcut_text(&c.id, ShortcutNames::French),
        })
        .collect();
    let mut state = PaletteState::default();
    state.open();
    let app = Palette {
        state,
        items,
        chosen: Vec::new(),
    };
    let options = HeadlessOptions {
        width: 800.,
        height: 600.,
        ..Default::default()
    };
    HeadlessApp::with_options(app, options).unwrap()
}

fn line(index: u64) -> ElementId {
    ElementId::named("palette").child("line").item(index)
}

#[test]
fn the_palette_is_used_entirely_from_the_keyboard() {
    let mut w = palette_window();
    // Le champ a le clavier dès l'ouverture.
    let search = ElementId::named("palette").child("search");
    assert_eq!(w.focused(), Some(search));
    w.type_text("sup").unwrap();
    assert_eq!(w.app().state.query(), "sup");
    assert!(w.find(line(0)).is_some() && w.find(line(1)).is_none());
    // Une recherche plus large, la flèche du bas, puis Entrée.
    for _ in 0..3 {
        w.press(Key::Backspace).unwrap();
    }
    w.type_text("e").unwrap();
    w.press(Key::Down).unwrap();
    assert_eq!(w.app().state.selected(), 1);
    let expected = {
        let shown = w.app().state.matches(&w.app().items);
        w.app().items[shown[1]].id.clone()
    };
    w.press(Key::Enter).unwrap();
    assert_eq!(w.app().chosen, [expected]);
    assert!(!w.app().state.is_open());
}

#[test]
fn the_palette_closes_on_escape_and_a_click_chooses_a_line() {
    let mut w = palette_window();
    w.press(Key::Escape).unwrap();
    assert!(!w.app().state.is_open() && w.app().chosen.is_empty());
    let mut w = palette_window();
    w.type_text("enreg").unwrap();
    assert!(w.find(line(0)).is_some());
    w.click(line(0)).unwrap();
    assert_eq!(w.app().chosen, ["file.save"]);
    // Témoin : rien ne correspond, la ligne le dit et Entrée ne choisit rien.
    let mut w = palette_window();
    w.type_text("zzz").unwrap();
    assert!(w.contains_text("Aucune commande ne correspond."));
    w.press(Key::Enter).unwrap();
    assert!(w.app().chosen.is_empty());
}
