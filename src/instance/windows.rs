//! Instance unique sous Windows : mutex nommé de la session (`Local\karbon-<clé>`), libéré
//! par le système avec le processus (même planté), et canal nommé propre à l'utilisateur
//! par lequel une seconde instance envoie ses arguments. Elle autorise d'abord la
//! première à passer au premier plan.
use super::claim::{Activate, MAX_MESSAGE, decode, deliver, fnv, this_launch};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::windows::io::FromRawHandle,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, ERROR_PIPE_CONNECTED, GetLastError, HANDLE,
        INVALID_HANDLE_VALUE,
    },
    Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX},
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
        },
        Threading::CreateMutexW,
    },
    UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
};

/// Attente du canal d'une première instance qui démarre à peine, ou occupée.
const TIMEOUT: Duration = Duration::from_secs(2);

/// Mutex et thread du canal de la première instance ; fermés quand la garde est détruite.
pub(super) struct Guard {
    mutex: usize,
    pipe: String,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// `Some` : première instance ; `None` : l'autre a reçu ce lancement.
pub(super) fn claim(stem: &str, on_activate: Activate) -> std::io::Result<Option<Guard>> {
    // Les canaux nommés sont communs à la machine : l'utilisateur les distingue.
    let user = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let pipe = format!(r"\\.\pipe\karbon-{stem}-{:08x}", fnv(&user) as u32);
    let mutex_name = wide(&format!("Local\\karbon-{stem}"));
    // SAFETY : nom terminé par un zéro, attributs par défaut.
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
    if mutex.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY : sans argument ; lue juste après `CreateMutexW`.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // SAFETY : poignée ouverte ci-dessus.
        unsafe { CloseHandle(mutex) };
        let _ = hand_over(&pipe);
        return Ok(None);
    }
    // Premier canal créé ici : prêt avant le retour, refusé s'il existe déjà.
    let first = match create_pipe(&pipe, true) {
        Ok(first) => first,
        Err(error) => {
            // SAFETY : poignée ouverte ci-dessus.
            unsafe { CloseHandle(mutex) };
            return Err(error);
        }
    };
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let (stop, name, first) = (stop.clone(), pipe.clone(), first as usize);
        std::thread::Builder::new()
            .name("karbon-ui-instance".into())
            .spawn(move || listen(&name, first as HANDLE, &stop, &on_activate))?
    };
    Ok(Some(Guard {
        mutex: mutex as usize,
        pipe,
        stop,
        thread: Some(thread),
    }))
}

/// Une instance du canal, en attente d'un client.
fn create_pipe(name: &str, first: bool) -> std::io::Result<HANDLE> {
    let name = wide(name);
    let flags = PIPE_ACCESS_DUPLEX
        | if first {
            FILE_FLAG_FIRST_PIPE_INSTANCE
        } else {
            0
        };
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // SAFETY : nom terminé par un zéro, sécurité par défaut (seul l'utilisateur écrit).
    let pipe = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            flags,
            mode,
            PIPE_UNLIMITED_INSTANCES,
            4096,
            4096,
            0,
            std::ptr::null(),
        )
    };
    if pipe == INVALID_HANDLE_VALUE {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(pipe)
    }
}

/// Seconde instance : premier plan cédé, son message, puis la réponse de la première.
fn hand_over(name: &str) -> std::io::Result<()> {
    let deadline = Instant::now() + TIMEOUT;
    let mut pipe = loop {
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(name)
        {
            Ok(pipe) => break pipe,
            // Canal pas encore créé, ou occupé par une autre seconde instance.
            Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(error),
        }
    };
    // SAFETY : sans pointeur.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    pipe.write_all(this_launch().as_bytes())?;
    let mut reply = String::new();
    BufReader::new(pipe.take(64)).read_line(&mut reply)?;
    if reply.trim() == "ok" {
        Ok(())
    } else {
        Err(std::io::ErrorKind::InvalidData.into())
    }
}

/// Première instance : chaque client est une seconde instance, jusqu'à l'arrêt.
fn listen(name: &str, mut pipe: HANDLE, stop: &AtomicBool, on_activate: &Activate) {
    loop {
        // SAFETY : instance du canal possédée par ce thread ; appel bloquant.
        let connected = unsafe { ConnectNamedPipe(pipe, std::ptr::null_mut()) } != 0
            // SAFETY : sans argument ; client connecté avant l'appel.
            || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;
        // SAFETY : poignée possédée, fermée avec le fichier.
        let mut file = unsafe { std::fs::File::from_raw_handle(pipe) };
        if stop.load(Ordering::Acquire) {
            return;
        }
        if connected
            && let Some((token, arguments)) = decode(BufReader::new((&mut file).take(MAX_MESSAGE)))
        {
            let _ = file.write_all(b"ok\n");
            // Attend que le client ait lu la réponse avant de fermer.
            let _ = file.sync_all();
            drop(file);
            deliver(&token, arguments, on_activate);
        } else {
            drop(file);
        }
        pipe = match create_pipe(name, false) {
            Ok(next) => next,
            Err(_) => return,
        };
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        // Un client réveille l'attente du thread, qui voit l'arrêt.
        let deadline = Instant::now() + TIMEOUT;
        let woken = loop {
            let finished = self.thread.as_ref().is_none_or(JoinHandle::is_finished);
            let opened = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&self.pipe)
                .is_ok();
            if finished || opened {
                break true;
            }
            if Instant::now() >= deadline {
                break false;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        // Jamais réveillé : le thread est laissé à lui-même plutôt que d'attendre sans fin.
        if let Some(thread) = self.thread.take()
            && woken
        {
            let _ = thread.join();
        }
        // SAFETY : poignée ouverte par `claim`, plus utilisée.
        unsafe { CloseHandle(self.mutex as HANDLE) };
    }
}
