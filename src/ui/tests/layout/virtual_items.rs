//! Grille fenêtrée (`<k-virtual-grid>`) : place réservée pour toute la liste, plage
//! demandée autour de la vue, cases à la colonne de leur élément, regard gardé en place.
use crate::ui::tests::support::*;

const COLUMNS: usize = 4;

/// Hauteur de la case `i` : rangées paires de 100 px, impaires de 140 px.
fn cell_height(i: usize) -> f32 {
    if (i / COLUMNS).is_multiple_of(2) {
        100.
    } else {
        140.
    }
}

/// Une zone qui défile : un en-tête de 100 px puis la grille de `count` cases dont
/// l'application construit la plage demandée.
struct GridApp {
    count: usize,
    range: Rc<Cell<(usize, usize)>>,
    asked: Rc<Cell<usize>>,
}
impl Application for GridApp {
    type Message = Msg;
    fn view(&self, _: &ViewContext) -> Element {
        let (start, end) = self.range.get();
        let cells = (start..end.min(self.count))
            .map(|i| {
                box_node(
                    1_000 + i as u64,
                    Length::Fill(1.),
                    Length::Px(cell_height(i)),
                )
            })
            .collect();
        Element::scroll(
            1,
            Axis::Vertical,
            Element::column(
                2,
                vec![
                    box_node(3, Length::Fill(1.), Length::Px(100.)),
                    Element::grid(4, COLUMNS, cells).gap(10.).virtual_items(
                        self.count,
                        start,
                        |r| Msg::Select(r.start as u64, r.end as u64),
                    ),
                ],
            ),
        )
    }
    fn update(&mut self, message: Msg) -> bool {
        if let Msg::Select(start, end) = message {
            self.asked.set(self.asked.get() + 1);
            self.range.set((start as usize, end as usize));
            return true;
        }
        false
    }
}

/// L'application, sa plage et le nombre de demandes reçues.
type Harness = (UiRuntime, Rc<Cell<(usize, usize)>>, Rc<Cell<usize>>);

fn grid_app(count: usize, range: (usize, usize)) -> Harness {
    let range = Rc::new(Cell::new(range));
    let asked = Rc::new(Cell::new(0));
    let app = GridApp {
        count,
        range: range.clone(),
        asked: asked.clone(),
    };
    (UiRuntime::new(app, &NoResources).unwrap(), range, asked)
}

/// Images jusqu'au repos : chaque demande reconstruit la vue à l'image suivante.
fn settle(ui: &mut UiRuntime, measure: &mut Measure) {
    for _ in 0..10 {
        prepare(ui, measure);
    }
}

fn rect(ui: &UiRuntime, id: u64) -> Option<RectF> {
    ui.root().unwrap().find(ElementId(id)).map(|n| n.bounds())
}

#[test]
fn the_grid_reserves_the_height_of_the_whole_list() {
    // 1000 cases sur 4 colonnes : 250 rangées ; construites : 10 rangées (moyenne 120 px).
    let (mut ui, _, _) = grid_app(1_000, (0, 40));
    let mut measure = Measure::default();
    prepare(&mut ui, &mut measure);
    let s = scroll_metrics(&ui, 1);
    near(s.extent, 100. + 250. * 130. - 10.);
}

#[test]
fn the_grid_asks_for_the_rows_around_the_view() {
    let (mut ui, range, asked) = grid_app(1_000, (0, 400));
    let mut measure = Measure::default();
    settle(&mut ui, &mut measure);
    // 100 rangées construites pour une vue de 360 px : la grille en demande moins.
    let (start, end) = range.get();
    assert_eq!(start, 0);
    assert!(end < 100 && end % COLUMNS == 0, "{start}..{end}");
    assert!(asked.get() >= 1);
    // Loin dans la liste : la plage suit, en rangées entières, et la vue est remplie.
    let p = PointF { x: 30., y: 200. };
    wheel(&mut ui, p, 0., 20_000.);
    settle(&mut ui, &mut measure);
    let (start, end) = range.get();
    assert_eq!(start % COLUMNS, 0);
    assert!(start > 400 && end > start, "{start}..{end}");
    let view = scroll_metrics(&ui, 1).viewport;
    let visible = (start..end)
        .filter_map(|i| rect(&ui, 1_000 + i as u64))
        .filter(|r| r.bottom > view.top && r.top < view.bottom)
        .count();
    assert!(visible >= COLUMNS, "{visible} cases visibles");
}

#[test]
fn a_new_range_keeps_the_watched_card_in_place() {
    let (mut ui, range, _) = grid_app(1_000, (0, 80));
    let mut measure = Measure::default();
    settle(&mut ui, &mut measure);
    let p = PointF { x: 30., y: 200. };
    wheel(&mut ui, p, 0., 3_000.);
    settle(&mut ui, &mut measure);
    let (start, end) = range.get();
    let view = scroll_metrics(&ui, 1).viewport;
    let watched = (start..end)
        .find(|&i| {
            rect(&ui, 1_000 + i as u64).is_some_and(|r| r.top >= view.top && r.top < view.bottom)
        })
        .unwrap();
    let before = rect(&ui, 1_000 + watched as u64).unwrap();
    // L'application lâche deux rangées en haut (déjà hors de la vue) : rien ne bouge.
    range.set((start + 2 * COLUMNS, end));
    ui.invalidate();
    prepare(&mut ui, &mut measure);
    let after = rect(&ui, 1_000 + watched as u64).unwrap();
    near(after.top, before.top);
    near(after.left, before.left);
}

#[test]
fn a_card_takes_the_column_of_its_item() {
    // Une plage qui ne commence pas une rangée : l'élément 6 reste en 3e colonne.
    let (mut ui, _, _) = grid_app(100, (6, 30));
    let mut measure = Measure::default();
    prepare(&mut ui, &mut measure);
    let six = rect(&ui, 1_006).unwrap();
    let eight = rect(&ui, 1_008).unwrap();
    let column = (six.right - six.left) + 10.;
    near(six.left - eight.left, 2. * column);
}

#[test]
fn a_virtual_grid_needs_a_grid_layout() {
    let root = Element::column(1, vec![]).virtual_items(10, 0, |_| Msg::Click(1));
    assert!(layout::validate(&root).is_err());
}
