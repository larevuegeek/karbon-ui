//! Le chemin des groupes ouverts, en haut à gauche de la toile (« Relief › crêtes ») :
//! une pastille par part, la dernière (le groupe ouvert) en accent ; un clic sur une part
//! revient à elle. Rien n'est écrit sous deux parts.
use crate::ui::scene::{PointF, RectF};

/// Marge au bord de la toile, hauteur d'une pastille, écart entre deux, largeur d'une
/// lettre (une estimation : la place se calcule sans mesurer le texte, la même pour la
/// peinture et la visée).
const MARGIN: f32 = 8.;
const HEIGHT: f32 = 22.;
const GAP: f32 = 14.;
const LETTER: f32 = 7.;

/// Les pastilles du chemin, à l'écran depuis le coin de la toile.
pub(super) fn crumb_rects(path: &[String]) -> Vec<RectF> {
    if path.len() < 2 {
        return Vec::new();
    }
    let mut left = MARGIN;
    path.iter()
        .map(|part| {
            let width = part.chars().count() as f32 * LETTER + 16.;
            let rect = RectF::new(left, MARGIN, width, HEIGHT);
            left += width + GAP;
            rect
        })
        .collect()
}

/// La part du chemin sous `at` (à l'écran depuis le coin de la toile).
pub(super) fn crumb_at(path: &[String], at: PointF) -> Option<usize> {
    crumb_rects(path)
        .iter()
        .position(|r| at.x >= r.left && at.x <= r.right && at.y >= r.top && at.y <= r.bottom)
}
