//! Les ajouts à la toile de graphe, dans la fenêtre simulée : l'image du résultat et les
//! champs dans un nœud (peints, visés), un champ glissé (des `Preview`, un `Commit`), un
//! double clic qui le fait taper, le trait de coupe, un nœud lâché sur un fil, le chemin
//! des groupes ; et sans eux, rien ne change (aucune image, la taille d'avant, Ctrl et
//! glisser choisit toujours au rectangle).
use super::*;
use crate::{
    platform::headless::HeadlessApp,
    ui::{
        editor::{
            FieldChange,
            testing::{CONTROL, Mods, NONE, click, pointer, window},
        },
        element::{Element, ElementId},
        prelude::{Application, ViewContext},
        runtime::{PointerButton, PointerPhase},
        scene::{DrawCommand, Image, PointF},
    },
};
use std::sync::Arc;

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

fn two_wired() -> Graph {
    let wire = GraphWire {
        from: PortRef { node: 1, port: 0 },
        to: PortRef { node: 2, port: 0 },
    };
    Graph {
        nodes: vec![node(1, 0., 0.), node(2, 400., 0.), node(3, 150., 250.)],
        wires: vec![wire],
        ..Graph::default()
    }
}

fn picture() -> Arc<Image> {
    Arc::new(Image::new(4, 4, vec![255; 64]).unwrap())
}

fn face(node: u64) -> NodeFace {
    NodeFace {
        node,
        picture: Some(picture()),
        fields: vec![NodeField {
            label: "hauteur".into(),
            text: "10".into(),
            value: Some(10.),
            step: 0.5,
        }],
        group: node == 2,
    }
}

