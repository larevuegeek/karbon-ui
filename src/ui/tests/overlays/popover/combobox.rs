//! Liste de suggestions (combobox) : Tab passe d'abord par le `on_key` du champ.
use super::*;

struct Suggest {
    open: bool,
    /// Le champ garde Tab pour lui (édition en tableur : valider, passer à la suite).
    keeps_tab: bool,
    keys: Vec<u64>,
    closed: usize,
}
struct SuggestApp(Rc<RefCell<Suggest>>);
impl Application for SuggestApp {
    type Message = Msg;
    fn view(&self, _: &ViewContext) -> Element {
        let m = self.0.borrow();
        let page = Element::column(
            1,
            vec![
                Element::custom(
                    2,
                    TextInput::new("", |text| Msg::Text(2, text))
                        .label("Titre")
                        .on_key(|k| Msg::Click(if k == Key::Tab { 50 } else { 51 })),
                ),
                widgets::button(3, "Suivant", Msg::Click(9)),
            ],
        );
        let mut layers = vec![];
        if m.open {
            layers.push(Element::popover(
                100,
                Popover::new("Suggestions", Anchor::Element(ElementId(2)), Msg::Click(4))
                    .combobox(),
                widgets::text(101, "Proposition"),
            ));
        }
        Element::layers(999, page, layers)
    }
    fn update(&mut self, message: Msg) -> bool {
        let mut m = self.0.borrow_mut();
        match message {
            Msg::Click(50) => {
                m.keys.push(50);
                m.keeps_tab
            }
            Msg::Click(4) => {
                m.closed += 1;
                m.open = false;
                true
            }
            _ => false,
        }
    }
}

fn suggest(keeps_tab: bool) -> (UiRuntime, Rc<RefCell<Suggest>>, Measure) {
    let m = Rc::new(RefCell::new(Suggest {
        open: true,
        keeps_tab,
        keys: vec![],
        closed: 0,
    }));
    let mut ui = UiRuntime::new(SuggestApp(m.clone()), &NoResources).unwrap();
    let mut measure = Measure::default();
    prepare(&mut ui, &mut measure);
    ui.accessibility_action(AccessibilityAction::Focus(ElementId(2)))
        .unwrap();
    prepare(&mut ui, &mut measure);
    let tab = UiEvent::KeyDown {
        key: Key::Tab,
        shift: false,
        repeat: false,
    };
    assert!(ui.event(tab).handled);
    prepare(&mut ui, &mut measure);
    (ui, m, measure)
}

#[test]
fn tab_in_a_combobox_reaches_the_field_first() {
    // Le champ s'en sert : la liste reste, le focus aussi.
    let (ui, m, _) = suggest(true);
    assert_eq!((m.borrow().keys.clone(), m.borrow().closed), (vec![50], 0));
    assert_eq!(ui.focused(), Some(ElementId(2)));
    // Il l'ignore : la liste se ferme et Tab avance comme avant.
    let (ui, m, _) = suggest(false);
    assert_eq!((m.borrow().keys.clone(), m.borrow().closed), (vec![50], 1));
    assert_eq!(ui.focused(), Some(ElementId(3)));
}
