//! Contenu du menu de l'icône, sans D-Bus : numéro et propriétés de chaque ligne.
//! Compilé aussi pour les tests des autres systèmes (`platform/mod.rs`).
mod lines;

pub(super) use lines::{Value, clicked, numbers, properties};

#[cfg(test)]
mod tests;
