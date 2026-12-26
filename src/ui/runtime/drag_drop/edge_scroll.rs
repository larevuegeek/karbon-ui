//! Défilement continu pendant un glisser d'élément : tant que le pointeur reste dans la
//! bande au bord d'une zone défilante, même immobile, elle avance à chaque image.
//!
//! Même horloge que le défilement doux : un réveil par image (`UiRuntime::next_wake`),
//! demandé seulement quand il reste de quoi défiler.
use super::super::*;
use std::time::Duration;

/// Largeur de la bande, le long de chaque bord (unités logiques).
const BAND: f32 = 22.;
/// Vitesse à l'entrée de la bande et contre le bord (unités logiques par seconde).
const SPEED: (f32, f32) = (240., 1200.);
/// Temps compté au plus pour une image : pas de saut après un blocage.
const MAX_ELAPSED: Duration = Duration::from_millis(50);
/// Écart à la butée tenu pour nul : la plage d'une zone translatée varie d'un arrondi.
const STUCK: f32 = 0.1;
const FRAME: Duration = Duration::from_nanos(16_666_667);

/// Horloge du défilement en cours.
#[derive(Clone, Copy)]
pub(in crate::ui::runtime) struct EdgeScroll {
    last: Instant,
    next: Instant,
}

/// Zone à faire défiler sous `p`, la plus profonde qui a encore du chemin : son
/// décalage et sa vitesse signée.
fn edge(node: &Element, p: PointF) -> Option<(ElementId, f32, f32)> {
    if !layout::contains(node.clip, p.x, p.y) {
        return None;
    }
    if let Some(found) = node.children.iter().rev().find_map(|child| edge(child, p)) {
        return Some(found);
    }
    let s = node.scroll?;
    if !layout::contains(s.viewport, p.x, p.y) {
        return None;
    }
    let (coordinate, start, end) = match s.axis {
        Axis::Vertical => (p.y, s.viewport.top, s.viewport.bottom),
        Axis::Horizontal => (p.x, s.viewport.left, s.viewport.right),
    };
    let speed = |distance: f32| SPEED.0 + (SPEED.1 - SPEED.0) * (1. - distance / BAND);
    let speed = if coordinate < start + BAND {
        -speed(coordinate - start)
    } else if coordinate > end - BAND {
        speed(end - coordinate)
    } else {
        return None;
    };
    let stuck = if speed < 0. {
        s.offset <= STUCK
    } else {
        s.offset >= s.max_offset() - STUCK
    };
    (!stuck).then_some((node.id, s.offset, speed))
}

impl UiRuntime {
    fn edge_under_drag(&self) -> Option<(ElementId, f32, f32)> {
        self.components.item_drag.filter(|d| d.active)?;
        // Aucun pointeur une fois sorti de la fenêtre.
        edge(
            layers::active(self.root.as_ref()?),
            self.interaction.pointer?,
        )
    }

    /// À chaque image préparée : lance l'horloge dans une bande, l'arrête hors d'elle ou
    /// en butée.
    pub(in crate::ui::runtime) fn edge_scroll_sync(&mut self, now: Instant) {
        let wanted = self.edge_under_drag().is_some();
        if let Some(drag) = &mut self.components.item_drag {
            let clock = drag.scroll.unwrap_or(EdgeScroll {
                last: now,
                next: now + FRAME,
            });
            drag.scroll = wanted.then_some(clock);
        }
    }

    /// Une image du défilement, selon le temps écoulé ; `true` si le contenu a bougé.
    pub(in crate::ui::runtime) fn edge_scroll_tick(&mut self, now: Instant) -> bool {
        let Some(clock) = self.components.item_drag.and_then(|d| d.scroll) else {
            return false;
        };
        let target = self.edge_under_drag();
        if let Some(drag) = &mut self.components.item_drag {
            drag.scroll = target.map(|_| EdgeScroll {
                last: now.max(clock.last),
                next: now + FRAME,
            });
        }
        let Some((id, offset, speed)) = target else {
            return false;
        };
        // Un glissement de la molette sur cette zone finit d'abord.
        if self.components.scrolls.smooth.is_some_and(|m| m.id == id) {
            return false;
        }
        let elapsed = now.saturating_duration_since(clock.last).min(MAX_ELAPSED);
        self.scroll_to(id, offset + speed * elapsed.as_secs_f32()) != 0.
    }

    /// Prochaine image du défilement.
    pub(in crate::ui::runtime) fn edge_scroll_wake(&self) -> Option<Instant> {
        self.components
            .item_drag
            .and_then(|d| d.scroll)
            .map(|s| s.next)
    }
}
