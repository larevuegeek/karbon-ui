//! Vue refusée (`Application::view_rejected`) : l'ancienne reste entière à l'écran.
use crate::ui::layout::MAX_ELEMENTS;
use crate::ui::tests::support::*;
use crate::ui::view::lazy;

/// Ce que montre l'application, et ce qu'elle fait d'une vue refusée.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    List,
    TooLong,
    Duplicate,
}
#[derive(Clone, Copy)]
enum Reply {
    Stop,
    Keep,
    Back,
    /// Redemande une vue sans rien changer.
    Insist,
}
struct Pages {
    page: Rc<Cell<Page>>,
    reply: Rc<Cell<Reply>>,
    built: Rc<Cell<usize>>,
    refused: Rc<Cell<usize>>,
}
impl Application for Pages {
    type Message = ();
    fn update(&mut self, _: ()) -> bool {
        true
    }
    fn view(&self, _: &ViewContext) -> Element {
        self.built.set(self.built.get() + 1);
        // Deux lignes mémorisées, reprises d'une vue à l'autre.
        let mut rows: Vec<Element> = [10u64, 20]
            .into_iter()
            .map(|id| {
                lazy(id, &id, || {
                    Element::row(id, vec![widgets::button(id + 1, "Lire", ())])
                })
            })
            .collect();
        match self.page.get() {
            Page::List => {}
            Page::TooLong => {
                rows.extend((0..MAX_ELEMENTS as u64).map(|n| widgets::text(100 + n, "x")));
            }
            Page::Duplicate => rows.push(widgets::text(11, "déjà pris")),
        }
        Element::column(1, rows)
    }
    fn view_rejected(&mut self, error: crate::Error) -> crate::Result<bool> {
        self.refused.set(self.refused.get() + 1);
        match self.reply.get() {
            Reply::Stop => Err(error),
            Reply::Keep => Ok(false),
            Reply::Insist => Ok(true),
            Reply::Back => {
                self.page.set(Page::List);
                Ok(true)
            }
        }
    }
}

struct Bench {
    ui: UiRuntime,
    measure: Measure,
    page: Rc<Cell<Page>>,
    reply: Rc<Cell<Reply>>,
    built: Rc<Cell<usize>>,
    refused: Rc<Cell<usize>>,
}
impl Bench {
    fn new(page: Page, reply: Reply) -> Self {
        let (page, reply) = (Rc::new(Cell::new(page)), Rc::new(Cell::new(reply)));
        let (built, refused) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let app = Pages {
            page: page.clone(),
            reply: reply.clone(),
            built: built.clone(),
            refused: refused.clone(),
        };
        let ui = UiRuntime::new(app, &NoResources).unwrap();
        Self {
            ui,
            measure: Measure::default(),
            page,
            reply,
            built,
            refused,
        }
    }
    fn frame(&mut self) -> crate::Result<()> {
        let context = ViewContext {
            width: 400.,
            height: 300.,
            ..context()
        };
        self.ui
            .prepare(context, ChromeState::default(), &mut self.measure)
    }
    fn open(&mut self, page: Page) -> crate::Result<()> {
        self.page.set(page);
        self.ui.invalidate();
        self.frame()
    }
    /// Les deux lignes et leurs boutons sont là, rien d'autre.
    fn intact(&self) -> bool {
        let root = self.ui.root().unwrap();
        root.children.len() == 2
            && [10, 20].iter().all(|id| {
                root.find(ElementId(*id))
                    .is_some_and(|row| row.children.len() == 1)
            })
    }
}

#[test]
fn by_default_a_refused_view_ends_the_loop() {
    let mut bench = Bench::new(Page::List, Reply::Stop);
    bench.frame().unwrap();
    assert!(bench.open(Page::TooLong).is_err());
}

#[test]
fn a_kept_view_is_whole_and_still_answers() {
    for page in [Page::TooLong, Page::Duplicate] {
        let mut bench = Bench::new(Page::List, Reply::Keep);
        bench.frame().unwrap();
        bench.open(page).unwrap();
        assert!(bench.intact(), "les lignes reprises sont rendues");
        assert_eq!(bench.refused.get(), 1);
        // Pas de nouvel essai sans changement.
        let built = bench.built.get();
        bench.frame().unwrap();
        assert_eq!(bench.built.get(), built);
        key(&mut bench.ui, Key::Tab);
        assert_eq!(bench.ui.focused(), Some(ElementId(11)));
        // La page suivante s'affiche, et reprend encore ses lignes.
        bench.open(Page::List).unwrap();
        assert!(bench.intact());
        assert_eq!(bench.refused.get(), 1);
    }
}

#[test]
fn the_application_can_show_another_view_in_the_same_frame() {
    let mut bench = Bench::new(Page::List, Reply::Back);
    bench.frame().unwrap();
    let built = bench.built.get();
    bench.open(Page::TooLong).unwrap();
    assert_eq!(bench.built.get(), built + 2);
    assert!(bench.intact());
}

#[test]
fn an_application_that_insists_does_not_loop() {
    let mut bench = Bench::new(Page::List, Reply::Insist);
    bench.frame().unwrap();
    bench.open(Page::TooLong).unwrap();
    assert_eq!(bench.refused.get(), 3);
    assert!(bench.intact());
    bench.reply.set(Reply::Keep);
    bench.open(Page::List).unwrap();
    assert!(bench.intact());
}

#[test]
fn a_first_view_refused_is_an_error() {
    let mut bench = Bench::new(Page::TooLong, Reply::Keep);
    assert!(bench.frame().is_err());
    assert_eq!(bench.refused.get(), 0);
}
