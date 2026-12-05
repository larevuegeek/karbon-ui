//! Présentation d'une fenêtre : état de dessin (renderer, runtime UI, surface),
//! préparation de l'image et choix du renderer. La peinture est dans `paint`, les
//! requêtes du reste du backend au runtime dans `runtime`.
//!
//! Le backend reçoit une application ; il ne connaît aucune galerie ni page métier.
pub(crate) mod composition;
mod drawing;
pub(crate) mod paint;
mod recorder;
pub(crate) mod runtime;
pub(super) mod surface;
#[cfg(feature = "shared-surface")]
pub(crate) mod surface_visual;
// Sans l'option `shared-surface`, aucune fenêtre ne montre de surface partagée : les mêmes
// appels de la peinture ne font rien.
#[cfg(not(feature = "shared-surface"))]
#[path = "surface_visual_off.rs"]
pub(crate) mod surface_visual;
pub(crate) use drawing::*;
