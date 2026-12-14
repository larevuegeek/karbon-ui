//! Instance unique sous Linux et macOS : socket Unix `karbon-<clé>.sock` dans le dossier
//! d'exécution de l'utilisateur, prise sous un verrou `flock` (deux lancements simultanés
//! ne s'y trompent pas). Un socket qui ne répond plus (instance plantée) est remplacé.
use super::claim::{Activate, MAX_MESSAGE, decode, deliver, this_launch};
use std::{
    io::{Read, Write},
    os::{
        fd::AsRawFd,
        unix::net::{UnixListener, UnixStream},
    },
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};

/// Attente d'une réponse de l'autre instance.
const TIMEOUT: Duration = Duration::from_secs(2);

/// Socket écouté par la première instance ; retiré quand la garde est détruite.
pub(super) struct Guard {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// `Some` : première instance ; `None` : l'autre a été prévenue.
pub(super) fn claim(stem: &str, on_activate: Activate) -> std::io::Result<Option<Guard>> {
    let folder = runtime_folder();
    // Chemin d'un socket : 104 octets au plus (macOS) ; l'empreinte seule sinon.
    let mut path = folder.join(format!("karbon-{stem}.sock"));
    if path.as_os_str().len() > 100 {
        let hash = stem.rsplit('-').next().unwrap_or(stem);
        path = folder.join(format!("karbon-{hash}.sock"));
    }
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(format!("karbon-{stem}.lock")))?;
    // SAFETY : descripteur ouvert ci-dessus, verrou libéré à sa fermeture.
    unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) };
    // Connexion acceptée : une instance vit, même si elle tarde à répondre.
    if let Ok(stream) = UnixStream::connect(&path) {
        let _ = hand_over(stream);
        return Ok(None);
    }
    // Aucune instance ne répond : socket orphelin d'un plantage, ou absent.
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    drop(lock);
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let stop = stop.clone();
        std::thread::Builder::new()
            .name("karbon-ui-instance".into())
            .spawn(move || listen(&listener, &stop, &on_activate))?
    };
    Ok(Some(Guard {
        path,
        stop,
        thread: Some(thread),
    }))
}

/// Dossier privé de l'utilisateur : `XDG_RUNTIME_DIR` (Linux), sinon le dossier temporaire
/// (propre à l'utilisateur sous macOS ; sous Linux, l'identifiant le distingue).
fn runtime_folder() -> PathBuf {
    if let Some(folder) = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|f| f.is_dir())
    {
        return folder;
    }
    let temp = std::env::temp_dir();
    if cfg!(target_os = "linux") {
        // SAFETY : sans argument ni effet de bord.
        let uid = unsafe { libc::getuid() };
        let folder = temp.join(format!("karbon-{uid}"));
        if std::fs::create_dir_all(&folder).is_ok() {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700));
            return folder;
        }
    }
    temp
}

/// Seconde instance : son message, puis la réponse de la première.
fn hand_over(mut stream: UnixStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(this_launch().as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut reply = String::new();
    (&mut stream).take(MAX_MESSAGE).read_to_string(&mut reply)?;
    if reply.trim() == "ok" {
        Ok(())
    } else {
        Err(std::io::ErrorKind::InvalidData.into())
    }
}

/// Première instance : chaque connexion est une seconde instance, jusqu'à l'arrêt.
fn listen(listener: &UnixListener, stop: &AtomicBool, on_activate: &Activate) {
    for stream in listener.incoming() {
        if stop.load(Ordering::Acquire) {
            break;
        }
        let Ok(mut stream) = stream else {
            continue;
        };
        let _ = stream.set_read_timeout(Some(TIMEOUT));
        let _ = stream.set_write_timeout(Some(TIMEOUT));
        let reader = std::io::BufReader::new((&mut stream).take(MAX_MESSAGE));
        let Some((token, arguments)) = decode(reader) else {
            continue;
        };
        let _ = stream.write_all(b"ok\n");
        deliver(&token, arguments, on_activate);
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        // Réveille l'attente du thread, qui voit l'arrêt ; sans réveil, il est laissé.
        if UnixStream::connect(&self.path).is_ok()
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
        let _ = std::fs::remove_file(&self.path);
    }
}
