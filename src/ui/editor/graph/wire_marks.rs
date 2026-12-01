//! Ce que l'application montre sur les fils (KUI-040, ajout) : pendant qu'un graphe tourne,
//! la valeur qui y passe écrite au milieu du fil, le fil d'une couleur, et des points qui
//! y courent quand quelque chose vient d'y passer. Sans marque, les fils sont peints comme
//! avant, au pixel près.
use super::{model::GraphWire, state::GraphEditorState};
use crate::ui::theme::Color;

/// What a wire shows besides itself, for a [`GraphEditorState::set_wire_marks`]: the
/// value passing through it, a colour, and dots running along it.
#[derive(Clone, Debug, PartialEq)]
pub struct WireMark {
    /// The wire.
    pub wire: GraphWire,
    /// A short text written at its middle (« 3,2 », « ✓ 12 fois »), if any.
    pub label: Option<String>,
    /// Its colour, drawn wider over it, if any.
    pub color: Option<Color>,
    /// Dots running along it, from its output to its input, at this phase (from 0 to 1:
    /// the application moves it on from frame to frame), if any.
    pub flow: Option<f32>,
}

impl GraphEditorState {
    /// What the wires show besides themselves; a wire without a mark is drawn as before.
    pub fn set_wire_marks(&mut self, marks: Vec<WireMark>) {
        self.wire_marks = marks;
    }

    /// The marks given by [`GraphEditorState::set_wire_marks`].
    pub fn wire_marks(&self) -> &[WireMark] {
        &self.wire_marks
    }
}
