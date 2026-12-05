//! Toile de graphe de nœuds (KUI-040) : nœuds aux ports typés, fils d'une sortie à une
//! entrée selon les règles de l'application, commentaires qui emportent leurs nœuds,
//! choix au rectangle, copier, coller, dupliquer, menu du clic droit pour créer, mini-carte,
//! un pas d'historique par geste. Le sens des nœuds reste à l'application. En ajout :
//! l'image du résultat et des champs dans les nœuds, le chemin des groupes ouverts, et
//! des gestes de plus (couper d'un trait, insérer sur un fil, glisser un champ), à la
//! demande (`faces.rs`) ; des marques sur les fils (`wire_marks.rs`) et le texte du fil
//! survolé (`wire_hints.rs`).
mod crumbs;
mod extra_gestures;
mod faces;
#[cfg(test)]
mod faces_tests;
mod gestures;
mod hit;
mod model;
mod plane;
mod state;
#[cfg(test)]
mod tests;
mod view;
mod wire_hints;
#[cfg(test)]
mod wire_hints_tests;
mod wire_marks;
#[cfg(test)]
mod wire_marks_tests;

pub use faces::{GraphGesture, NodeFace, NodeField};
pub use model::{Graph, GraphComment, GraphNode, GraphPort, GraphWire, NODE_WIDTH, PortRef};
pub use plane::GraphView;
pub use state::{GraphEditorState, GraphEvent, GraphMsg, GraphReply};
pub use view::GraphEditor;
pub use wire_hints::WireHint;
pub use wire_marks::WireMark;
