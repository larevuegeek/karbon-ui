//! Raccourcis globaux sous macOS : hotkeys Carbon (`RegisterEventHotKey`), sans
//! autorisation d'accessibilité. Carbon n'accepte ses appels que sur le thread principal :
//! chaque changement y est envoyé par la file principale de libdispatch, servie par la
//! boucle d'AppKit ; les appuis y arrivent par le gestionnaire d'événements de
//! l'application.
//!
//! Depuis macOS 15, une combinaison tenue avec Option seule (ou Option et Maj) est
//! refusée par le système : elle revient `Unavailable`.
use super::keycodes;
use crate::hotkeys::{Binding, Handler, HotkeyEvent, HotkeyStatus, HotkeySupport};
use std::{
    cell::RefCell,
    ffi::c_void,
    sync::atomic::{AtomicU64, Ordering},
};

#[repr(C)]
#[derive(Clone, Copy)]
struct EventHotKeyId {
    signature: u32,
    id: u32,
}
#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}
type EventHandler = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: EventHandler,
        count: usize,
        list: *const EventTypeSpec,
        data: *mut c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn GetEventParameter(
        event: *mut c_void,
        name: u32,
        kind: u32,
        actual_kind: *mut u32,
        size: usize,
        actual_size: *mut usize,
        data: *mut c_void,
    ) -> i32;
    fn RegisterEventHotKey(
        code: u32,
        modifiers: u32,
        id: EventHotKeyId,
        target: *mut c_void,
        options: u32,
        out: *mut *mut c_void,
    ) -> i32;
    fn UnregisterEventHotKey(hotkey: *mut c_void) -> i32;
    fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> *mut c_void;
    fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *mut c_void;
    static kTISPropertyUnicodeKeyLayoutData: *const c_void;
    fn UCKeyTranslate(
        layout: *const c_void,
        code: u16,
        action: u16,
        modifiers: u32,
        keyboard_type: u32,
        options: u32,
        dead_key_state: *mut u32,
        max_length: usize,
        length: *mut usize,
        characters: *mut u16,
    ) -> i32;
    fn LMGetKbdType() -> u8;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
    fn CFRelease(value: *const c_void);
}
unsafe extern "C" {
    static _dispatch_main_q: u8;
    fn dispatch_async_f(
        queue: *const c_void,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
}

/// Quatre caractères en entier (`OSType`).
const fn four(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}
const SIGNATURE: u32 = four(b"KRBN");
const KEYBOARD_CLASS: u32 = four(b"keyb");
const HOTKEY_PRESSED: u32 = 5;
const DIRECT_OBJECT: u32 = four(b"----");
const HOTKEY_ID_TYPE: u32 = four(b"hkid");
/// `eventHotKeyExistsErr` : combinaison déjà prise par une autre application.
const HOTKEY_EXISTS: i32 = -9878;
const COMMAND: u32 = 1 << 8;
const SHIFT: u32 = 1 << 9;
const OPTION: u32 = 1 << 11;
const CONTROL: u32 = 1 << 12;

/// État du thread principal : gestionnaire du service courant et raccourcis enregistrés.
#[derive(Default)]
struct State {
    service: u64,
    handler: Option<Handler>,
    installed: bool,
    registered: Vec<(u32, *mut c_void, String)>,
}
thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

pub(crate) fn support() -> HotkeySupport {
    HotkeySupport::Native
}

pub(crate) struct Service {
    id: u64,
}

impl Service {
    pub fn start(_app_id: &str, handler: Handler) -> crate::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        on_main(move || {
            STATE.with_borrow_mut(|state| {
                release(state);
                state.service = id;
                state.handler = Some(handler);
                if !state.installed {
                    let spec = EventTypeSpec {
                        class: KEYBOARD_CLASS,
                        kind: HOTKEY_PRESSED,
                    };
                    // SAFETY : cible de l'application, gestionnaire statique, une seule
                    // spécification lue pendant l'appel.
                    let status = unsafe {
                        InstallEventHandler(
                            GetApplicationEventTarget(),
                            pressed,
                            1,
                            &spec,
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                        )
                    };
                    state.installed = status == 0;
                }
            });
        });
        Ok(Self { id })
    }
    pub fn set(&self, bindings: Vec<Binding>) {
        let id = self.id;
        on_main(move || {
            let (handler, status) = STATE.with_borrow_mut(|state| {
                if state.service != id {
                    return (None, Vec::new());
                }
                release(state);
                let status = register(state, &bindings);
                (state.handler.clone(), status)
            });
            if let Some(handler) = handler {
                handler(HotkeyEvent::Status(status));
            }
        });
    }
    pub fn configure(&self) -> bool {
        false
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let id = self.id;
        on_main(move || {
            STATE.with_borrow_mut(|state| {
                if state.service == id {
                    release(state);
                    state.handler = None;
                }
            });
        });
    }
}

