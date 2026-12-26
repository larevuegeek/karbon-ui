//! Glisser-déposer : distinction clic/glissement, annulations et défilement en bord
//! de zone.
use crate::ui::drag_drop::*;
use crate::ui::tests::support::*;
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};
#[derive(Default)]
struct Data {
    clicks: usize,
    drops: Vec<DropEvent>,
    disabled: bool,
    remove_source: bool,
    group: u64,
}
struct App(Rc<RefCell<Data>>);
impl Application for App {
    type Message = Msg;
    fn view(&self, _: &ViewContext) -> Element {
        let data = self.0.borrow();
        let mut children = vec![];
        if !data.remove_source {
            children.push(
                widgets::button(2, "Source", Msg::Click(1))
                    .height(Length::Px(60.))
                    .draggable(DragSource::new(7, 100)),
            );
        }
        let button = Button::new("Cible", Msg::Click(2));
        children.push(
            Element::custom(
                3,
                if data.disabled {
                    button.disabled()
                } else {
                    button
                },
            )
            .height(Length::Px(60.))
            .drop_target(DropTarget::new(data.group, 200, |event| {
                Msg::Drop(3, event)
            })),
        );
        Element::column(1, children).gap(8.)
    }
    fn update(&mut self, message: Msg) -> bool {
        match message {
            Msg::Click(_) => self.0.borrow_mut().clicks += 1,
            Msg::Drop(target, event) => {
                assert_eq!(target, 3);
                self.0.borrow_mut().drops.push(event);
            }
            other => panic!("unexpected message {other:?}"),
        }
        false
    }
}
fn setup() -> (UiRuntime, Measure, Rc<RefCell<Data>>) {
    let data = Rc::new(RefCell::new(Data {
        group: 7,
        ..Default::default()
    }));
    let mut ui = UiRuntime::new(App(Rc::clone(&data)), &NoResources).unwrap();
    let mut m = Measure::default();
    prepare(&mut ui, &mut m);
    (ui, m, data)
}
fn point(ui: &UiRuntime, id: u64, bottom: bool) -> PointF {
    let r = ui.root().unwrap().find(ElementId(id)).unwrap().rect;
    PointF {
        x: r.left + 15.,
        y: if bottom { r.bottom - 12. } else { r.top + 12. },
    }
}
#[test]
fn click_and_drag_are_distinct_and_drop_does_not_rebuild_or_layout_during_motion() {
    let (mut ui, mut m, data) = setup();
    let p = point(&ui, 2, false);
    assert!(ui.event(UiEvent::PointerDown(p)).capture);
    ui.event(UiEvent::PointerMove(PointF {
        x: p.x + 2.,
        y: p.y + 2.,
    }));
    assert!(ui.event(UiEvent::PointerUp(p)).release);
    assert_eq!(data.borrow().clicks, 1);
    let target = point(&ui, 3, true);
    let before = ui.stats();
    ui.event(UiEvent::PointerDown(p));
    ui.event(UiEvent::PointerMove(target));
    prepare(&mut ui, &mut m);
    assert!(ui.has_capture());
    assert_eq!(ui.stats().views, before.views);
    assert_eq!(ui.stats().layouts, before.layouts);
    assert!(ui.event(UiEvent::PointerUp(target)).release);
    assert!(!ui.has_capture());
    assert_eq!(data.borrow().clicks, 1);
    assert_eq!(
        data.borrow().drops,
        [DropEvent {
            group: 7,
            source: 100,
            target: 200,
            position: DropPosition::After
        }]
    );
}
#[test]
fn cancel_escape_focus_loss_incompatible_and_disabled_targets_never_commit() {
    let (mut ui, mut m, data) = setup();
    for mode in 0..5 {
        data.borrow_mut().group = if mode == 3 { 99 } else { 7 };
        data.borrow_mut().disabled = mode == 4;
        ui.invalidate();
        prepare(&mut ui, &mut m);
        let p = point(&ui, 2, false);
        let t = point(&ui, 3, false);
        ui.event(UiEvent::PointerDown(p));
        ui.event(UiEvent::PointerMove(t));
        let reply = match mode {
            0 => ui.event(UiEvent::Cancel),
            1 => ui.event(UiEvent::KeyDown {
                key: Key::Escape,
                shift: false,
                repeat: false,
            }),
            2 => ui.event(UiEvent::FocusChanged(false)),
            _ => ui.event(UiEvent::PointerUp(t)),
        };
        assert!(reply.release);
        ui.event(UiEvent::PointerUp(t));
        ui.event(UiEvent::KeyUp(Key::Escape));
        ui.event(UiEvent::FocusChanged(true));
        assert!(!ui.has_capture());
        assert!(data.borrow().drops.is_empty());
        assert_eq!(data.borrow().clicks, 0);
    }
}
#[test]
fn a_rebuild_that_keeps_the_source_keeps_the_drag() {
    let (mut ui, mut m, data) = setup();
    let p = point(&ui, 2, false);
    let t = point(&ui, 3, true);
    // Avant le seuil, puis pendant le glisser.
    ui.event(UiEvent::PointerDown(p));
    ui.invalidate();
    prepare(&mut ui, &mut m);
    ui.event(UiEvent::PointerMove(t));
    ui.invalidate();
    prepare(&mut ui, &mut m);
    assert!(ui.event(UiEvent::PointerUp(t)).release);
    assert_eq!(data.borrow().drops.len(), 1);
    assert_eq!(data.borrow().clicks, 0);
}
#[test]
fn removing_the_source_cancels_the_pending_drop() {
    let (mut ui, mut m, data) = setup();
    let p = point(&ui, 2, false);
    let t = point(&ui, 3, false);
    ui.event(UiEvent::PointerDown(p));
    ui.event(UiEvent::PointerMove(t));
    data.borrow_mut().remove_source = true;
    ui.invalidate();
    prepare(&mut ui, &mut m);
    assert!(ui.event(UiEvent::PointerUp(t)).release);
    assert!(data.borrow().drops.is_empty());
    assert_eq!(data.borrow().clicks, 0);
}
/// Quarante cases de 50 unités dans une zone défilante, toutes sources et cibles.
struct Rows {
    axis: Axis,
    drops: Rc<RefCell<Vec<DropEvent>>>,
}
impl Application for Rows {
    type Message = Msg;
    fn view(&self, _: &ViewContext) -> Element {
        let cells = (0..40)
            .map(|i| {
                let cell = widgets::button(10 + i, "Ligne", Msg::Click(i));
                let cell = match self.axis {
                    Axis::Vertical => cell.height(Length::Px(50.)),
                    Axis::Horizontal => cell.width(Length::Px(50.)),
                };
                cell.draggable(DragSource::new(1, i)).drop_target(
                    DropTarget::new(1, i, |event| Msg::Drop(90, event)).axis(self.axis),
                )
            })
            .collect();
        let content = match self.axis {
            Axis::Vertical => Element::column(2, cells),
            Axis::Horizontal => Element::row(2, cells).width(Length::Px(2000.)),
        };
        Element::scroll(1, self.axis, content)
    }
    fn update(&mut self, message: Msg) -> bool {
        let Msg::Drop(90, event) = message else {
            panic!("unexpected message {message:?}");
        };
        self.drops.borrow_mut().push(event);
        false
    }
}
/// Un glisser commencé sur la première case, et l'horloge de ses images.
struct EdgeDrag {
    ui: UiRuntime,
    measure: Measure,
    now: Instant,
    drops: Rc<RefCell<Vec<DropEvent>>>,
}
impl EdgeDrag {
    fn new(axis: Axis) -> Self {
        let drops = Rc::new(RefCell::new(vec![]));
        let app = Rows {
            axis,
            drops: Rc::clone(&drops),
        };
        let mut drag = Self {
            ui: UiRuntime::new(app, &NoResources).unwrap(),
            measure: Measure::default(),
            // En avance sur l'horloge murale : seul le temps donné ici compte.
            now: Instant::now() + Duration::from_secs(60),
            drops,
        };
        drag.prepare();
        drag.ui.event(UiEvent::PointerDown(center(&drag.ui, 10)));
        drag
    }
    fn prepare(&mut self) {
        self.ui
            .prepare_at(
                context(),
                ChromeState::default(),
                &mut self.measure,
                self.now,
            )
            .unwrap();
    }
    fn offset(&self) -> f32 {
        scroll_metrics(&self.ui, 1).offset
    }
    /// Pointeur à `distance` du bord de fin (ou de début) de la zone.
    fn point(&self, distance: f32, end: bool) -> PointF {
        let s = scroll_metrics(&self.ui, 1);
        let along = |start: f32, stop: f32| {
            if end {
                stop - distance
            } else {
                start + distance
            }
        };
        let (x, y) = (s.viewport.left + 20., s.viewport.top + 20.);
        match s.axis {
            Axis::Vertical => PointF {
                x,
                y: along(s.viewport.top, s.viewport.bottom),
            },
            Axis::Horizontal => PointF {
                x: along(s.viewport.left, s.viewport.right),
                y,
            },
        }
    }
    fn hold(&mut self, distance: f32, end: bool) -> PointF {
        let p = self.point(distance, end);
        self.ui.event(UiEvent::PointerMove(p));
        self.prepare();
        p
    }
    /// `count` images espacées de `step` millisecondes, sans aucun mouvement.
    fn frames(&mut self, count: u32, step: u64) {
        for _ in 0..count {
            self.now += Duration::from_millis(step);
            self.ui.event(UiEvent::Timer(self.now));
            self.prepare();
        }
    }
    /// Plus rien ne bouge ni ne demande d'image (le survol rejoint d'abord le contenu).
    fn assert_still(&mut self) {
        let offset = self.offset();
        self.frames(1, 200);
        assert_eq!(self.ui.next_wake(), None);
        self.frames(5, 16);
        assert_eq!(self.offset(), offset);
    }
}
#[test]
fn edge_scrolling_goes_on_across_rebuilds() {
    let mut drag = EdgeDrag::new(Axis::Vertical);
    let p = drag.hold(5., true);
    drag.frames(5, 16);
    let before = drag.offset();
    drag.ui.invalidate();
    drag.frames(5, 16);
    assert!(drag.offset() > before);
    drag.ui.event(UiEvent::PointerUp(p));
    assert_eq!(drag.drops.borrow().len(), 1);
}
#[test]
fn dragging_near_a_scroll_edge_moves_the_viewport_without_relayout() {
    let mut drag = EdgeDrag::new(Axis::Vertical);
    let before = drag.ui.stats();
    drag.hold(5., true);
    drag.frames(1, 16);
    assert!(drag.offset() > 0.);
    assert_eq!(drag.ui.stats().views, before.views);
    assert_eq!(drag.ui.stats().layouts, before.layouts);
    assert!(drag.ui.event(UiEvent::Cancel).release);
}
#[test]
fn a_still_pointer_at_an_edge_keeps_scrolling_both_ways_and_on_both_axes() {
    for axis in [Axis::Vertical, Axis::Horizontal] {
        let mut drag = EdgeDrag::new(axis);
        drag.hold(5., true);
        assert!(drag.ui.next_wake().is_some());
        drag.frames(10, 16);
        let first = drag.offset();
        drag.frames(10, 16);
        assert!(first > 0.);
        near(drag.offset(), first * 2.);
        drag.hold(5., false);
        drag.frames(10, 16);
        near(drag.offset(), first);
    }
}
#[test]
fn edge_scrolling_follows_time_not_frames_nor_pointer_moves() {
    let run = |count, step, distance, moves| {
        let mut drag = EdgeDrag::new(Axis::Vertical);
        drag.hold(distance, true);
        for _ in 0..count {
            for _ in 0..moves {
                drag.hold(distance, true);
            }
            drag.frames(1, step);
        }
        drag.offset()
    };
    let slow_screen = run(10, 32, 5., 0);
    near(run(40, 8, 5., 0), slow_screen);
    near(run(10, 32, 5., 4), slow_screen);
    // Plus près du bord, plus vite.
    assert!(run(10, 32, 1., 0) > slow_screen);
    assert!(run(10, 32, 20., 0) < slow_screen);
    // Une image très en retard ne fait pas sauter la page.
    near(run(1, 3_000, 5., 0), run(1, 50, 5., 0));
}
#[test]
fn edge_scrolling_stops_out_of_the_band_on_release_on_cancellation_and_at_the_end() {
    let escape = || UiEvent::KeyDown {
        key: Key::Escape,
        shift: false,
        repeat: false,
    };
    for stop in 0..7 {
        let mut drag = EdgeDrag::new(Axis::Vertical);
        let p = drag.hold(5., true);
        drag.frames(5, 16);
        assert!(drag.offset() > 0.);
        match stop {
            0 => {
                drag.hold(40., true);
            }
            // Hors de la zone, souris gardée par la fenêtre.
            1 => {
                drag.hold(-10., true);
            }
            2 => {
                drag.ui.event(UiEvent::PointerLeave);
            }
            3 => {
                drag.ui.event(UiEvent::PointerUp(p));
            }
            4 => {
                drag.ui.event(UiEvent::Cancel);
            }
            5 => {
                drag.ui.event(escape());
            }
            _ => {
                drag.ui.event(UiEvent::FocusChanged(false));
            }
        }
        drag.assert_still();
    }
    // En butée, puis de nouveau dans l'autre sens.
    let mut drag = EdgeDrag::new(Axis::Vertical);
    drag.hold(5., true);
    drag.frames(200, 16);
    assert_eq!(drag.offset(), scroll_metrics(&drag.ui, 1).max_offset());
    drag.assert_still();
    let paints = drag.ui.stats().paints;
    drag.frames(5, 16);
    assert_eq!(drag.ui.stats().paints, paints);
    drag.hold(5., false);
    drag.frames(200, 16);
    assert_eq!(drag.offset(), 0.);
    drag.assert_still();
}
#[test]
fn pressing_in_the_band_without_dragging_does_not_scroll() {
    let mut drag = EdgeDrag::new(Axis::Vertical);
    let last = drag.point(5., true);
    drag.ui.event(UiEvent::Cancel);
    drag.ui.event(UiEvent::PointerDown(last));
    drag.hold(6., true);
    drag.frames(10, 16);
    assert_eq!(drag.offset(), 0.);
    drag.assert_still();
}
#[test]
fn a_drop_lands_on_the_row_brought_under_the_still_pointer() {
    let mut drag = EdgeDrag::new(Axis::Vertical);
    let p = drag.hold(5., true);
    let insertion = |ui: &UiRuntime| {
        let line = ui.scene().commands.iter().rev().find_map(|c| match c {
            crate::ui::scene::DrawCommand::Line { start, width, .. } if *width == 3. => {
                Some(*start)
            }
            _ => None,
        });
        line.unwrap().y
    };
    drag.frames(40, 16);
    // La case sous le pointeur, amenée par le défilement.
    let row = ((drag.offset() + p.y - scroll_metrics(&drag.ui, 1).viewport.top) / 50.) as u64;
    assert!(row > 12, "{row}");
    let rect = drag
        .ui
        .root()
        .unwrap()
        .find(ElementId(10 + row))
        .unwrap()
        .rect;
    // Le trait est sur un bord de la partie visible de cette case.
    let bottom = rect.bottom.min(scroll_metrics(&drag.ui, 1).viewport.bottom);
    let before = p.y < (rect.top + bottom) / 2.;
    near(insertion(&drag.ui), if before { rect.top } else { bottom });
    drag.ui.event(UiEvent::PointerUp(p));
    let drops = drag.drops.borrow();
    assert_eq!(drops.len(), 1);
    assert_eq!((drops[0].source, drops[0].target), (0, row));
}
/// Zone intérieure et page qui finissent au même bord : la première, en butée, laisse
/// défiler la seconde.
#[test]
fn an_inner_area_at_its_end_hands_the_edge_scroll_to_the_outer_one() {
    let mut ui = view_runtime(|| {
        let inner = Element::scroll(
            3,
            Axis::Vertical,
            Element::column(
                4,
                vec![
                    widgets::button(10, "Ligne", Msg::Click(0))
                        .height(Length::Px(50.))
                        .draggable(DragSource::new(1, 0)),
                    box_node(11, Length::Auto, Length::Px(370.)),
                ],
            ),
        );
        Element::scroll(
            1,
            Axis::Vertical,
            Element::column(
                2,
                vec![
                    inner.height(Length::Px(400.)),
                    box_node(12, Length::Auto, Length::Px(600.)),
                ],
            ),
        )
    });
    let mut measure = Measure::default();
    let mut now = Instant::now() + Duration::from_secs(60);
    let mut frame = |ui: &mut UiRuntime, event| {
        ui.event(event);
        ui.prepare_at(context(), ChromeState::default(), &mut measure, now)
            .unwrap();
        now += Duration::from_millis(16);
        now
    };
    prepare(&mut ui, &mut Measure::default());
    let source = center(&ui, 10);
    let bottom = scroll_metrics(&ui, 1).viewport.bottom;
    frame(&mut ui, UiEvent::PointerDown(source));
    let mut at = frame(
        &mut ui,
        UiEvent::PointerMove(PointF {
            x: source.x,
            y: bottom - 5.,
        }),
    );
    at = frame(&mut ui, UiEvent::Timer(at));
    assert!(scroll_metrics(&ui, 3).offset > 0.);
    assert_eq!(scroll_metrics(&ui, 1).offset, 0.);
    for _ in 0..5 {
        at = frame(&mut ui, UiEvent::Timer(at));
    }
    let inner = scroll_metrics(&ui, 3);
    near(inner.offset, inner.max_offset());
    assert!(scroll_metrics(&ui, 1).offset > 20.);
}
