//! Ce qu'un nœud montre sous ses ports (KUI-040, ajout) : l'image de son résultat (un
//! relief ombré, une matière), des champs qu'on règle dans le nœud, une marque de groupe ;
//! le chemin des groupes ouverts en haut de la toile ; et les gestes de plus que
//! l'application demande (`GraphEditorState::set_extended_gestures`) : couper des fils
//! d'un trait (Ctrl et glisser dans le vide), poser un nœud sur un fil pour l'insérer,
//! glisser un champ. Sans visage, sans chemin et sans gestes de plus, la toile est celle
//! d'avant, au pixel près.
use super::{
    model::{FOOT, GraphNode, GraphWire, ROW},
    state::GraphEditorState,
};
use crate::ui::{
    editor::FieldChange,
    scene::{Image, PointF, RectF},
};
use std::sync::Arc;

/// A field shown in a node: a setting set without leaving the canvas. Dragged sideways
/// when it has a number, typed after a double click.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeField {
    /// Its name, on the left.
    pub label: String,
    /// Its value as written, on the right.
    pub text: String,
    /// Its value as a number, if it can be dragged.
    pub value: Option<f64>,
    /// How much a pixel of drag changes it.
    pub step: f64,
}

/// What a node shows under its ports, for a [`GraphEditorState::set_faces`]: the
/// picture of its result, its fields, and whether it holds a group (drawn as a stack).
#[derive(Clone, Default)]
pub struct NodeFace {
    /// The node.
    pub node: u64,
    /// The picture of its result (a shaded relief, a material), drawn the width of the
    /// node, if any.
    pub picture: Option<Arc<Image>>,
    /// Its fields, under the picture.
    pub fields: Vec<NodeField>,
    /// It holds a group: drawn as a stack of two nodes; a double click opens it.
    pub group: bool,
}

impl PartialEq for NodeFace {
    fn eq(&self, other: &Self) -> bool {
        let same_picture = match (&self.picture, &other.picture) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        self.node == other.node
            && same_picture
            && self.fields == other.fields
            && self.group == other.group
    }
}

impl std::fmt::Debug for NodeFace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // L'image par son adresse : une autre image change la clé de peinture.
        let picture = self
            .picture
            .as_ref()
            .map(|p| (Arc::as_ptr(p) as usize, p.width));
        f.debug_struct("NodeFace")
            .field("node", &self.node)
            .field("picture", &picture)
            .field("fields", &self.fields)
            .field("group", &self.group)
            .finish()
    }
}

/// A gesture of the extended set ([`GraphEditorState::set_extended_gestures`]), taken
/// after [`GraphEditorState::update`] by [`GraphEditorState::take_gesture`]. The editor
/// never changes the graph itself: the application applies it (one step of history).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum GraphGesture {
    /// Control held and a drag across the plane: cut these wires.
    Cut(Vec<GraphWire>),
    /// The node `node` dragged alone and dropped on `wire` (not one of its own): put it
    /// on the wire. The `Move` of the drag comes first, as usual.
    Insert {
        /// The node dropped.
        node: u64,
        /// The wire under the pointer.
        wire: GraphWire,
    },
    /// The field `field` of `node` dragged sideways: `Preview` during the drag, one
    /// `Commit` at its end, `Cancel` with Escape.
    Field {
        /// The node.
        node: u64,
        /// The rank of the field in its face.
        field: usize,
        /// The value it takes.
        value: f64,
        /// Preview, commit or cancel.
        change: FieldChange,
    },
    /// A double click on the field `field` of `node`: type its value.
    TypeField {
        /// The node.
        node: u64,
        /// The rank of the field.
        field: usize,
    },
    /// A click on the path of the groups opened ([`GraphEditorState::set_path`]): go
    /// back to the depth `0` (0: the graph itself).
    Leave(usize),
    /// A new wire drawn from `port` (an output when `output`) and let go on nothing, at
    /// `at` on the plane: the application offers the nodes that take it, put there and
    /// already wired.
    DropWire {
        /// The port the wire was drawn from.
        port: super::model::PortRef,
        /// Whether that port is an output.
        output: bool,
        /// Where it was let go, on the plane.
        at: PointF,
    },
}

