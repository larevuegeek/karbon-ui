//! Grille fenêtrée (`<k-virtual-grid>`) : l'application ne construit qu'une plage de ses
//! éléments ; la grille réserve la place des autres (rangées de hauteur estimée d'après
//! celles construites) et lui demande la plage qui entoure la vue.
use crate::application::{Handler, Message};
use crate::ui::{element::*, scene::RectF};
use std::ops::Range;

/// The window of a long grid: of its `count` items, only those from `start` on are built
/// as children; the grid keeps the place of the others and asks for the range to build.
///
/// Attach it with [`Element::virtual_items`] to a grid container (`class="grid …"`,
/// `<k-virtual-grid>` in templates) inside any vertical scroll area. The grid works out
/// its columns itself (`repeat(auto-fill, …)` included), places child `i` at the cell of
/// item `start + i`, so cards never change column when `start` moves, and reserves the
/// rows before and after the built ones at the average height of the built rows: the
/// scroll bar spans the whole list. When the view nears the edge of the built rows, or
/// they cover far more than the view, `on_range` receives the items to build next (whole
/// rows, about one view above and below); the application stores that range and builds
/// those items. Scroll anchoring keeps the viewed card in place when the range changes.
pub struct VirtualItems {
    pub(crate) count: usize,
    pub(crate) start: usize,
    pub(crate) on_range: Handler<Range<usize>>,
    /// Colonnes, pas d'une rangée (hauteur moyenne + écart) et place réservée au-dessus,
    /// au dernier placement ; 0 colonne : pas encore placée.
    pub(crate) columns: usize,
    pub(crate) stride: f32,
    pub(crate) top: f32,
}

impl std::fmt::Debug for VirtualItems {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VirtualItems")
            .field("count", &self.count)
            .field("start", &self.start)
            .field("columns", &self.columns)
            .field("stride", &self.stride)
            .finish()
    }
}

impl VirtualItems {
    pub(crate) fn new<M: 'static>(
        count: usize,
        start: usize,
        on_range: impl Fn(Range<usize>) -> M + 'static,
    ) -> Self {
        Self {
            count,
            start,
            on_range: Handler::new(on_range),
            columns: 0,
            stride: 0.,
            top: 0.,
        }
    }

    /// Cases vides avant le premier enfant : il prend la colonne de son élément.
    pub(crate) fn lead(&self, columns: usize) -> usize {
        self.start % columns.max(1)
    }
}

/// Place réservée d'une grille fenêtrée : `(au-dessus, au-dessous, pas d'une rangée)`,
/// d'après les rangées construites (`heights`, la première commençant à la rangée de
/// `start`). Sans rangée construite, une rangée vaut une colonne (`cell`) de haut.
pub(crate) fn reserve(
    v: &VirtualItems,
    columns: usize,
    heights: &[f32],
    gap: f32,
    cell: f32,
) -> (f32, f32, f32) {
    let columns = columns.max(1);
    let total = v.count.div_ceil(columns);
    let first = (v.start / columns).min(total);
    let built = heights.len().min(total - first);
    let average = if built > 0 {
        heights[..built].iter().sum::<f32>() / built as f32
    } else {
        cell.max(1.)
    };
    let stride = average + gap;
    let after = total - first - built;
    let top = first as f32 * stride;
    // Les rangées réservées dessous suivent la dernière construite, écart compris.
    let bottom = if after == 0 {
        0.
    } else if built == 0 {
        after as f32 * stride - gap
    } else {
        after as f32 * stride
    };
    (top, bottom, stride)
}

/// Rangées `[a, b)` qui couvrent les ordonnées `y0..y1` (dans la grille), bornées à `total`.
fn rows(y0: f32, y1: f32, stride: f32, total: usize) -> Range<usize> {
    let row = |y: f32| ((y.max(0.) / stride) as usize).min(total);
    row(y0)..((y1.max(0.) / stride).ceil() as usize).min(total)
}

/// Plage à demander pour une grille placée dans `content` (sa boîte de contenu) et vue
/// à travers `view` ; `built` : nombre d'éléments construits. `None` si celle construite
/// convient.
pub(crate) fn wanted(
    v: &VirtualItems,
    content: RectF,
    view: RectF,
    built: usize,
) -> Option<Range<usize>> {
    let columns = v.columns;
    if columns == 0 || v.stride <= 0. || !v.stride.is_finite() {
        return None;
    }
    let total = v.count.div_ceil(columns);
    let height = (view.bottom - view.top).max(0.);
    if total == 0 || height <= 0. {
        return (v.count == 0 && v.start > 0).then_some(0..0);
    }
    let (y0, y1) = (view.top - content.top, view.bottom - content.top);
    let extent = content.bottom - content.top;
    // Grille loin de la vue : rien à demander.
    if y1 < -height || y0 > extent + height {
        return None;
    }
    let need = rows(y0 - height / 2., y1 + height / 2., v.stride, total);
    let want = rows(y0 - height, y1 + height, v.stride, total);
    let first = (v.start / columns).min(total);
    let end = (v.start + built).min(v.count);
    let last = if end >= v.count { total } else { end / columns };
    let missing = v.start > v.count || need.start < first || need.end > last.max(first);
    let oversized = last.saturating_sub(first) > 3 * want.len().max(1) + 2;
    if !missing && !oversized {
        return None;
    }
    Some(want.start * columns..(want.end * columns).min(v.count))
}

/// Demandes des grilles fenêtrées de l'arbre, vues à travers les zones qui défilent ;
/// `sent` retient la dernière demande de chaque grille (une même demande n'est pas
/// répétée).
pub(crate) fn requests(
    root: &Element,
    sent: &mut std::collections::HashMap<ElementId, Range<usize>>,
) -> Vec<Message> {
    fn walk(
        node: &Element,
        view: RectF,
        sent: &mut std::collections::HashMap<ElementId, Range<usize>>,
        out: &mut Vec<Message>,
    ) {
        if node.content_skipped || crate::ui::layout::hidden(node) {
            return;
        }
        let view = match node.scroll {
            Some(s) => crate::ui::layout::intersect(view, s.viewport),
            None => view,
        };
        if let Some(v) = node.virtual_items.as_deref() {
            let built = node
                .children
                .iter()
                .filter(|c| !crate::ui::layout::out_of_flow(c))
                .count();
            let content = crate::ui::layout::content_rect(node);
            // Demande appliquée par l'application : oubliée.
            if sent.get(&node.id).is_some_and(|r| r.start == v.start) {
                sent.remove(&node.id);
            }
            if let Some(range) = wanted(v, content, view, built)
                && sent.get(&node.id) != Some(&range)
            {
                sent.insert(node.id, range.clone());
                out.push(v.on_range.emit(range));
            }
            return;
        }
        for child in &node.children {
            walk(child, view, sent, out);
        }
    }
    let mut out = Vec::new();
    walk(root, root.rect, sent, &mut out);
    out
}
