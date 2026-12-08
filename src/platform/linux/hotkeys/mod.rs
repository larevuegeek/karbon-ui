//! Raccourcis globaux sous Linux : saisie des touches sur la fenêtre racine sous X11
//! (`x11.rs`), portail `GlobalShortcuts` sous Wayland (`portal/global_shortcuts.rs`), où
//! aucun client ne peut saisir le clavier des autres. Le choix est fait dans `service.rs`.
mod service;
mod x11;

pub(crate) use service::*;
