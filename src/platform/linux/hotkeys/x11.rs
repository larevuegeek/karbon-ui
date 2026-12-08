//! Raccourcis globaux sous X11 : chaque combinaison est saisie sur la fenêtre racine
//! (`GrabKey`) par une connexion et un thread à eux. La saisie vaut pour un code de touche
//! et un état exact des modificateurs : elle est faite aussi avec Verr. Maj et Verr. Num.,
//! sinon le raccourci se tairait quand l'un d'eux est actif. Un `BadAccess` dit que
//! l'appareil est déjà saisi par une autre application.
use super::super::{
    ffi::xcb::{Xcb, xcb, xcb_connection_t, xcb_generic_event_t, xcb_key_press_event_t},
    shell::key_codes,
};
use crate::hotkeys::{Binding, Handler, HotkeyEvent, HotkeyStatus};
use std::{
    os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd},
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};

const KEY_PRESS: u8 = 2;
const MAPPING_NOTIFY: u8 = 34;
/// Erreur `BadAccess` : la combinaison est saisie par un autre client.
const BAD_ACCESS: u8 = 10;
const GRAB_MODE_ASYNC: u8 = 1;
const SHIFT: u16 = 1;
const LOCK: u16 = 2;
const CONTROL: u16 = 4;
const MOD1: u16 = 8;
const MOD4: u16 = 64;
/// Symbole `Num_Lock`.
const NUM_LOCK: u32 = 0xff7f;

enum Command {
    Set(Vec<Binding>),
    Stop,
}

pub(super) struct Service {
    commands: Sender<Command>,
    wake: OwnedFd,
    thread: Option<JoinHandle<()>>,
}

