//! Les ajouts de la toile pour le débogage en direct et la pose d'un nœud déjà branché,
//! dans la fenêtre simulée : un fil neuf lâché dans le vide donne `DropWire` (pas lâché
//! sur un nœud, pas sans les gestes de plus) ; les marques des fils sont peintes (la
//! valeur, la couleur, les points qui courent) et, sans marque, la toile est peinte comme
//! avant, commande pour commande.
use super::*;
use crate::{
    platform::headless::HeadlessApp,
    ui::{
        editor::testing::{Mods, NONE, pointer, window},
        element::{Element, ElementId},
        prelude::{Application, ViewContext},
        runtime::{PointerButton, PointerPhase},
        scene::{DrawCommand, PointF},
        theme::Color,
    },
};

struct Bench {
    graph: Graph,
    state: GraphEditorState,
    gestures: Vec<GraphGesture>,
    events: Vec<GraphEvent>,
}

impl Application for Bench {
    type Message = GraphMsg;
    fn view(&self, _: &ViewContext) -> Element {
        GraphEditor::new(1, &self.graph, &self.state, |m| m).element()
    }
    fn update(&mut self, message: GraphMsg) -> bool {
        let reply = self.state.update(message, &self.graph);
        self.events.extend(reply.event);
        self.gestures.extend(self.state.take_gesture());
        reply.rebuild
    }
}

fn node(id: u64, x: f32, y: f32) -> GraphNode {
    let mut node = GraphNode::new(id, format!("Nœud {id}"), PointF { x, y });
    node.inputs = vec![GraphPort::new("a", 1)];
    node.outputs = vec![GraphPort::new("", 1)];
    node
}

const WIRE: GraphWire = GraphWire {
    from: PortRef { node: 1, port: 0 },
    to: PortRef { node: 2, port: 0 },
};

fn bench(extended: bool, marks: Vec<WireMark>) -> HeadlessApp<Bench> {
    let graph = Graph {
        nodes: vec![node(1, 0., 0.), node(2, 400., 0.), node(3, 150., 250.)],
        wires: vec![WIRE],
        ..Graph::default()
    };
    let mut state = GraphEditorState::default();
    state.set_extended_gestures(extended);
    state.set_wire_marks(marks);
    let app = Bench {
        graph,
        state,
        gestures: Vec::new(),
        events: Vec::new(),
    };
    let mut w = window(app, 900., 600.);
    w.prepare().unwrap();
    w
}

fn screen(w: &HeadlessApp<Bench>, world: PointF) -> PointF {
    let area = w.bounds(ElementId::named("karbon-graph").item(1)).unwrap();
    let p = w.app().state.view.to_screen(world);
    PointF {
        x: area.left + p.x,
        y: area.top + p.y,
    }
}

fn drag(w: &mut HeadlessApp<Bench>, from: PointF, to: PointF, mods: Mods) {
    let left = Some(PointerButton::Primary);
    pointer(w, PointerPhase::Down, left, from, mods);
    pointer(w, PointerPhase::Move, None, to, mods);
    pointer(w, PointerPhase::Up, left, to, mods);
}

/// Le fil tiré de la sortie du nœud 3 jusqu'à `to` (plan).
fn draw_from_three(w: &mut HeadlessApp<Bench>, to: PointF) {
    let out = w.app().graph.node(3).unwrap().port_point(0, true);
    let (from, to) = (screen(w, out), screen(w, to));
    drag(w, from, to, NONE);
}

#[test]
fn a_new_wire_let_go_on_nothing_asks_for_a_node_there() {
    let far = PointF { x: 600., y: 330. };
    let mut w = bench(true, Vec::new());
    draw_from_three(&mut w, far);
    let Some(GraphGesture::DropWire { port, output, at }) = w.app().gestures.last().cloned() else {
        panic!("{:?}", w.app().gestures);
    };
    assert_eq!((port, output), (PortRef { node: 3, port: 0 }, true));
    assert!(
        (at.x - far.x).abs() < 1. && (at.y - far.y).abs() < 1.,
        "{at:?}"
    );
    assert!(w.app().events.is_empty(), "rien n'est branché");
    // Témoins : lâché sur un nœud, rien ; sans les gestes de plus, rien non plus.
    let mut on_node = bench(true, Vec::new());
    draw_from_three(&mut on_node, PointF { x: 60., y: 10. });
    assert!(on_node.app().gestures.is_empty());
    let mut plain = bench(false, Vec::new());
    draw_from_three(&mut plain, far);
    assert!(plain.app().gestures.is_empty());
}

#[test]
fn wire_marks_are_painted_and_without_them_nothing_changes() {
    let red = Color::rgb(220, 40, 40);
    let mark = WireMark {
        wire: WIRE,
        label: Some("3,2".into()),
        color: Some(red),
        flow: Some(0.25),
    };
    let marked = bench(false, vec![mark.clone()]);
    let texts = (marked.scene().commands.iter())
        .filter(|c| matches!(c, DrawCommand::Text { text, .. } if &**text == "3,2"))
        .count();
    assert_eq!(texts, 1, "la valeur écrite sur le fil");
    let plain = bench(false, Vec::new());
    let extra = marked.scene().commands.len() - plain.scene().commands.len();
    assert!(
        extra > 6,
        "le fil repassé, les points, la pastille : {extra}"
    );
    // La phase fait courir les points : une autre phase, une autre image.
    let later = bench(
        false,
        vec![WireMark {
            flow: Some(0.75),
            ..mark
        }],
    );
    let dots = |w: &HeadlessApp<Bench>| {
        let commands = &w.scene().commands;
        let first = commands.iter().position(|c| is_red_fill(c, red));
        first.map(|k| format!("{:?}", fill_rect(&commands[k])))
    };
    assert_ne!(dots(&later), dots(&marked));
    // Sans marque, aucune commande de plus : la pastille, la couleur, les points partent.
    let red_strokes = |w: &HeadlessApp<Bench>| {
        (w.scene().commands.iter())
            .filter(|c| matches!(c, DrawCommand::Line { color, .. } if *color == red))
            .count()
    };
    assert!(red_strokes(&marked) > 0);
    assert_eq!(red_strokes(&plain), 0);
}

fn is_red_fill(command: &DrawCommand, red: Color) -> bool {
    fill_rect(command).is_some()
        && matches!(command, DrawCommand::Fill { color, .. } if *color == red)
}

fn fill_rect(command: &DrawCommand) -> Option<crate::ui::scene::RectF> {
    match command {
        DrawCommand::Fill { rect, .. } => Some(*rect),
        _ => None,
    }
}
