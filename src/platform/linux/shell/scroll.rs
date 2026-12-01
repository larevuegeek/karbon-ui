//! Défilement commun aux boucles Wayland et X11 : un cran de molette vaut 3 lignes de
//! 16 px (48 px) en vertical et 3 colonnes de 32 px (96 px) en horizontal, comme sous
//! Windows ; Maj fait défiler horizontalement.

/// Déplacement d'un cran de molette : vertical, horizontal.
pub(in crate::platform::linux) const NOTCH: [f32; 2] = [48., 96.];
/// Mouvements du pavé tactile retenus pour mesurer la vitesse au lâcher (millisecondes).
const SPAN_MS: u32 = 80;
/// Doigts immobiles plus longtemps avant d'être levés : pas d'élan.
const PAUSE_MS: u32 = 50;

/// Derniers mouvements d'un pavé tactile, horodatés par le compositeur : au lâcher des
/// doigts, leur vitesse prolonge le défilement (élan, comme GTK et Firefox ; sous Linux,
/// ni libinput ni le compositeur ne le font).
#[derive(Default)]
pub(in crate::platform::linux) struct Momentum {
    samples: Vec<(u32, f32, f32)>,
}

impl Momentum {
    /// Mouvement `(x, y)` reçu à `time` (millisecondes).
    pub(in crate::platform::linux) fn moved(&mut self, time: u32, x: f32, y: f32) {
        self.samples.retain(|s| time.saturating_sub(s.0) <= SPAN_MS);
        self.samples.push((time, x, y));
    }

    /// Défilement sans élan (molette) : la mesure repart de zéro.
    pub(in crate::platform::linux) fn clear(&mut self) {
        self.samples.clear();
    }

    /// Doigts levés à `time` : vitesse `(x, y)` en pixels par seconde, ou `None` (geste
    /// trop court, ou doigts arrêtés avant d'être levés).
    pub(in crate::platform::linux) fn released(&mut self, time: u32) -> Option<(f32, f32)> {
        let samples = std::mem::take(&mut self.samples);
        let (first, last) = (samples.first()?, samples.last()?);
        if time.saturating_sub(last.0) > PAUSE_MS {
            return None;
        }
        let span = last.0.saturating_sub(first.0);
        if span == 0 {
            return None;
        }
        // Le premier mouvement est parcouru avant le début de la mesure.
        let (x, y) = samples[1..]
            .iter()
            .fold((0., 0.), |(x, y), s| (x + s.1, y + s.2));
        let per_second = 1000. / span as f32;
        Some((x * per_second, y * per_second))
    }
}

/// Déplacement `(x, y)` à envoyer au moteur, ou `None` s'il est nul. Avec Maj, un
/// défilement vertical seul devient horizontal, à l'échelle de son cran.
pub(in crate::platform::linux) fn delta(x: f32, y: f32, shift: bool) -> Option<(f32, f32)> {
    if x == 0. && y == 0. {
        return None;
    }
    Some(if shift && x == 0. {
        (y * NOTCH[1] / NOTCH[0], 0.)
    } else {
        (x, y)
    })
}

#[cfg(test)]
mod tests {
    use super::{Momentum, NOTCH, delta};

    #[test]
    fn released_fingers_keep_the_speed_of_the_last_moves() {
        let mut m = Momentum::default();
        for t in 0..10 {
            m.moved(1000 + t * 10, 0., 30.);
        }
        // 30 px toutes les 10 ms : 3 000 px/s, mesurés sur les 80 dernières ms.
        let (x, y) = m.released(1095).unwrap();
        assert_eq!(x, 0.);
        assert!((y - 3000.).abs() < 1., "{y}");
        // La mesure est consommée.
        assert_eq!(m.released(1095), None);
    }

    #[test]
    fn no_momentum_after_a_pause_or_a_single_move() {
        let mut m = Momentum::default();
        m.moved(0, 0., 30.);
        m.moved(10, 0., 30.);
        assert_eq!(m.released(100), None);
        m.moved(200, 0., 30.);
        assert_eq!(m.released(205), None);
    }

    #[test]
    fn shift_turns_a_vertical_scroll_into_a_horizontal_one() {
        assert_eq!(delta(0., 0., true), None);
        assert_eq!(delta(0., NOTCH[0], false), Some((0., NOTCH[0])));
        assert_eq!(delta(0., NOTCH[0], true), Some((NOTCH[1], 0.)));
        // Un défilement déjà horizontal n'est pas touché.
        assert_eq!(delta(10., 5., true), Some((10., 5.)));
    }
}
