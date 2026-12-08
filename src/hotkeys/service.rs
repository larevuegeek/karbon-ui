//! Le service des raccourcis globaux : démarré une fois, il reçoit la liste complète à
//! chaque changement et remet les appuis et l'état de chaque raccourci au gestionnaire de
//! l'application, depuis un autre thread.
use super::Hotkey;
use crate::platform::hotkeys as native;
use std::sync::Arc;

/// One global hotkey given to [`GlobalHotkeys::set`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    /// Stable name of the action (`play-pause`), given back by [`HotkeyEvent::Pressed`].
    /// Letters, digits, `-` and `_` only: the Linux desktop portal keeps it.
    pub id: String,
    /// What the action does, in the user's language: shown by the desktop when it asks
    /// the user to confirm the hotkeys (Linux under Wayland).
    pub description: String,
    /// The combination.
    pub hotkey: Hotkey,
}

impl Binding {
    /// `hotkey` for the action `id`, described by `description`.
    pub fn new(id: impl Into<String>, description: impl Into<String>, hotkey: Hotkey) -> Self {
        Self {
            id: id.into(),
            description: description.into(),
            hotkey,
        }
    }
}

/// What happened to a hotkey given to [`GlobalHotkeys::set`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HotkeyStatus {
    /// The hotkey works. Under Wayland the desktop decides the keys: `trigger` is the
    /// combination it chose, as it describes it (`Ctrl+Alt+J`), which may differ from
    /// the one asked; `None` elsewhere, where the combination is the one asked.
    Active {
        /// The keys chosen by the desktop, in its words.
        trigger: Option<String>,
    },
    /// Another application already uses this combination.
    Taken,
    /// The system cannot take this combination: a key it does not know, a combination it
    /// reserves, or a hotkey the user left out when the desktop asked.
    Unavailable,
}

/// Something from the global hotkeys, given to the handler of [`GlobalHotkeys::start`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HotkeyEvent {
    /// The hotkey of the action `id` was pressed, whatever application had the keyboard.
    Pressed(String),
    /// The state of every hotkey of the last [`GlobalHotkeys::set`], in its order; sent
    /// again when the user changes them in the desktop's settings (Linux under Wayland).
    Status(Vec<(String, HotkeyStatus)>),
}

/// How global hotkeys work on this system, from [`GlobalHotkeys::support`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HotkeySupport {
    /// The application chooses the combinations (Windows, macOS, Linux under X11).
    Native,
    /// The desktop portal asks the user to confirm the combinations and may change them
    /// (Linux under Wayland: KDE Plasma, GNOME 48 and later, Hyprland…).
    /// `configurable`: the desktop can open its own settings for them
    /// ([`GlobalHotkeys::configure`]).
    Portal {
        /// [`GlobalHotkeys::configure`] opens the desktop's settings.
        configurable: bool,
    },
    /// No global hotkey here (a Wayland desktop without the portal, no display).
    None,
}

/// Global hotkeys: key combinations that reach the application while another one has
/// the keyboard (a game, a browser), to play or pause music without leaving it.
///
/// Uses `RegisterHotKey` on Windows, the Carbon hotkeys on macOS (no accessibility
/// permission needed), key grabs on the root window under X11, and the
/// `org.freedesktop.portal.GlobalShortcuts` desktop portal under Wayland, where the
/// desktop shows the hotkeys to the user and may change them.
///
/// Presses come to the handler on another thread: send them to the interface the way
/// background work is (an [`Inbox`](crate::task::Inbox), a channel and a wake). Dropping
/// the value releases every hotkey.
///
/// ```no_run
/// use karbon_ui::hotkeys::{Binding, GlobalHotkeys, Hotkey, HotkeyEvent};
///
/// let hotkeys = GlobalHotkeys::start("dev.rustmusic.RustMusic", |event| {
///     if let HotkeyEvent::Pressed(id) = event {
///         println!("{id}");
///     }
/// })?;
/// hotkeys.set(vec![Binding::new(
///     "play-pause",
///     "Play or pause",
///     Hotkey::parse("Ctrl+Alt+P").unwrap(),
/// )]);
/// # Ok::<(), karbon_ui::Error>(())
/// ```
pub struct GlobalHotkeys {
    service: native::Service,
}

impl GlobalHotkeys {
    /// How global hotkeys work on this system. Under Wayland it asks the desktop
    /// portal, a short call on the session bus.
    pub fn support() -> HotkeySupport {
        native::support()
    }
    /// Starts the service, with no hotkey yet. `app_id` is the application's identifier
    /// for the desktop (its `.desktop` file name without the extension, like
    /// `dev.rustmusic.RustMusic`): the Linux portal remembers the hotkeys under it.
    /// `Unsupported` when [`support`](Self::support) is [`HotkeySupport::None`].
    pub fn start(
        app_id: &str,
        handler: impl Fn(HotkeyEvent) + Send + Sync + 'static,
    ) -> crate::Result<Self> {
        let handler: Handler = Arc::new(handler);
        Ok(Self {
            service: native::Service::start(app_id, handler)?,
        })
    }
    /// Replaces every hotkey by `bindings` (none to release them all). The outcome comes
    /// later to the handler, as [`HotkeyEvent::Status`]: under Wayland the desktop may
    /// first ask the user.
    pub fn set(&self, bindings: Vec<Binding>) {
        self.service.set(bindings);
    }
    /// Opens the desktop's settings for these hotkeys, where the user changes them
    /// (Linux under Wayland, portal version 2); `false` when the system has no such
    /// settings: the application then lets the user type the combinations itself.
    pub fn configure(&self) -> bool {
        self.service.configure()
    }
}

/// Gestionnaire de l'application, appelé depuis le thread du service.
pub(crate) type Handler = Arc<dyn Fn(HotkeyEvent) + Send + Sync>;