impl Service {
    pub fn start(handler: Handler) -> crate::Result<Self> {
        let unsupported = |reason| crate::Error::Unsupported { reason };
        let library = xcb().ok_or(unsupported("libxcb.so.1 is missing"))?;
        let connection = Connection::open(library).ok_or(unsupported("no X11 display"))?;
        // SAFETY : descripteur neuf, possédé par le service.
        let wake = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if wake < 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        // SAFETY : descripteur ouvert ci-dessus.
        let wake = unsafe { OwnedFd::from_raw_fd(wake) };
        let (commands, received) = mpsc::channel();
        let wake_fd = wake.as_raw_fd();
        let thread = std::thread::Builder::new()
            .name("karbon-hotkeys".into())
            .spawn(move || connection.run(&received, wake_fd, &handler))?;
        Ok(Self {
            commands,
            wake,
            thread: Some(thread),
        })
    }
    pub fn set(&self, bindings: Vec<Binding>) {
        self.send(Command::Set(bindings));
    }
    fn send(&self, command: Command) {
        if self.commands.send(command).is_ok() {
            let one = 1u64;
            // SAFETY : écriture de 8 octets dans l'eventfd du service.
            unsafe { libc::write(self.wake.as_raw_fd(), (&raw const one).cast(), 8) };
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.send(Command::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Une saisie faite : code de touche, modificateurs demandés, action.
struct Grab {
    keycode: u8,
    modifiers: u16,
    id: String,
}

struct Connection {
    library: &'static Xcb,
    raw: *mut xcb_connection_t,
    root: u32,
    min_keycode: u8,
    max_keycode: u8,
    /// Symboles par code de touche, depuis `min_keycode`, `per` colonnes chacun.
    keysyms: Vec<u32>,
    per: usize,
    num_lock: u16,
    grabs: Vec<Grab>,
    bindings: Vec<Binding>,
}
// SAFETY : la connexion n'est utilisée que par le thread du service, qui la reçoit
// entière.
unsafe impl Send for Connection {}

impl Connection {
    fn open(library: &'static Xcb) -> Option<Self> {
        let mut screen = 0;
        // SAFETY : affichage par défaut ; numéro d'écran écrit dans une sortie locale.
        let raw = unsafe { (library.xcb_connect)(std::ptr::null(), &mut screen) };
        if raw.is_null() || unsafe { (library.xcb_connection_has_error)(raw) } != 0 {
            if !raw.is_null() {
                // SAFETY : connexion ouverte ci-dessus.
                unsafe { (library.xcb_disconnect)(raw) };
            }
            return None;
        }
        // SAFETY : connexion valide ; description possédée par la connexion.
        let setup = unsafe { &*(library.xcb_get_setup)(raw) };
        // SAFETY : itérateur sur les écrans de la description.
        let mut screens = unsafe { (library.xcb_setup_roots_iterator)(setup) };
        for _ in 0..screen.max(0) {
            // SAFETY : itérateur valide.
            unsafe { (library.xcb_screen_next)(&mut screens) };
        }
        if screens.data.is_null() || screens.rem <= 0 {
            // SAFETY : connexion ouverte ci-dessus.
            unsafe { (library.xcb_disconnect)(raw) };
            return None;
        }
        // SAFETY : écran courant de l'itérateur.
        let root = unsafe { (*screens.data).root };
        let mut connection = Self {
            library,
            raw,
            root,
            min_keycode: setup.min_keycode,
            max_keycode: setup.max_keycode,
            keysyms: Vec::new(),
            per: 0,
            num_lock: 16,
            grabs: Vec::new(),
            bindings: Vec::new(),
        };
        connection.read_mapping();
        Some(connection)
    }
    /// Boucle du thread : changements de liste, appuis, disposition modifiée.
    fn run(mut self, commands: &Receiver<Command>, wake: RawFd, handler: &Handler) {
        // SAFETY : connexion valide.
        let fd = unsafe { (self.library.xcb_get_file_descriptor)(self.raw) };
        loop {
            let mut fds = [
                libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: wake,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            // SAFETY : deux descripteurs locaux.
            unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) };
            let mut count = 0u64;
            // SAFETY : lecture de 8 octets dans l'eventfd (non bloquant).
            unsafe { libc::read(wake, (&raw mut count).cast(), 8) };
            for command in commands.try_iter() {
                match command {
                    Command::Set(bindings) => {
                        self.bindings = bindings;
                        let status = self.grab_all();
                        handler(HotkeyEvent::Status(status));
                    }
                    Command::Stop => {
                        self.release();
                        return;
                    }
                }
            }
            loop {
                // SAFETY : connexion valide ; événement possédé, libéré ci-dessous.
                let event = unsafe { (self.library.xcb_poll_for_event)(self.raw) };
                if event.is_null() {
                    break;
                }
                self.event(event, handler);
                // SAFETY : événement alloué par XCB.
                unsafe { libc::free(event.cast()) };
            }
            // SAFETY : connexion valide.
            if unsafe { (self.library.xcb_connection_has_error)(self.raw) } != 0 {
                return;
            }
        }
    }
    fn event(&mut self, event: *mut xcb_generic_event_t, handler: &Handler) {
        // SAFETY : événement valide de 32 octets au moins.
        match unsafe { (*event).response_type } & 0x7f {
            KEY_PRESS => {
                // SAFETY : événement `KeyPress`.
                let key = unsafe { &*event.cast::<xcb_key_press_event_t>() };
                let modifiers = key.state & 0xff & !(LOCK | self.num_lock);
                if let Some(grab) = self
                    .grabs
                    .iter()
                    .find(|g| g.keycode == key.detail && g.modifiers == modifiers)
                {
                    handler(HotkeyEvent::Pressed(grab.id.clone()));
                }
            }
            MAPPING_NOTIFY => {
                // Disposition changée : les codes des symboles aussi.
                self.read_mapping();
                handler(HotkeyEvent::Status(self.grab_all()));
            }
            _ => {}
        }
    }
    /// Lit les symboles de chaque code de touche et le modificateur de Verr. Num.
    fn read_mapping(&mut self) {
        let library = self.library;
        let count = self
            .max_keycode
            .saturating_sub(self.min_keycode)
            .saturating_add(1);
        // SAFETY : connexion valide ; réponse possédée, libérée ci-dessous.
        unsafe {
            let cookie = (library.xcb_get_keyboard_mapping)(self.raw, self.min_keycode, count);
            let reply =
                (library.xcb_get_keyboard_mapping_reply)(self.raw, cookie, std::ptr::null_mut());
            if !reply.is_null() {
                let length = (library.xcb_get_keyboard_mapping_keysyms_length)(reply).max(0);
                let keysyms = (library.xcb_get_keyboard_mapping_keysyms)(reply);
                self.per = usize::from((*reply).per_item);
                self.keysyms = std::slice::from_raw_parts(keysyms, length as usize).to_vec();
                libc::free(reply.cast());
            }
            let cookie = (library.xcb_get_modifier_mapping)(self.raw);
            let reply =
                (library.xcb_get_modifier_mapping_reply)(self.raw, cookie, std::ptr::null_mut());
            if !reply.is_null() {
                let length = (library.xcb_get_modifier_mapping_keycodes_length)(reply).max(0);
                let per = usize::from((*reply).per_item).max(1);
                let keycodes = std::slice::from_raw_parts(
                    (library.xcb_get_modifier_mapping_keycodes)(reply),
                    length as usize,
                );
                let num_lock = self.keycode_of(NUM_LOCK);
                if let Some(index) = keycodes
                    .iter()
                    .position(|k| *k != 0 && Some(*k) == num_lock)
                {
                    self.num_lock = 1 << (index / per).min(7);
                }
                libc::free(reply.cast());
            }
        }
    }
    /// Le code de touche qui donne `sym`, la colonne sans Maj d'abord (le chiffre d'un
    /// clavier français est dans la colonne avec Maj).
    fn keycode_of(&self, sym: u32) -> Option<u8> {
        if self.per == 0 {
            return None;
        }
        let upper = if (0x61..=0x7a).contains(&sym) {
            sym - 0x20
        } else {
            sym
        };
        (0..self.per.min(4)).find_map(|column| {
            self.keysyms
                .chunks(self.per)
                .position(|syms| syms.get(column).is_some_and(|s| *s == sym || *s == upper))
                .and_then(|i| u8::try_from(i + usize::from(self.min_keycode)).ok())
        })
    }
    /// Saisit toutes les combinaisons de `bindings` ; l'état de chacune.
    fn grab_all(&mut self) -> Vec<(String, HotkeyStatus)> {
        self.release();
        let bindings = std::mem::take(&mut self.bindings);
        let status = bindings
            .iter()
            .map(|binding| (binding.id.clone(), self.grab(binding)))
            .collect();
        self.bindings = bindings;
        // SAFETY : connexion valide.
        unsafe { (self.library.xcb_flush)(self.raw) };
        status
    }
    fn grab(&mut self, binding: &Binding) -> HotkeyStatus {
        let hotkey = binding.hotkey;
        let Some(keycode) = hotkey
            .named()
            .then(|| key_codes::keysym(hotkey.key))
            .flatten()
            .and_then(|sym| self.keycode_of(sym))
        else {
            return HotkeyStatus::Unavailable;
        };
        let mut modifiers = 0;
        for (held, flag) in [
            (hotkey.shift, SHIFT),
            (hotkey.control, CONTROL),
            (hotkey.alt, MOD1),
            (hotkey.meta, MOD4),
        ] {
            if held {
                modifiers |= flag;
            }
        }
        let library = self.library;
        let mut error_code = None;
        for ignored in [0, LOCK, self.num_lock, LOCK | self.num_lock] {
            // SAFETY : connexion valide ; erreur possédée, libérée aussitôt.
            unsafe {
                let cookie = (library.xcb_grab_key_checked)(
                    self.raw,
                    1,
                    self.root,
                    modifiers | ignored,
                    keycode,
                    GRAB_MODE_ASYNC,
                    GRAB_MODE_ASYNC,
                );
                let error = (library.xcb_request_check)(self.raw, cookie);
                if !error.is_null() {
                    error_code.get_or_insert((*error).error_code);
                    libc::free(error.cast());
                }
            }
        }
        let grab = Grab {
            keycode,
            modifiers,
            id: binding.id.clone(),
        };
        match error_code {
            None => {
                self.grabs.push(grab);
                HotkeyStatus::Active { trigger: None }
            }
            Some(code) => {
                // Saisies partielles rendues : la combinaison ne marche pas.
                self.ungrab(&grab);
                if code == BAD_ACCESS {
                    HotkeyStatus::Taken
                } else {
                    HotkeyStatus::Unavailable
                }
            }
        }
    }
    fn ungrab(&self, grab: &Grab) {
        for ignored in [0, LOCK, self.num_lock, LOCK | self.num_lock] {
            // SAFETY : connexion valide.
            unsafe {
                (self.library.xcb_ungrab_key)(
                    self.raw,
                    grab.keycode,
                    self.root,
                    grab.modifiers | ignored,
                )
            };
        }
    }
    fn release(&mut self) {
        for grab in std::mem::take(&mut self.grabs) {
            self.ungrab(&grab);
        }
        // SAFETY : connexion valide.
        unsafe { (self.library.xcb_flush)(self.raw) };
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY : connexion ouverte par `open`, rendue une fois.
        unsafe { (self.library.xcb_disconnect)(self.raw) };
    }
}
