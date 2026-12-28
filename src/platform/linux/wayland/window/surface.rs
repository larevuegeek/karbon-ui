pub(super) use super::super::{
    display::{Globals, Kind, NEW, Ptr, create, destroy, request, text},
    protocol::{
        WP_FRACTIONAL_SCALE_V1, WP_VIEWPORT, XDG_SURFACE, XDG_TOPLEVEL,
        ZXDG_TOPLEVEL_DECORATION_V1, wl_compositor, wl_surface, wp_fractional_scale_manager_v1,
        wp_fractional_scale_v1, wp_viewport, wp_viewporter, xdg_activation_v1, xdg_surface,
        xdg_toplevel, xdg_wm_base, zxdg_decoration_manager_v1, zxdg_toplevel_decoration_v1,
    },
    shm::Buffer,
};
use super::*;
pub(super) use crate::platform::linux::shell::session::Session;
pub(super) use crate::{
    platform::linux::{
        bitmap::Bitmap, ffi::wayland::wl_surface_interface, graphics::Renderer, imaging::Imaging,
        vulkan,
    },
    ui::runtime::UiRuntime,
    window::{WindowDescriptor, change::fit_size, floating::Proposal},
};

/// États `xdg_toplevel` utiles.
pub(super) const STATE_MAXIMIZED: u32 = 1;
pub(super) const STATE_FULLSCREEN: u32 = 2;
pub(super) const STATE_RESIZING: u32 = 3;
pub(super) const STATE_TILED_LEFT: u32 = 5;
pub(super) const STATE_TILED_BOTTOM: u32 = 8;
/// Fenêtre réduite ou entièrement masquée (xdg-shell 6).
pub(super) const STATE_SUSPENDED: u32 = 9;
/// Modes de `zxdg_toplevel_decoration_v1`.
pub(super) const DECORATION_CLIENT: u32 = 1;
pub(super) const DECORATION_SERVER: u32 = 2;