fn register(state: &mut State, bindings: &[Binding]) -> Vec<(String, HotkeyStatus)> {
    let layout = Layout::current();
    bindings
        .iter()
        .enumerate()
        .map(|(i, binding)| {
            let hotkey = binding.hotkey;
            let code = hotkey
                .named()
                .then(|| keycodes::virtual_key(hotkey.key, |code| layout.as_ref()?.character(code)))
                .flatten();
            let status = match code {
                None => HotkeyStatus::Unavailable,
                Some(code) => {
                    let mut modifiers = 0;
                    for (held, flag) in [
                        (hotkey.control, CONTROL),
                        (hotkey.alt, OPTION),
                        (hotkey.shift, SHIFT),
                        (hotkey.meta, COMMAND),
                    ] {
                        if held {
                            modifiers |= flag;
                        }
                    }
                    let number = i as u32 + 1;
                    let id = EventHotKeyId {
                        signature: SIGNATURE,
                        id: number,
                    };
                    let mut reference = std::ptr::null_mut();
                    // SAFETY : thread principal ; cible de l'application ; sortie locale.
                    let result = unsafe {
                        RegisterEventHotKey(
                            u32::from(code),
                            modifiers,
                            id,
                            GetApplicationEventTarget(),
                            0,
                            &mut reference,
                        )
                    };
                    match result {
                        0 => {
                            state
                                .registered
                                .push((number, reference, binding.id.clone()));
                            HotkeyStatus::Active { trigger: None }
                        }
                        HOTKEY_EXISTS => HotkeyStatus::Taken,
                        _ => HotkeyStatus::Unavailable,
                    }
                }
            };
            (binding.id.clone(), status)
        })
        .collect()
}

fn release(state: &mut State) {
    for (_, reference, _) in state.registered.drain(..) {
        // SAFETY : raccourci enregistré par `register`, sur le thread principal.
        unsafe { UnregisterEventHotKey(reference) };
    }
}

/// Gestionnaire Carbon : un raccourci de l'application a été pressé.
extern "C" fn pressed(_call: *mut c_void, event: *mut c_void, _data: *mut c_void) -> i32 {
    let mut id = EventHotKeyId {
        signature: 0,
        id: 0,
    };
    // SAFETY : événement de raccourci ; sortie locale de la taille annoncée.
    let status = unsafe {
        GetEventParameter(
            event,
            DIRECT_OBJECT,
            HOTKEY_ID_TYPE,
            std::ptr::null_mut(),
            size_of::<EventHotKeyId>(),
            std::ptr::null_mut(),
            (&raw mut id).cast(),
        )
    };
    if status != 0 || id.signature != SIGNATURE {
        return status;
    }
    let found = STATE.with_borrow(|state| {
        let action = state
            .registered
            .iter()
            .find(|(n, _, _)| *n == id.id)?
            .2
            .clone();
        Some((state.handler.clone()?, action))
    });
    if let Some((handler, action)) = found {
        handler(HotkeyEvent::Pressed(action));
    }
    0
}

/// Disposition du clavier active (latine) : le caractère de chaque code de touche.
struct Layout {
    source: *mut c_void,
    data: *const c_void,
}
impl Layout {
    fn current() -> Option<Self> {
        // SAFETY : thread principal ; source possédée, rendue par `Drop`.
        let source = unsafe { TISCopyCurrentASCIICapableKeyboardLayoutInputSource() };
        if source.is_null() {
            return None;
        }
        // SAFETY : source valide ; donnée possédée par la source.
        let data = unsafe { TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) };
        let layout = Self { source, data };
        (!data.is_null()).then_some(layout)
    }
    /// Caractère de la touche `code` sans modificateur.
    fn character(&self, code: u16) -> Option<char> {
        let mut dead = 0;
        let mut length = 0;
        let mut characters = [0u16; 4];
        // SAFETY : disposition valide tant que `self` vit ; tampon local de 4 unités.
        let status = unsafe {
            UCKeyTranslate(
                CFDataGetBytePtr(self.data).cast(),
                code,
                3, // kUCKeyActionDisplay
                0,
                u32::from(LMGetKbdType()),
                1, // kUCKeyTranslateNoDeadKeysMask
                &mut dead,
                characters.len(),
                &mut length,
                characters.as_mut_ptr(),
            )
        };
        if status != 0 || length != 1 {
            return None;
        }
        char::from_u32(u32::from(characters[0]))
    }
}
impl Drop for Layout {
    fn drop(&mut self) {
        // SAFETY : source copiée par `current`.
        unsafe { CFRelease(self.source) };
    }
}

/// Exécute `work` sur le thread principal, par la file principale de libdispatch.
fn on_main(work: impl FnOnce() + Send + 'static) {
    extern "C" fn run(context: *mut c_void) {
        // SAFETY : boîte déposée par `on_main`, reprise une seule fois.
        let work = unsafe { Box::from_raw(context.cast::<Box<dyn FnOnce() + Send>>()) };
        work();
    }
    let work: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(work));
    // SAFETY : file principale du processus ; contexte rendu à `run`.
    unsafe {
        dispatch_async_f(
            (&raw const _dispatch_main_q).cast(),
            Box::into_raw(work).cast(),
            run,
        );
    }
}
