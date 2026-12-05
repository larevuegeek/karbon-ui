//! Le fil survolé (`wire_hints.rs`), dans la fenêtre simulée : le pointeur sans bouton
//! posé sur un fil qui a un texte le fait écrire dans une bulle, ailleurs la bulle part ;
//! témoins : sans texte donné, la toile ne prend pas les mouvements et se peint comme
//! avant, commande pour commande ; un fil sans texte ne dit rien.
use super::*;
use crate::{
    platform::headless::HeadlessApp,
    ui::{
        editor::testing::{NONE, pointer, window},
        element::{Element, ElementId},
        prelude::{Application, ViewContext},
        runtime::PointerPhase,
        scene::{DrawCommand, PointF},
    },
};

struct Bench {
    graph: Graph,
    state: GraphEditorState,
    updates: usize,
}

impl Application for Bench {
    type Message = GraphMsg;
    fn view(&self, _: &ViewContext) -> Element {
        GraphEditor::new(1, &self.graph, &self.state, |m| m).element()
    }
    fn update(&mut self, message: GraphMsg) -> bool {
        self.updates += 1;
        self.state.update(message, &self.graph).rebuild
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
const OTHER: GraphWire = GraphWire {
    from: PortRef { node: 2, port: 0 },
    to: PortRef { node: 3, port: 0 },
};
const TEXT: &str = "passé 12 fois";

fn bench(hints: Vec<WireHint>) -> HeadlessApp<Bench> {
    let graph = Graph {
        nodes: vec![node(1, 0., 0.), node(2, 400., 0.), node(3, 800., 300.)],
        wires: vec![WIRE, OTHER],
        ..Graph::default()
    };
    let mut state = GraphEditorState::default();
    state.set_wire_hints(hints);
    let mut w = window(
        Bench {
            graph,
            state,
            updates: 0,
        },
        1200.,
        700.,
    );
    w.prepare().unwrap();
    w
}

/// Le milieu du fil `wire`, à l'écran.
fn middle(w: &HeadlessApp<Bench>, wire: GraphWire) -> PointF {
    let graph = &w.app().graph;
    let a = graph.node(wire.from.node).unwrap().port_point(0, true);
    let b = graph.node(wire.to.node).unwrap().port_point(0, false);
    let area = w.bounds(ElementId::named("karbon-graph").item(1)).unwrap();
    let p = w.app().state.view.to_screen(PointF {
        x: (a.x + b.x) / 2.,
        y: (a.y + b.y) / 2.,
    });
    PointF {
        x: area.left + p.x,
        y: area.top + p.y,
    }
}

fn written(w: &HeadlessApp<Bench>, text: &str) -> usize {
    (w.scene().commands.iter())
        .filter(|c| matches!(c, DrawCommand::Text { text: t, .. } if &**t == text))
        .count()
}

#[test]
fn a_wire_tells_its_text_while_the_pointer_rests_on_it() {
    let hint = WireHint {
        wire: WIRE,
        text: TEXT.to_owned(),
    };
    let mut w = bench(vec![hint]);
    assert_eq!(written(&w, TEXT), 0, "rien avant le survol");
    let on_wire = middle(&w, WIRE);
    pointer(&mut w, PointerPhase::Move, None, on_wire, NONE);
    assert_eq!(w.app().state.hovered_wire(), Some(WIRE));
    w.prepare().unwrap();
    assert_eq!(written(&w, TEXT), 1, "la bulle du fil survolé");
    // Ailleurs (sur le fil sans texte), la bulle part.
    let elsewhere = middle(&w, OTHER);
    pointer(&mut w, PointerPhase::Move, None, elsewhere, NONE);
    assert_eq!(w.app().state.hovered_wire(), None);
    w.prepare().unwrap();
    assert_eq!(written(&w, TEXT), 0);
}

#[test]
fn without_hints_the_canvas_takes_no_move_and_paints_as_before() {
    let mut plain = bench(Vec::new());
    let before = plain.scene().commands.len();
    let on_wire = middle(&plain, WIRE);
    pointer(&mut plain, PointerPhase::Move, None, on_wire, NONE);
    assert_eq!(plain.app().updates, 0, "le mouvement n'est pas pris");
    assert_eq!(plain.app().state.hovered_wire(), None);
    plain.prepare().unwrap();
    assert_eq!(plain.scene().commands.len(), before);
    // Avec un texte sur un autre fil seulement, survoler celui-ci ne dit rien.
    let other = WireHint {
        wire: OTHER,
        text: TEXT.to_owned(),
    };
    let mut w = bench(vec![other]);
    pointer(&mut w, PointerPhase::Move, None, on_wire, NONE);
    assert_eq!(w.app().state.hovered_wire(), None);
    w.prepare().unwrap();
    assert_eq!(written(&w, TEXT), 0);
}
