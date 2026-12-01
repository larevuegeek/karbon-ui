//! Les gestes de plus d'une toile de graphe (`GraphEditorState::set_extended_gestures`) :
//! Ctrl et glisser dans le vide trace un trait qui coupe les fils qu'il croise ; un nœud
//! glissé seul et lâché sur un fil s'y insère ; un champ d'un nœud se glisse de côté, et
//! se tape après un double clic ; un clic sur le chemin des groupes revient en arrière.
use super::{
    faces::GraphGesture,
    gestures::choose,
    hit::{Hit, port_at, wire_at},
    model::{Graph, GraphWire, PortRef},
    plane::wire_points,
    state::{Drag, GraphEditorState, GraphReply, reply},
};
use crate::ui::{editor::FieldChange, runtime::PointerEvent, scene::PointF};

/// Un appui du bouton principal, pris par un geste de plus ; `None` : le geste
/// ordinaire.
pub(super) fn press(
    state: &mut GraphEditorState,
    event: PointerEvent,
    at: PointF,
    found: Hit,
) -> Option<GraphReply> {
    match found {
        Hit::Nothing if event.control => {
            state.drag = Some(Drag::Cut { from: at, to: at });
            Some(reply(None))
        }
        Hit::Crumb(depth) => {
            state.gesture = Some(GraphGesture::Leave(depth));
            Some(reply(None))
        }
        Hit::Field { node, field } if event.clicks >= 2 => {
            state.gesture = Some(GraphGesture::TypeField { node, field });
            Some(reply(None))
        }
        Hit::Field { node, field } => {
            let value = state.face(node)?.fields.get(field)?;
            let (start, step) = (value.value?, value.step);
            state.wire = None;
            choose(&mut state.selection, node, false);
            state.drag = Some(Drag::Field {
                node,
                field,
                start,
                value: start,
                step,
                x: at.x,
                moved: false,
            });
            Some(reply(None))
        }
        _ => None,
    }
}

/// Un mouvement pendant un geste de plus ; `None` : pas le sien.
pub(super) fn moved(state: &mut GraphEditorState, at: PointF) -> Option<GraphReply> {
    match &mut state.drag {
        Some(Drag::Cut { to, .. }) => {
            *to = at;
            Some(reply(None))
        }
        Some(Drag::Field {
            node,
            field,
            start,
            value,
            step,
            x,
            moved,
        }) => {
            *moved = true;
            *value = *start + f64::from(at.x - *x) * *step;
            state.gesture = Some(GraphGesture::Field {
                node: *node,
                field: *field,
                value: *value,
                change: FieldChange::Preview,
            });
            Some(reply(None))
        }
        _ => None,
    }
}

/// La fin d'un trait de coupe ou du glissé d'un champ.
pub(super) fn released(state: &mut GraphEditorState, drag: Drag, graph: &Graph) {
    match drag {
        Drag::Cut { from, to } => {
            let cut = crossed(state, graph, (from, to));
            if !cut.is_empty() {
                state.gesture = Some(GraphGesture::Cut(cut));
            }
        }
        Drag::Field {
            node,
            field,
            value,
            moved: true,
            ..
        } => {
            state.gesture = Some(GraphGesture::Field {
                node,
                field,
                value,
                change: FieldChange::Commit,
            });
        }
        _ => {}
    }
}

/// Un nœud glissé seul, lâché en `at` : sur un fil qui n'est pas le sien, il s'y insère.
pub(super) fn dropped(state: &mut GraphEditorState, nodes: &[u64], at: PointF, graph: &Graph) {
    let [node] = nodes else {
        return;
    };
    let others = Graph {
        wires: (graph.wires.iter())
            .filter(|w| w.from.node != *node && w.to.node != *node)
            .copied()
            .collect(),
        ..graph.clone()
    };
    if let Some(wire) = wire_at(&others, &state.view, at) {
        state.gesture = Some(GraphGesture::Insert { node: *node, wire });
    }
}

/// Les fils que croise le trait `from`–`to` (écran).
fn crossed(
    state: &GraphEditorState,
    graph: &Graph,
    (from, to): (PointF, PointF),
) -> Vec<GraphWire> {
    (graph.wires.iter())
        .filter(|wire| {
            let Some((a, b)) = graph.wire_ends(wire) else {
                return false;
            };
            let points = wire_points(state.view.to_screen(a), state.view.to_screen(b));
            points
                .windows(2)
                .any(|s| segments_cross((from, to), (s[0], s[1])))
        })
        .copied()
        .collect()
}

/// Les segments `a` et `b` se croisent-ils ?
fn segments_cross(a: (PointF, PointF), b: (PointF, PointF)) -> bool {
    let side =
        |p: PointF, q: PointF, r: PointF| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let (d1, d2) = (side(b.0, b.1, a.0), side(b.0, b.1, a.1));
    let (d3, d4) = (side(a.0, a.1, b.0), side(a.0, a.1, b.1));
    d1 * d2 < 0. && d3 * d4 < 0.
}

/// Un fil neuf tiré de `anchor` lâché en `at` (écran) loin de tout port : le geste
/// [`GraphGesture::DropWire`], au point du plan.
pub(super) fn wire_in_void(
    state: &mut GraphEditorState,
    (anchor, output): (PortRef, bool),
    at: PointF,
    graph: &Graph,
) {
    let on_port = port_at(graph, &state.view, at).is_some();
    let on_node = graph.nodes.iter().any(|n| {
        let r = state.extent(n);
        let world = state.view.to_world(at);
        world.x >= r.left && world.x <= r.right && world.y >= r.top && world.y <= r.bottom
    });
    if !on_port && !on_node {
        state.gesture = Some(GraphGesture::DropWire {
            port: anchor,
            output,
            at: state.view.to_world(at),
        });
    }
}
