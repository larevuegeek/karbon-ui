//! Taille d'une fenêtre flottante quand le système choisit celle d'une fenêtre agrandie,
//! collée ou en plein écran, et répond plus tard aux demandes (Wayland).

type Size = (i32, i32);

/// Taille proposée par le système et états annoncés avec elle.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Proposal {
    /// Nulle ou négative : au choix de l'application.
    pub size: Size,
    /// Agrandie, collée ou en plein écran, avant et après.
    pub was_tiled: bool,
    pub tiled: bool,
    /// L'utilisateur tire un bord ou une poignée, ou vient de les lâcher.
    pub resizing: bool,
    /// Fenêtre non redimensionnable : sa taille est celle de l'application.
    pub fixed: bool,
}

/// Tailles à retrouver quand la fenêtre redevient flottante.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Floating {
    /// Demandée par l'application pendant que le système tenait la taille.
    wanted: Option<Size>,
    /// Dernière taille flottante.
    last: Size,
}
impl Floating {
    pub fn new(size: Size) -> Self {
        Self {
            wanted: None,
            last: size,
        }
    }
    /// Demande faite sur une fenêtre dont le système tient la taille.
    pub fn want(&mut self, size: Size) {
        self.wanted = Some(size);
    }
    pub fn wanted(&self) -> Option<Size> {
        self.wanted
    }
    /// La fenêtre flottante a pris cette taille.
    pub fn took(&mut self, size: Size) {
        self.last = size;
    }
    /// Taille à prendre après une proposition ; `current` : celle d'avant.
    pub fn configured(&mut self, p: Proposal, current: Size) -> Size {
        let proposed = (p.size.0 > 0 && p.size.1 > 0).then_some(p.size);
        if p.tiled {
            return proposed.unwrap_or(current);
        }
        if let Some(wanted) = self.wanted.take() {
            return wanted;
        }
        // Une réponse partie avant notre dernière image porte encore l'ancienne taille.
        if p.fixed && !p.was_tiled && !p.resizing {
            return current;
        }
        proposed.unwrap_or(if p.was_tiled { self.last } else { current })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Size = (2560, 1400);
    const NORMAL: Size = (1280, 900);
    const MINI: Size = (380, 212);
    const FLOATING: Proposal = Proposal {
        size: (0, 0),
        was_tiled: false,
        tiled: false,
        resizing: false,
        fixed: false,
    };

    /// Agrandie, puis réduite au mini-lecteur : `answer` est la réponse du système.
    fn shrunk(answer: Size) -> (Floating, Size) {
        let mut f = Floating::new(NORMAL);
        f.want(MINI);
        let p = Proposal {
            size: answer,
            was_tiled: true,
            fixed: true,
            ..FLOATING
        };
        let size = f.configured(p, SCREEN);
        (f, size)
    }

    #[test]
    fn a_size_asked_while_maximized_is_taken_once_restored() {
        assert_eq!(shrunk(NORMAL).1, MINI);
        // Lancée agrandie : le système n'a pas de taille à rendre.
        assert_eq!(shrunk((0, 0)).1, MINI);
    }

    #[test]
    fn it_waits_as_long_as_the_window_stays_maximized() {
        let mut f = Floating::new(NORMAL);
        f.want(MINI);
        let p = Proposal {
            size: SCREEN,
            was_tiled: true,
            tiled: true,
            ..FLOATING
        };
        assert_eq!(f.configured(p, SCREEN), SCREEN);
        assert_eq!(f.wanted(), Some(MINI));
    }

    #[test]
    fn a_late_answer_does_not_resize_a_fixed_window() {
        let (mut f, size) = shrunk(NORMAL);
        let late = Proposal {
            size: NORMAL,
            fixed: true,
            ..FLOATING
        };
        assert_eq!(f.configured(late, size), MINI);
        // Tirée par sa poignée (micro-lecteur), elle suit l'utilisateur.
        let dragged = Proposal {
            size: (240, 240),
            resizing: true,
            ..late
        };
        assert_eq!(f.configured(dragged, size), (240, 240));
    }

    #[test]
    fn without_a_request_the_system_decides_or_the_last_size_returns() {
        let mut f = Floating::new((1100, 760));
        f.took(NORMAL);
        let restored = Proposal {
            was_tiled: true,
            ..FLOATING
        };
        assert_eq!(f.configured(restored, SCREEN), NORMAL);
        let sized = Proposal {
            size: (900, 800),
            ..restored
        };
        assert_eq!(f.configured(sized, SCREEN), (900, 800));
        // Première réponse à l'ouverture : la taille demandée reste.
        assert_eq!(f.configured(FLOATING, (1100, 760)), (1100, 760));
    }
}
