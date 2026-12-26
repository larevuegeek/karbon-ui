//! Ce que la session permet pour garder une fenêtre au-dessus des autres.

/// How a window can be kept above the others, see [`topmost_support`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopmostSupport {
    /// [`WindowChange::Topmost`](super::WindowChange::Topmost) works.
    Direct,
    /// Only the user can do it, from the window menu of the system:
    /// [`WindowAction::WindowMenu`](super::WindowAction::WindowMenu) opens it. The
    /// application is not told what the user chose there.
    WindowMenu,
    /// Neither: the compositor has no window menu.
    None,
}

/// How this session lets a window stay above the others: [`TopmostSupport::Direct`] on
/// Windows, macOS and X11. Under Wayland no protocol lets an application do it, but
/// compositors such as GNOME and KDE offer it in their window menu; known once a window is
/// open, so ask when the button is shown rather than at startup.
#[must_use]
pub fn topmost_support() -> TopmostSupport {
    #[cfg(target_os = "linux")]
    {
        crate::platform::topmost_support()
    }
    #[cfg(not(target_os = "linux"))]
    {
        TopmostSupport::Direct
    }
}
