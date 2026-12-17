//! Première ou seconde instance, message de la seconde (jeton d'activation, arguments).
use std::io::BufRead;
use std::sync::{Arc, Mutex};

/// Callback run in the first instance, on a background thread, with the arguments of a
/// second launch that handed over to it.
pub(crate) type Activate = Arc<dyn Fn(Vec<String>) + Send + Sync>;

/// Taille d'un message accepté.
pub(super) const MAX_MESSAGE: u64 = 64 * 1024;

/// Outcome of [`SingleInstance::claim`].
#[must_use = "dropping the guard releases the instance"]
pub enum Claim {
    /// This process is the first instance; keep the guard for as long as it runs.
    Primary(SingleInstance),
    /// Another instance runs and has received this launch's arguments: quit now.
    Secondary,
}

/// The first instance of an application, until dropped or [`released`](Self::release).
///
/// ```no_run
/// use karbon_ui::instance::{Claim, SingleInstance};
///
/// # fn main() -> std::io::Result<()> {
/// let _instance = match SingleInstance::claim("com.example.player", |arguments| {
///     // On a background thread: ask the interface to show its window, for example
///     // with `WindowChange::Focus` (on Wayland it then uses the launcher's activation
///     // token, when the compositor supports `xdg-activation`), and act on `arguments`.
/// })? {
///     Claim::Primary(instance) => instance,
///     Claim::Secondary => return Ok(()),
/// };
/// // … run the application …
/// # Ok(())
/// # }
/// ```
///
/// Per user and per `key`: Windows uses a named mutex of the session and a named pipe;
/// Linux and macOS a Unix socket in the runtime folder (`XDG_RUNTIME_DIR`, or the
/// temporary folder), replaced when a crashed instance left it behind. Elsewhere every
/// process is the first one.
pub struct SingleInstance {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    _guard: super::unix::Guard,
    #[cfg(target_os = "windows")]
    _guard: super::windows::Guard,
}

impl SingleInstance {
    /// Become the first instance for `key`, or hand over to the one already running.
    ///
    /// `key` names the application (and, if wanted, its data folder: two keys are two
    /// independent instances). When a later launch claims the same key, it returns
    /// [`Claim::Secondary`] and `on_activate` runs here, on a background thread, with
    /// that launch's command-line arguments (without the program; an argument containing
    /// a line break is left out). On Linux the second launch also passes its launcher's
    /// activation token (`XDG_ACTIVATION_TOKEN`, `DESKTOP_STARTUP_ID`): the next
    /// [`WindowChange::Focus`](crate::window::WindowChange::Focus) uses it. On Windows
    /// it lets this process take the foreground.
    ///
    /// # Errors
    ///
    /// The lock or the channel could not be created (runtime folder not writable, for
    /// instance); the application may then run without the guarantee.
    pub fn claim(
        key: &str,
        on_activate: impl Fn(Vec<String>) + Send + Sync + 'static,
    ) -> std::io::Result<Claim> {
        let stem = file_stem(key);
        let on_activate: Activate = Arc::new(on_activate);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        return Ok(match super::unix::claim(&stem, on_activate)? {
            Some(guard) => Claim::Primary(Self { _guard: guard }),
            None => Claim::Secondary,
        });
        #[cfg(target_os = "windows")]
        return Ok(match super::windows::claim(&stem, on_activate)? {
            Some(guard) => Claim::Primary(Self { _guard: guard }),
            None => Claim::Secondary,
        });
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            let _ = (stem, on_activate);
            Ok(Claim::Primary(Self {}))
        }
    }

    /// Stop being the first instance now, for example before starting a new process of
    /// the application that must become the first one in turn (restart).
    pub fn release(self) {}
}

/// Message de la seconde instance : `activate <n>`, son jeton (ou une ligne vide), puis
/// ses `n` arguments, un par ligne.
pub(super) fn encode(token: &str, arguments: &[String]) -> String {
    let single_line = |s: &&String| !s.contains(['\n', '\r']);
    let token = if token.contains(['\n', '\r']) {
        ""
    } else {
        token
    };
    let arguments: Vec<&String> = arguments.iter().filter(single_line).collect();
    let mut message = format!("activate {}\n{token}\n", arguments.len());
    for argument in arguments {
        message.push_str(argument);
        message.push('\n');
    }
    message
}

/// Jeton et arguments d'un message ; `None` s'il est mal formé ou incomplet.
pub(super) fn decode(reader: impl BufRead) -> Option<(String, Vec<String>)> {
    let mut lines = reader.lines();
    let count: usize = lines
        .next()?
        .ok()?
        .strip_prefix("activate ")?
        .parse()
        .ok()?;
    let token = lines.next()?.ok()?;
    let arguments = lines.take(count).collect::<Result<Vec<_>, _>>().ok()?;
    (arguments.len() == count).then_some((token, arguments))
}

/// Message de ce lancement, envoyé à la première instance.
pub(super) fn this_launch() -> String {
    encode(
        &launch_token().unwrap_or_default(),
        &std::env::args().skip(1).collect::<Vec<_>>(),
    )
}

/// Jeton reçu d'une seconde instance, en attente de la prochaine mise au premier plan.
static TOKEN: Mutex<Option<String>> = Mutex::new(None);

/// Message reçu : jeton gardé (Linux), puis rappel de l'application.
pub(super) fn deliver(token: &str, arguments: Vec<String>, on_activate: &Activate) {
    keep_activation_token(token);
    on_activate(arguments);
}

/// Garde un jeton reçu (seconde instance, raccourci global du portail) pour `Focus`.
pub(crate) fn keep_activation_token(token: &str) {
    let token = token.trim();
    if !token.is_empty() {
        *TOKEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(token.to_owned());
    }
}

/// Jeton d'activation de la dernière seconde instance, retiré (Wayland, `Focus`).
#[cfg(target_os = "linux")]
pub(crate) fn take_activation_token() -> Option<String> {
    TOKEN.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// Jeton de lancement de ce processus (Linux), transmis par la seconde instance.
fn launch_token() -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|token| !token.trim().is_empty())
}

/// Nom de fichier ou d'objet sûr et court pour `key` : caractères simples gardés, puis une
/// empreinte de la clé entière (deux clés proches restent distinctes).
pub(super) fn file_stem(key: &str) -> String {
    let readable: String = key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(32)
        .collect();
    format!("{readable}-{:016x}", fnv(key))
}

/// FNV-1a 64 bits : stable d'une version à l'autre, sans dépendance.
pub(super) fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