/// Écart entre les ports et l'image, marge de l'image au bord du nœud.
pub(super) const PICTURE_GAP: f32 = 4.;
pub(super) const PICTURE_MARGIN: f32 = 8.;

impl GraphEditorState {
    /// What the nodes show under their ports: the picture of their result, their
    /// fields, the mark of a group. A node without a face is drawn as before.
    pub fn set_faces(&mut self, faces: Vec<NodeFace>) {
        self.faces = faces;
    }

    /// The faces given by [`GraphEditorState::set_faces`].
    pub fn faces(&self) -> &[NodeFace] {
        &self.faces
    }

    /// The path of the groups opened, from the graph itself (« Relief », « crêtes »),
    /// written at the top of the canvas; a click on a part gives
    /// [`GraphGesture::Leave`]. Empty or a single part: nothing is written.
    pub fn set_path(&mut self, path: Vec<String>) {
        self.path = path;
    }

    /// Turns on the gestures of [`GraphGesture`] (off by default: Control and a drag in
    /// the plane then chooses with a rectangle, as before).
    pub fn set_extended_gestures(&mut self, on: bool) {
        self.extended = on;
    }

    /// The gesture of the extended set the last update made, if any.
    pub fn take_gesture(&mut self) -> Option<GraphGesture> {
        self.gesture.take()
    }

    /// Le visage du nœud `id`.
    pub(super) fn face(&self, id: u64) -> Option<&NodeFace> {
        self.faces.iter().find(|f| f.node == id)
    }

    /// Le rectangle du nœud, son visage compris.
    pub(super) fn extent(&self, node: &GraphNode) -> RectF {
        let r = node.rect();
        match self.face(node.id) {
            Some(face) => RectF {
                bottom: r.bottom + face_height(node, face),
                ..r
            },
            None => r,
        }
    }

    /// Le champ du nœud sous le point `world` du plan.
    pub(super) fn field_at(&self, node: &GraphNode, world: PointF) -> Option<usize> {
        let face = self.face(node.id)?;
        let r = node.rect();
        if world.x < r.left || world.x > r.right {
            return None;
        }
        let top = r.bottom - FOOT + picture_height(node, face);
        let rank = ((world.y - top) / ROW).floor();
        (rank >= 0. && (rank as usize) < face.fields.len()).then_some(rank as usize)
    }
}

/// La hauteur de l'image d'un visage dans le nœud (largeur du nœud moins ses marges,
/// dans les proportions de l'image), et son écart aux ports.
pub(super) fn picture_height(node: &GraphNode, face: &NodeFace) -> f32 {
    let Some(picture) = &face.picture else {
        return 0.;
    };
    let r = node.rect();
    let width = (r.right - r.left - 2. * PICTURE_MARGIN).max(0.);
    let ratio = picture.height as f32 / picture.width.max(1) as f32;
    PICTURE_GAP + width * ratio
}

/// Ce que le visage ajoute sous les ports : l'image et les champs.
pub(super) fn face_height(node: &GraphNode, face: &NodeFace) -> f32 {
    picture_height(node, face) + face.fields.len() as f32 * ROW
}

/// Le rectangle (plan) de l'image d'un visage.
pub(super) fn picture_rect(node: &GraphNode, face: &NodeFace) -> RectF {
    let r = node.rect();
    let top = r.bottom - FOOT + PICTURE_GAP;
    let height = picture_height(node, face) - PICTURE_GAP;
    RectF::new(
        r.left + PICTURE_MARGIN,
        top,
        (r.right - r.left - 2. * PICTURE_MARGIN).max(0.),
        height.max(0.),
    )
}
