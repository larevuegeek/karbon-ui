//! La couche des surfaces partagées sans l'option `shared-surface` : aucune surface
//! n'existe, aucune fenêtre n'en montre. Mêmes appels que `surface_visual.rs`, qui ne
//! font rien, comme ceux-ci quand aucune surface n'a été créée.
use super::super::ffi::Hwnd;

/// Le dessin de l'interface d'une fenêtre dans sa chaîne d'échange : rien à trouer.
pub(super) struct Painting;

impl Painting {
    pub(super) fn begin(_window: Hwnd) -> Self {
        Self
    }

    /// Jamais de surface : la fenêtre n'a pas à se repeindre avec l'alpha.
    pub(super) fn finish(self) -> crate::Result<bool> {
        Ok(false)
    }
}

/// Aucune fenêtre ne montre de surface partagée.
pub(in crate::platform::windows) fn shown_in(_window: Hwnd) -> bool {
    false
}

/// Rien à défaire à la fermeture.
pub(in crate::platform::windows) fn close(_window: Hwnd) {}

/// Aucune chaîne d'échange à rattacher.
pub(super) fn refresh(_window: Hwnd) {}
