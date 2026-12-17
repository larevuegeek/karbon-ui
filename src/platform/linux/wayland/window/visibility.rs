//! Masquer et réafficher une fenêtre sous Wayland. `xdg_toplevel` n'a pas de requête
//! « masquer » : la surface est démappée par un envoi sans tampon, puis son rôle
//! (`xdg_toplevel`, `xdg_surface`, décoration, export) est détruit. Un rôle seulement
//! démappé restait connu de GNOME, qui montrait une fenêtre « inconnue » dans le dock
//! (RustMusic #101). Le réaffichage recrée le rôle sur la même `wl_surface` (titre,
//! identifiant, bornes, décoration, états), suivi d'un envoi initial sans tampon ; le
//! compositeur répond par une configuration, puis une image entière. Une fenêtre
//! remappée est une nouvelle fenêtre pour le compositeur, qui la met au premier plan
//! (GNOME, KDE) ; un jeton d'activation (seconde instance) le demande aussi.
use super::{Ptr, Window, request, wl_surface, xdg_toplevel};

impl Window {
    /// Masque (`false`) ou réaffiche (`true`) la fenêtre ; sans effet si elle y est déjà.
    pub(super) fn set_visible(&mut self, visible: bool) {
        if visible != self.hidden {
            return;
        }
        self.session.facts.visible = visible;
        if visible {
            self.hidden = false;
            self.create_role(false);
            // Agrandissement et plein écran : états demandés avant le mappage.
            if self.session.maximized {
                request!(self.toplevel, xdg_toplevel::SET_MAXIMIZED);
            }
            if self.session.facts.fullscreen {
                request!(
                    self.toplevel,
                    xdg_toplevel::SET_FULLSCREEN,
                    std::ptr::null_mut::<std::ffi::c_void>()
                );
            }
            request!(self.surface, wl_surface::COMMIT);
            return;
        }
        self.hidden = true;
        // Ressources de l'image (tampons, renderers) libérées comme pour une fenêtre
        // réduite ; la prochaine image est dessinée entière.
        self.hidden();
        if !self.frame.is_null() {
            // SAFETY : rappel en attente, qui ne viendra plus pour une surface démappée.
            unsafe { crate::platform::linux::ffi::wayland::wl_proxy_destroy(self.frame) };
            self.frame = std::ptr::null_mut();
        }
        // Démappée sans tampon d'abord : un nouveau rôle exige une surface sans tampon.
        request!(
            self.surface,
            wl_surface::ATTACH,
            std::ptr::null_mut::<std::ffi::c_void>() as Ptr,
            0i32,
            0i32
        );
        request!(self.surface, wl_surface::COMMIT);
        self.destroy_role();
        // Aucune image avant la configuration du nouveau rôle ; géométrie et régions
        // redéclarées à ce moment-là.
        self.configured = false;
        self.acked = false;
        self.suspended = false;
        self.pending = None;
        self.geometry = None;
        self.regions = None;
        self.session.presented = None;
    }
}
