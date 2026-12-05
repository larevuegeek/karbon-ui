//! La peinture des marques des fils (`wire_marks.rs`) : le fil repassé de sa couleur, des
//! points qui y courent, la valeur écrite au milieu dans une pastille ; et, par-dessus
//! tout, la bulle du fil survolé (`wire_hints.rs`).
use super::{Canvas, Painter, faded};
use crate::ui::{
    editor::{canvas::stroke, graph::plane::wire_points},
    scene::{PointF, RectF, Scene},
};

/// L'écart entre deux points qui courent sur un fil, leur rayon, en pixels.
const DOT_GAP: f32 = 22.;
const DOT: f32 = 2.6;

impl Painter {
    /// Ce qui se peint par-dessus les nœuds : le chemin des groupes, puis la bulle du fil
    /// survolé (rien sans fil survolé).
    pub(super) fn paint_on_top(&self, c: &Canvas, scene: &mut Scene) {
        self.paint_crumbs(c, scene);
        let Some((text, at)) = self.state.hovered_hint() else {
            return;
        };
        let lines: Vec<&str> = text.lines().collect();
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let (width, height) = (7.5 * longest as f32 + 16., 18. * lines.len() as f32 + 8.);
        let x = (at.x + 14.).min(c.size.0 - width - 4.).max(4.);
        let y = match at.y + 18. + height > c.size.1 {
            true => (at.y - 10. - height).max(4.),
            false => at.y + 18.,
        };
        let bubble = RectF::new(c.origin.x + x, c.origin.y + y, width, height);
        scene.fill(bubble, 6., faded(self.palette.field, 245));
        let font = self.palette.font_size - 1.;
        for (k, line) in lines.iter().enumerate() {
            let row = RectF::new(
                bubble.left + 8.,
                bubble.top + 4. + 18. * k as f32,
                width - 16.,
                18.,
            );
            scene.text_single_line(row, *line, font, false, self.palette.text);
        }
    }

    pub(super) fn paint_wire_marks(&self, c: &Canvas, scene: &mut Scene) {
        let z = c.view.zoom;
        for mark in self.state.wire_marks() {
            let Some((a, b)) = self.graph.wire_ends(&mark.wire) else {
                continue;
            };
            let (a, b) = (c.screen(a), c.screen(b));
            let points = wire_points(a, b);
            let shown = RectF {
                left: a.x.min(b.x) - 60.,
                top: a.y.min(b.y) - 12.,
                right: a.x.max(b.x) + 60.,
                bottom: a.y.max(b.y) + 12.,
            };
            if !c.shows(shown) {
                continue;
            }
            if let Some(color) = mark.color {
                stroke(scene, &points, (3.5 * z).clamp(2., 5.), color, None);
            }
            if let Some(phase) = mark.flow {
                let color = mark.color.unwrap_or(self.palette.text);
                for at in dots_along(&points, phase) {
                    let dot = RectF::new(at.x - DOT, at.y - DOT, 2. * DOT, 2. * DOT);
                    scene.fill(dot, DOT, color);
                }
            }
            if let Some(label) = mark.label.as_deref().filter(|_| z >= 0.45) {
                let middle = points[points.len() / 2];
                let font = self.palette.font_size - 1.;
                let width = 7.5 * label.chars().count() as f32 + 12.;
                let pill = RectF::new(middle.x - width / 2., middle.y - 9., width, 18.);
                scene.fill(pill, 9., faded(self.palette.field, 235));
                let text = RectF {
                    left: pill.left + 6.,
                    right: pill.right - 6.,
                    ..pill
                };
                scene.text_single_line(text, label, font, false, self.palette.text);
            }
        }
    }
}

/// Des points tous les `DOT_GAP` pixels le long de la ligne `points`, décalés de `phase`
/// fois cet écart (ils courent de la sortie vers l'entrée quand la phase grandit).
fn dots_along(points: &[PointF], phase: f32) -> Vec<PointF> {
    let mut dots = Vec::new();
    let mut next = phase.rem_euclid(1.) * DOT_GAP;
    let mut walked = 0.;
    for pair in points.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let length = ((to.x - from.x).powi(2) + (to.y - from.y).powi(2)).sqrt();
        while next <= walked + length && length > 0. {
            let t = (next - walked) / length;
            dots.push(PointF {
                x: from.x + (to.x - from.x) * t,
                y: from.y + (to.y - from.y) * t,
            });
            next += DOT_GAP;
        }
        walked += length;
    }
    dots
}