fn bench(graph: Graph, extended: bool, faces: bool) -> HeadlessApp<Bench> {
    let mut state = GraphEditorState::default();
    state.set_extended_gestures(extended);
    if faces {
        state.set_faces(graph.nodes.iter().map(|n| face(n.id)).collect());
    }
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

/// Le milieu du champ 0 du nœud `id`.
fn field_point(w: &HeadlessApp<Bench>, id: u64) -> PointF {
    let node = w.app().graph.node(id).unwrap();
    let face = w.app().state.face(id).unwrap();
    let top = node.rect().bottom - model::FOOT + faces::picture_height(node, face);
    screen(
        w,
        PointF {
            x: node.rect().left + 80.,
            y: top + model::ROW / 2.,
        },
    )
}

fn drag(w: &mut HeadlessApp<Bench>, from: PointF, to: PointF, mods: Mods) {
    let left = Some(PointerButton::Primary);
    pointer(w, PointerPhase::Down, left, from, mods);
    let middle = PointF {
        x: (from.x + to.x) / 2.,
        y: (from.y + to.y) / 2.,
    };
    pointer(w, PointerPhase::Move, None, middle, mods);
    pointer(w, PointerPhase::Move, None, to, mods);
    pointer(w, PointerPhase::Up, left, to, mods);
}

#[test]
fn a_node_shows_its_picture_and_its_fields_under_its_ports() {
    let w = bench(two_wired(), false, true);
    let images = (w.scene().commands.iter())
        .filter(|c| matches!(c, DrawCommand::Image { .. }))
        .count();
    assert_eq!(images, 3, "une image par nœud");
    let node = w.app().graph.node(1).unwrap();
    let extent = w.app().state.extent(node);
    assert!(
        extent.bottom > node.rect().bottom + 100.,
        "le nœud grandit de son image"
    );
    // Témoin : sans visages, aucune image, et le nœud garde sa taille.
    let plain = bench(two_wired(), false, false);
    let any_image = (plain.scene().commands.iter()).any(|c| matches!(c, DrawCommand::Image { .. }));
    assert!(!any_image);
    let node = plain.app().graph.node(1).unwrap();
    assert_eq!(plain.app().state.extent(node), node.rect());
}

#[test]
fn a_field_dragged_gives_previews_then_one_commit_and_a_double_click_types_it() {
    let mut w = bench(two_wired(), true, true);
    let from = field_point(&w, 1);
    let to = PointF {
        x: from.x + 40.,
        y: from.y,
    };
    drag(&mut w, from, to, NONE);
    let fields: Vec<(f64, FieldChange)> = (w.app().gestures.iter())
        .filter_map(|g| match g {
            GraphGesture::Field { value, change, .. } => Some((*value, *change)),
            _ => None,
        })
        .collect();
    assert_eq!(
        fields.last(),
        Some(&(30., FieldChange::Commit)),
        "{fields:?}"
    );
    let commits = fields.iter().filter(|f| f.1 == FieldChange::Commit).count();
    assert_eq!(commits, 1);
    assert!(w.app().events.is_empty(), "le nœud n'a pas bougé");
    click(&mut w, from, NONE);
    click(&mut w, from, NONE);
    assert_eq!(
        w.app().gestures.last(),
        Some(&GraphGesture::TypeField { node: 1, field: 0 })
    );
}

#[test]
fn control_and_a_drag_cut_the_wires_it_crosses_only_when_asked() {
    let cross = |w: &HeadlessApp<Bench>| {
        let a = w.app().graph.node(1).unwrap().port_point(0, true);
        let x = a.x + 100.;
        (
            screen(w, PointF { x, y: a.y - 60. }),
            screen(w, PointF { x, y: a.y + 60. }),
        )
    };
    let mut w = bench(two_wired(), true, false);
    let (from, to) = cross(&w);
    drag(&mut w, from, to, CONTROL);
    let wire = w.app().graph.wires[0];
    assert_eq!(w.app().gestures, [GraphGesture::Cut(vec![wire])]);
    // Témoin : sans les gestes de plus, Ctrl et glisser choisit au rectangle.
    let mut plain = bench(two_wired(), false, false);
    let (from, to) = cross(&plain);
    drag(&mut plain, from, to, CONTROL);
    assert!(plain.app().gestures.is_empty());
}

#[test]
fn a_node_dropped_on_a_wire_is_put_on_it_and_the_path_takes_back() {
    let mut w = bench(two_wired(), true, false);
    let node = w.app().graph.node(3).unwrap().rect();
    let grab = screen(
        &w,
        PointF {
            x: node.left + 40.,
            y: node.top + 10.,
        },
    );
    let a = w.app().graph.node(1).unwrap().port_point(0, true);
    let b = w.app().graph.node(2).unwrap().port_point(0, false);
    let on_wire = screen(
        &w,
        PointF {
            x: (a.x + b.x) / 2.,
            y: a.y,
        },
    );
    drag(&mut w, grab, on_wire, NONE);
    let wire = w.app().graph.wires[0];
    assert_eq!(w.app().gestures, [GraphGesture::Insert { node: 3, wire }]);
    let committed = matches!(
        w.app().events.last(),
        Some(GraphEvent::Move {
            change: FieldChange::Commit,
            ..
        })
    );
    assert!(committed, "le glissé reste un déplacement");
    // Le chemin des groupes : un clic sur sa première part revient au graphe.
    w.update_app(|app| app.state.set_path(vec!["Relief".into(), "crêtes".into()]))
        .unwrap();
    w.prepare().unwrap();
    let area = w.bounds(ElementId::named("karbon-graph").item(1)).unwrap();
    let first = crumbs::crumb_rects(&w.app().state.path)[0];
    let at = PointF {
        x: area.left + first.left + 6.,
        y: area.top + first.top + 6.,
    };
    click(&mut w, at, NONE);
    assert_eq!(w.app().gestures.last(), Some(&GraphGesture::Leave(0)));
}

/// 200 nœuds, chacun son image (80 × 80) et cinq champs, 300 fils, tout montré : une
/// image (construction de la vue et peinture) tient dans la cadence de l'écran.
#[test]
fn two_hundred_nodes_with_their_pictures_and_fields_paint_at_the_rate_of_the_screen() {
    let mut graph = Graph::default();
    for i in 0..200u64 {
        let (x, y) = ((i % 20) as f32 * 220., (i / 20) as f32 * 340.);
        graph.nodes.push(node(i, x, y));
    }
    for i in 0..300u64 {
        let from = i % 200;
        let to = (from + 1 + i % 5) % 200;
        graph.wires.push(GraphWire {
            from: PortRef {
                node: from,
                port: 0,
            },
            to: PortRef { node: to, port: 0 },
        });
    }
    let shared = Arc::new(Image::new(80, 80, vec![255; 80 * 80 * 4]).unwrap());
    let faces = (graph.nodes.iter())
        .map(|n| NodeFace {
            node: n.id,
            picture: Some(shared.clone()),
            fields: (0..5)
                .map(|k| NodeField {
                    label: format!("réglage {k}"),
                    text: "1,5".into(),
                    value: Some(1.5),
                    step: 0.01,
                })
                .collect(),
            group: false,
        })
        .collect();
    let mut w = bench(graph, true, false);
    w.update_app(|app| {
        app.state.set_faces(faces);
        let graph = app.graph.clone();
        app.state.frame_all(&graph, Some((900., 600.)));
    })
    .unwrap();
    let started = std::time::Instant::now();
    for step in 0..10 {
        w.update_app(|app| app.state.view.pan((step as f32, 0.)))
            .unwrap();
    }
    let each = started.elapsed().as_secs_f64() * 100.;
    eprintln!("200 nœuds avec image et champs, 300 fils, tout montré : {each:.2} ms par image");
    // De près (zoom 1) : les textes et les champs sont peints aussi.
    w.update_app(|app| app.state.view.zoom = 1.).unwrap();
    let started = std::time::Instant::now();
    for step in 0..10 {
        w.update_app(|app| app.state.view.pan((step as f32, 0.)))
            .unwrap();
    }
    let near = started.elapsed().as_secs_f64() * 100.;
    eprintln!("200 nœuds avec image et champs, de près : {near:.2} ms par image");
    let budget = if cfg!(debug_assertions) { 200. } else { 16. };
    assert!(each < budget && near < budget, "{each} ms, {near} ms");
}