/// Objets globaux qui recréent le rôle d'une fenêtre masquée puis réaffichée.
#[derive(Clone, Copy)]
pub(super) struct Shell {
    pub wm_base: Ptr,
    pub decoration: Ptr,
    pub exporter: Ptr,
    pub exported: &'static crate::platform::linux::ffi::wayland::Interface,
    pub activation: Ptr,
}
pub(crate) struct Window {
    pub surface: Ptr,
    pub xdg: Ptr,
    pub toplevel: Ptr,
    pub(super) viewport: Ptr,
    pub fractional: Ptr,
    pub decoration: Ptr,
    /// Rappel de la dernière image envoyée, pas encore affichée.
    pub frame: Ptr,
    /// Application, renderers, taille, tâches et réveils (communs avec X11).
    pub session: Session,
    /// Configuration annoncée par `xdg_toplevel.configure`, appliquée au `configure`
    /// de la surface qui la confirme.
    pub(super) pending: Option<(i32, i32, Vec<u32>)>,
    /// Une configuration a été reçue (la surface peut recevoir une image).
    pub(super) configured: bool,
    /// Configuration confirmée sans image envoyée depuis.
    pub(super) acked: bool,
    /// Réduite ou masquée (état `suspended` de xdg-shell 6) : aucune image n'est
    /// dessinée jusqu'à la configuration qui la rend visible.
    pub(super) suspended: bool,
    /// Masquée par l'application (`WindowChange::Visible(false)`) : surface démappée,
    /// remappée par `Visible(true)` ou `Focus` (`visibility.rs`).
    pub(super) hidden: bool,
    /// Échelle fractionnaire préférée (×120), si le compositeur la donne.
    pub scale120: Option<u32>,
    /// Échelle entière préférée par le compositeur (`wl_surface.preferred_buffer_scale`).
    pub preferred_scale: Option<i32>,
    /// Échelle entière retenue : préférée, sinon celle des sorties où est la surface.
    pub integer_scale: i32,
    /// Sorties où la surface est affichée.
    pub outputs: Vec<Ptr>,
    pub(super) surface_pixels: Option<Bitmap>,
    /// Image réduite d'un mouvement de toute la fenêtre (Cairo, `paint.rs`).
    pub(super) motion_pixels: Option<Bitmap>,
    /// La dernière image envoyée était réduite et étirée par le viewport.
    pub(super) stretched: bool,
    pub(super) buffers: Vec<Buffer>,
    /// Taille logique et transparence des régions déjà déclarées.
    /// Taille et rayon des coins des régions déclarées.
    pub(super) regions: Option<(i32, i32, u32)>,
    /// Bordure de redimensionnement hors du contenu (`border.rs`), si le compositeur a
    /// des sous-surfaces et des viewports.
    pub(super) border: Option<super::border::Border>,
    /// Géométrie déclarée (`xdg_surface.set_window_geometry`), taille logique.
    pub(super) geometry: Option<(i32, i32)>,
    /// Fenêtre exportée (`xdg-foreign`) et sa poignée, parent des dialogues du portail.
    pub exported: Ptr,
    pub foreign_handle: Option<String>,
    /// Instants d'affichage des images, pendant la sonde de défilement.
    pub presentation: super::super::presentation::Presentation,
    pub(super) shell: Shell,
}
impl Window {
    /// Charge l'application, puis crée sa surface (affichée à la première configuration).
    pub fn open(
        descriptor: WindowDescriptor,
        globals: &Globals,
        (display, gpu): (Ptr, Option<std::rc::Rc<vulkan::Gpu>>),
        wake: impl Fn() + Send + Sync + 'static,
    ) -> crate::Result<Self> {
        let WindowDescriptor {
            id,
            options,
            application,
        } = descriptor;
        if let Some(reason) = crate::window::validation::invalid_options(&options) {
            return Err(crate::Error::InvalidWindowOptions {
                reason: reason.into(),
            });
        }
        let mut renderer = Renderer::new()?;
        renderer.follow_desktop();
        renderer.load_fonts(application.fonts())?;
        let mut runtime = UiRuntime::from_dyn(application, &Imaging)?;
        runtime.set_reduced_motion(options.reduced_motion);
        let surface = create!(
            globals.compositor,
            wl_compositor::CREATE_SURFACE,
            &raw const wl_surface_interface,
            Kind::Surface,
            NEW
        );
        // Viewport : échelle fractionnaire, et images réduites étirées pendant un mouvement
        // (`paint.rs`), même sans échelle fractionnaire (GNOME 42).
        let (mut fractional, mut viewport) = (std::ptr::null_mut(), std::ptr::null_mut());
        if !globals.viewporter.is_null() {
            viewport = create!(
                globals.viewporter,
                wp_viewporter::GET_VIEWPORT,
                &WP_VIEWPORT,
                Kind::Silent,
                NEW,
                surface
            );
            if !globals.fractional.is_null() {
                fractional = create!(
                    globals.fractional,
                    wp_fractional_scale_manager_v1::GET_FRACTIONAL_SCALE,
                    &WP_FRACTIONAL_SCALE_V1,
                    Kind::Fractional,
                    NEW,
                    surface
                );
            }
        }
        let gpu = paint::gpu(&options, gpu.as_ref(), display, surface);
        let border = super::border::Border::new(globals, surface);
        let mut session = Session::new(id, options, (runtime, renderer), wake);
        // Tampons ARGB (Cairo) ou surface Vulkan à canal alpha : le moteur arrondit les
        // coins ; une surface Vulkan opaque les garde carrés.
        session.rounded_frame = gpu.as_ref().is_none_or(|(_, target)| target.has_alpha());
        session.gpu = gpu;
        let null = std::ptr::null_mut();
        let mut window = Self {
            session,
            surface,
            xdg: null,
            toplevel: null,
            viewport,
            fractional,
            decoration: null,
            frame: std::ptr::null_mut(),
            pending: None,
            configured: false,
            acked: false,
            suspended: false,
            hidden: false,
            scale120: None,
            preferred_scale: None,
            integer_scale: 1,
            outputs: Vec::new(),
            surface_pixels: None,
            motion_pixels: None,
            stretched: false,
            buffers: Vec::new(),
            regions: None,
            border,
            geometry: None,
            exported: null,
            foreign_handle: None,
            presentation: super::super::presentation::Presentation::new(globals.presentation),
            shell: Shell {
                wm_base: globals.wm_base,
                decoration: globals.decoration,
                exporter: globals.exporter,
                exported: globals.exported,
                activation: globals.activation,
            },
        };
        // Ouverte cachée : aucun rôle, créé au premier affichage (`visibility.rs`).
        window.hidden = !window.session.options.visible;
        window.session.facts.visible = !window.hidden;
        if !window.hidden {
            window.create_role(true);
            // Premier envoi sans image : le compositeur répond par la configuration initiale.
            request!(surface, wl_surface::COMMIT);
        }
        Ok(window)
    }
    /// Rôle de fenêtre (`xdg_surface`, `xdg_toplevel`), décoration et export : à
    /// l'ouverture, et au réaffichage d'une fenêtre masquée (`visibility.rs`).
    pub(super) fn create_role(&mut self, opening: bool) {
        let shell = self.shell;
        self.xdg = create!(
            shell.wm_base,
            xdg_wm_base::GET_XDG_SURFACE,
            &XDG_SURFACE,
            Kind::XdgSurface,
            NEW,
            self.surface
        );
        self.toplevel = create!(
            self.xdg,
            xdg_surface::GET_TOPLEVEL,
            &XDG_TOPLEVEL,
            Kind::Toplevel,
            NEW
        );
        let options = &self.session.options;
        request!(
            self.toplevel,
            xdg_toplevel::SET_TITLE,
            text(options.title).as_ptr()
        );
        request!(
            self.toplevel,
            xdg_toplevel::SET_APP_ID,
            text(&crate::platform::linux::shell::app_id()).as_ptr()
        );
        if opening {
            request!(
                self.toplevel,
                xdg_toplevel::SET_MIN_SIZE,
                options.min_width.max(1),
                options.min_height.max(1)
            );
        } else {
            self.announce_limits();
        }
        if !shell.decoration.is_null() {
            self.decoration = create!(
                shell.decoration,
                zxdg_decoration_manager_v1::GET_TOPLEVEL_DECORATION,
                &ZXDG_TOPLEVEL_DECORATION_V1,
                Kind::Decoration,
                NEW,
                self.toplevel
            );
            // Barre de titre demandée : celle du compositeur s'il en dessine une.
            let mode = if self.session.options.title_bar {
                DECORATION_SERVER
            } else {
                DECORATION_CLIENT
            };
            request!(self.decoration, zxdg_toplevel_decoration_v1::SET_MODE, mode);
        }
        if !shell.exporter.is_null() {
            self.exported = create!(
                shell.exporter,
                super::super::protocol::zxdg_exporter::EXPORT_TOPLEVEL,
                shell.exported,
                Kind::Exported,
                NEW,
                self.surface
            );
        }
    }
    /// Détruit le rôle de fenêtre : le compositeur oublie la fenêtre (dock, alt-tab).
    pub(super) fn destroy_role(&mut self) {
        destroy!(self.decoration, zxdg_toplevel_decoration_v1::DESTROY);
        destroy!(
            self.exported,
            super::super::protocol::zxdg_exported::DESTROY
        );
        destroy!(self.toplevel, xdg_toplevel::DESTROY);
        destroy!(self.xdg, xdg_surface::DESTROY);
        let null = std::ptr::null_mut();
        (self.decoration, self.exported, self.toplevel, self.xdg) = (null, null, null, null);
        self.foreign_handle = None;
    }
    /// Premier plan avec le jeton d'une seconde instance, si le compositeur le permet.
    pub(super) fn activate(&self, token: &str) {
        if !self.shell.activation.is_null() {
            request!(
                self.shell.activation,
                xdg_activation_v1::ACTIVATE,
                text(token).as_ptr(),
                self.surface
            );
        }
    }
    /// Bordure de redimensionnement et géométrie de la fenêtre, à jour de sa taille et de
    /// ses états : la bordure n'est montrée que si les bords se tirent.
    pub(super) fn update_border(&mut self) {
        let Some(border) = &mut self.border else {
            return;
        };
        let s = &self.session;
        let size = s.logical_size();
        let edges = !s.server_decorated && !s.tiled && s.facts.resizable && !s.facts.fullscreen;
        border.update(edges.then_some(size));
        self.session.edges_outside = border.shown();
        if self.geometry != Some(size) {
            self.geometry = Some(size);
            request!(
                self.xdg,
                xdg_surface::SET_WINDOW_GEOMETRY,
                0i32,
                0i32,
                size.0,
                size.1
            );
        }
    }
    /// `surface` est la bordure de cette fenêtre.
    pub fn is_border(&self, surface: Ptr) -> bool {
        self.border.as_ref().is_some_and(|b| b.surface == surface)
    }
    /// `xdg_toplevel.configure` : taille proposée (0 : au choix de l'application) et états.
    pub fn propose(&mut self, width: i32, height: i32, states: &[u8]) {
        let states = states
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_ne_bytes(*c))
            .collect();
        self.pending = Some((width, height, states));
    }
    /// `xdg_toplevel.configure_bounds` : place disponible à l'écran (nulle : inconnue).
    pub fn bounds(&mut self, (width, height): (i32, i32)) {
        let known = self.session.options.fits_screen() && width > 0 && height > 0;
        let room = known.then_some((width, height));
        if room != self.session.facts.room {
            self.session.facts.room = room;
            self.announce_limits();
        }
    }
    /// `xdg_surface.configure` : la configuration annoncée est confirmée et appliquée.
    pub fn configure(&mut self, serial: u32) {
        request!(self.xdg, xdg_surface::ACK_CONFIGURE, serial);
        if let Some((width, height, states)) = self.pending.take() {
            let was_tiled = self.session.tiled;
            // Premier affichage : taille de l'application, réduite à la place disponible.
            if !self.configured && !was_tiled && self.session.facts.resizable {
                let size = (self.session.width, self.session.height);
                self.resize_floating(fit_size(size, self.session.facts.room));
            }
            let resizing = states.contains(&STATE_RESIZING) || self.session.facts.dragging;
            self.session.maximized = states.contains(&STATE_MAXIMIZED);
            self.session.tiled = self.session.maximized
                || states.contains(&STATE_FULLSCREEN)
                || states
                    .iter()
                    .any(|s| (STATE_TILED_LEFT..=STATE_TILED_BOTTOM).contains(s));
            self.sized(Proposal {
                size: (width, height),
                was_tiled,
                tiled: self.session.tiled,
                resizing,
                fixed: !self.session.facts.resizable,
            });
            self.session
                .runtime
                .set_live_resize(states.contains(&STATE_RESIZING));
            self.session.facts.fullscreen = states.contains(&STATE_FULLSCREEN);
            self.session.facts.dragging = states.contains(&STATE_RESIZING);
            self.suspended = states.contains(&STATE_SUSPENDED);
            self.session.facts.minimized = self.suspended;
            if self.suspended {
                self.hidden();
            }
        }
        self.configured = true;
        self.acked = true;
        self.session.dirty = true;
    }
    /// Taille prise après une proposition du compositeur.
    fn sized(&mut self, proposal: Proposal) {
        let before = (self.session.width, self.session.height);
        let size = self.session.floating.configured(proposal, before);
        if proposal.tiled {
            let min = self.session.minimum();
            self.session.width = size.0.max(min.0);
            self.session.height = size.1.max(min.1);
            return;
        }
        self.resize_floating(size);
        // Taille fixe : ses bornes la suivent.
        if proposal.fixed && (self.session.width, self.session.height) != before {
            self.announce_limits();
        }
    }
    /// Mode de décoration choisi par le compositeur.
    pub fn decorated(&mut self, mode: u32) {
        self.session.server_decorated = mode == DECORATION_SERVER;
        self.session.dirty = true;
    }
    /// Échelle de la surface : fractionnaire si le compositeur la donne, sinon entière.
    pub fn scale(&self) -> f32 {
        match self.scale120 {
            Some(s) if !self.viewport.is_null() => s as f32 / 120.,
            _ => self.integer_scale.max(1) as f32,
        }
    }
    /// L'échelle de la surface a pu changer : celle de la session est tenue à jour.
    pub fn rescale(&mut self) {
        self.session.scale = self.scale();
    }
    /// Tampon rendu par le compositeur.
    pub fn released(&mut self, buffer: Ptr) -> bool {
        match self.buffers.iter_mut().find(|b| b.raw == buffer) {
            Some(b) => {
                b.busy = false;
                true
            }
            None => false,
        }
    }
    /// L'image envoyée est affichée : la suivante peut être dessinée.
    pub fn frame_done(&mut self, callback: Ptr) -> bool {
        if self.frame != callback {
            return false;
        }
        // SAFETY : rappel terminé, sans requête destructrice dans le protocole.
        unsafe { crate::platform::linux::ffi::wayland::wl_proxy_destroy(callback) };
        self.frame = std::ptr::null_mut();
        self.session.frame_callback(std::time::Instant::now());
        true
    }
    pub fn set_maximized(&self, maximized: bool) {
        if self.toplevel.is_null() {
            return;
        }
        request!(
            self.toplevel,
            if maximized {
                xdg_toplevel::SET_MAXIMIZED
            } else {
                xdg_toplevel::UNSET_MAXIMIZED
            }
        );
    }
    pub fn minimize(&self) {
        if self.toplevel.is_null() {
            return;
        }
        request!(self.toplevel, xdg_toplevel::SET_MINIMIZED);
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        // La surface Vulkan disparaît avant la `wl_surface`.
        self.session.gpu = None;
        if !self.frame.is_null() {
            // SAFETY : rappel en attente, oublié avec la fenêtre.
            unsafe { crate::platform::linux::ffi::wayland::wl_proxy_destroy(self.frame) };
        }
        destroy!(self.fractional, wp_fractional_scale_v1::DESTROY);
        destroy!(self.viewport, wp_viewport::DESTROY);
        self.border = None;
        self.destroy_role();
        self.buffers.clear();
        destroy!(self.surface, wl_surface::DESTROY);
    }
}
