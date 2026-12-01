//! La peinture de ce que montrent les nœuds sous leurs ports (`faces.rs`) : l'image du
//! résultat, les champs (nom à gauche, valeur à droite, le champ glissé en accent), la
//! pile d'un nœud de groupe ; le trait de coupe ; le chemin des groupes ouverts.
use super::{Canvas, Painter, faded};
use crate::ui::{
    editor::{
        canvas::stroke,
        graph::{
            crumbs::crumb_rects,
            faces::picture_rect,
            model::{FOOT, GraphNode, ROW},
            state::Drag,
        },
    },
    scene::{DrawCommand, PointF, RectF, Scene},
};

impl Painter {
    /// Un nœud de groupe : un second nœud décalé derrière lui, comme une pile.
    pub(super) fn paint_stack(&self, node: &GraphNode, r: RectF, scene: &mut Scene) {
        if !self.state.face(node.id).is_some_and(|f| f.group) {
            return;
        }
        let z = self.state.view.zoom;
        let behind = RectF {
            left: r.left + 5. * z,
            top: r.top + 5. * z,
            right: r.right + 5. * z,
            bottom: r.bottom + 5. * z,
        };
        scene.fill(behind, 6. * z, faded(self.palette.border, 220));
    }

    /// L'image et les champs du nœud, sous ses ports.
    pub(super) fn paint_face(&self, c: &Canvas, node: &GraphNode, scene: &mut Scene) {
        let Some(face) = self.state.face(node.id) else {
            return;
        };
        let p = self.palette;
        let z = c.view.zoom;
        if let Some(picture) = &face.picture {
            let rect = c.rect(picture_rect(node, face));
            scene.commands.push(DrawCommand::Image {
                rect,
                image: picture.clone(),
            });
        }
        if z < 0.45 {
            return;
        }
        let base = node.rect();
        let top = base.bottom - FOOT + super::super::faces::picture_height(node, face);
        let dragged = match &self.state.drag {
            Some(Drag::Field { node: n, field, .. }) if *n == node.id => Some(*field),
            _ => None,
        };
        let font = p.font_size * z.min(1.4) - 1.;
        for (rank, field) in face.fields.iter().enumerate() {
            let row = c.rect(RectF::new(
                base.left + 6.,
                top + rank as f32 * ROW + 1.,
                (base.right - base.left - 12.).max(0.),
                ROW - 2.,
            ));
            let lit = dragged == Some(rank);
            scene.fill(row, 3. * z, if lit { faded(p.accent, 90) } else { p.hover });
            let half = (row.right - row.left) / 2.;
            let label = RectF::new(row.left + 5. * z, row.top, half, row.bottom - row.top);
            scene.text_single_line(label, field.label.as_str(), font, false, p.muted);
            let value = RectF::new(
                row.left + half,
                row.top,
                half - 5. * z,
                row.bottom - row.top,
            );
            scene.text_single_line(value, field.text.as_str(), font, false, p.text);
        }
    }

    /// Le trait de coupe, en tirets.
    pub(super) fn paint_cut(&self, c: &Canvas, (from, to): (PointF, PointF), scene: &mut Scene) {
        let shift = |p: PointF| PointF {
            x: c.origin.x + p.x,
            y: c.origin.y + p.y,
        };
        stroke(
            scene,
            &[shift(from), shift(to)],
            2.,
            self.palette.accent,
            Some((5., 4.)),
        );
    }

    /// Le chemin des groupes ouverts, en haut à gauche.
    pub(super) fn paint_crumbs(&self, c: &Canvas, scene: &mut Scene) {
        let p = self.palette;
        let rects = crumb_rects(&self.state.path);
        let last = rects.len().saturating_sub(1);
        for (rank, (r, part)) in rects.iter().zip(&self.state.path).enumerate() {
            let rect = RectF {
                left: c.origin.x + r.left,
                top: c.origin.y + r.top,
                right: c.origin.x + r.right,
                bottom: c.origin.y + r.bottom,
            };
            let color = if rank == last { p.accent } else { p.hover };
            scene.fill(rect, 11., faded(color, 230));
            let text = RectF::new(
                rect.left + 8.,
                rect.top + 3.,
                rect.right - rect.left - 10.,
                18.,
            );
            scene.text_single_line(text, part.as_str(), p.font_size, rank == last, p.text);
            if rank < last {
                let at = RectF::new(rect.right + 3., rect.top + 3., 10., 18.);
                scene.text_single_line(at, "›", p.font_size, false, p.muted);
            }
        }
    }
}
