//! Ce qu'un fil dit quand le pointeur le survole (KUI-040, ajout) : pendant qu'un graphe
//! tourne, l'application donne un texte par fil (la valeur qui y passe, d'où elle vient) ;
//! la toile suit alors le pointeur sans bouton enfoncé et écrit le texte du fil survolé
//! dans une bulle près du pointeur. Sans texte donné, la toile ne prend pas les
//! mouvements du pointeur et se peint comme avant, au pixel près.
use super::{
    hit::{Hit, hit},
    model::{Graph, GraphWire},
    state::{GraphEditorState, GraphReply},
};
use crate::ui::{
    runtime::{PointerEvent, PointerPhase},
    scene::PointF,
};

/// What a wire tells when the pointer rests on it, for a
/// [`GraphEditorState::set_wire_hints`]: a text, on one line or several (`\n`).
#[derive(Clone, Debug, PartialEq)]
pub struct WireHint {
    /// The wire.
    pub wire: GraphWire,
    /// What it tells (« 3,2 », « passé 12 fois, la dernière il y a 0,4 s »).
    pub text: String,
}

impl GraphEditorState {
    /// What the wires tell when the pointer rests on them. While some are given, the
    /// canvas follows the pointer with no button held and writes the text of the wire
    /// under it in a bubble; with none, it is the canvas of before.
    pub fn set_wire_hints(&mut self, hints: Vec<WireHint>) {
        if let Some((wire, _)) = self.hover
            && !hints.iter().any(|h| h.wire == wire)
        {
            self.hover = None;
        }
        self.wire_hints = hints;
    }

    /// The texts given by [`GraphEditorState::set_wire_hints`].
    pub fn wire_hints(&self) -> &[WireHint] {
        &self.wire_hints
    }

    /// The wire with a text under the pointer, if any.
    pub fn hovered_wire(&self) -> Option<GraphWire> {
        self.hover.map(|(wire, _)| wire)
    }

    /// Le texte du fil survolé et où le pointeur l'a pris (écran).
    pub(super) fn hovered_hint(&self) -> Option<(&str, PointF)> {
        let (wire, at) = self.hover?;
        let hint = self.wire_hints.iter().find(|h| h.wire == wire)?;
        Some((hint.text.as_str(), at))
    }
}

/// Ce que la toile prend du pointeur : ce qu'elle prenait avant (`view::wanted`), et,
/// quand des fils ont un texte (`hinted`), les mouvements sans bouton.
pub(super) fn takes(event: PointerEvent, dragging: bool, hinted: bool) -> bool {
    let follows = hinted && event.phase == PointerPhase::Move && event.button.is_none();
    super::view::wanted(event, dragging) || follows
}

/// Un mouvement sans geste en cours, des fils ayant un texte : le fil survolé (un nœud ou
/// un port devant lui le cache). Rien hors de ce cas : le mouvement suit son cours.
pub(super) fn hovered(
    state: &mut GraphEditorState,
    at: PointF,
    graph: &Graph,
) -> Option<GraphReply> {
    if state.drag.is_some() || state.wire_hints.is_empty() {
        return None;
    }
    let under = match hit(state, graph, at) {
        Hit::Wire(wire) if state.wire_hints.iter().any(|h| h.wire == wire) => Some(wire),
        _ => None,
    };
    let before = state.hovered_wire();
    state.hover = under.map(|wire| (wire, at));
    Some(GraphReply {
        event: None,
        rebuild: before != under || under.is_some(),
    })
}
