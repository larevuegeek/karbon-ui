//! Raccourcis globaux sous Windows : `RegisterHotKey` sur un thread à lui, sans fenêtre.
//! Windows dépose `WM_HOTKEY` dans la file de ce thread ; les changements de liste y
//! arrivent par un canal, signalés par `WM_APP` (`PostThreadMessageW`).
use crate::hotkeys::{Binding, Handler, HotkeyEvent, HotkeyStatus, HotkeySupport};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};
use windows_sys::Win32::{
    Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, GetLastError},
    System::Threading::{GetCurrentProcessId, GetCurrentThreadId},
    UI::{
        Input::KeyboardAndMouse::{
            MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey,
            UnregisterHotKey,
        },
        WindowsAndMessaging::{
            AllowSetForegroundWindow, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW,
            PostThreadMessageW, WM_APP, WM_HOTKEY, WM_USER,
        },
    },
};

enum Command {
    Set(Vec<Binding>),
    Stop,
}

pub(crate) fn support() -> HotkeySupport {
    HotkeySupport::Native
}

pub(crate) struct Service {
    thread_id: u32,
    commands: Sender<Command>,
    thread: Option<JoinHandle<()>>,
}

impl Service {
    pub fn start(_app_id: &str, handler: Handler) -> crate::Result<Self> {
        let (commands, received) = mpsc::channel();
        let (ready, thread_id) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("karbon-hotkeys".into())
            .spawn(move || run(&received, &ready, &handler))?;
        let thread_id = thread_id.recv().map_err(|_| crate::Error::Unsupported {
            reason: "the global hotkeys thread stopped",
        })?;
        Ok(Self {
            thread_id,
            commands,
            thread: Some(thread),
        })
    }
    pub fn set(&self, bindings: Vec<Binding>) {
        self.send(Command::Set(bindings));
    }
    pub fn configure(&self) -> bool {
        false
    }
    fn send(&self, command: Command) {
        if self.commands.send(command).is_ok() {
            // SAFETY : message sans pointeur vers un thread dont la file existe.
            unsafe { PostThreadMessageW(self.thread_id, WM_APP, 0, 0) };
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

/// Boucle du thread : file de messages, raccourcis enregistrés (numéro, action).
fn run(commands: &Receiver<Command>, ready: &Sender<u32>, handler: &Handler) {
    // SAFETY : structure locale ; `PeekMessageW` crée la file du thread avant tout envoi.
    let mut message: MSG = unsafe { std::mem::zeroed() };
    unsafe {
        PeekMessageW(
            &mut message,
            std::ptr::null_mut(),
            WM_USER,
            WM_USER,
            PM_NOREMOVE,
        )
    };
    // SAFETY : sans argument.
    if ready.send(unsafe { GetCurrentThreadId() }).is_err() {
        return;
    }
    let mut active: Vec<(i32, String)> = Vec::new();
    // SAFETY : structure locale ; messages du thread seulement.
    while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
        match message.message {
            WM_HOTKEY => {
                let number = message.wParam as i32;
                if let Some((_, id)) = active.iter().find(|(n, _)| *n == number) {
                    // Windows accorde le premier plan à ce seul thread : étendu au processus,
                    // pour qu'un raccourci puisse ramener la fenêtre (`WindowChange::Focus`).
                    // SAFETY : identifiant de ce processus ; aucun pointeur.
                    unsafe { AllowSetForegroundWindow(GetCurrentProcessId()) };
                    handler(HotkeyEvent::Pressed(id.clone()));
                }
            }
            WM_APP => {
                for command in commands.try_iter() {
                    release(&mut active);
                    match command {
                        Command::Set(bindings) => {
                            let status = register(&bindings, &mut active);
                            handler(HotkeyEvent::Status(status));
                        }
                        Command::Stop => return,
                    }
                }
            }
            _ => {}
        }
    }
    release(&mut active);
}

fn register(bindings: &[Binding], active: &mut Vec<(i32, String)>) -> Vec<(String, HotkeyStatus)> {
    bindings
        .iter()
        .enumerate()
        .map(|(i, binding)| {
            let number = i as i32 + 1;
            let hotkey = binding.hotkey;
            let code = hotkey
                .named()
                .then(|| super::events::virtual_key(hotkey.key))
                .flatten();
            let status = match code {
                None => HotkeyStatus::Unavailable,
                Some(vk) => {
                    let mut modifiers = MOD_NOREPEAT;
                    for (held, flag) in [
                        (hotkey.control, MOD_CONTROL),
                        (hotkey.alt, MOD_ALT),
                        (hotkey.shift, MOD_SHIFT),
                        (hotkey.meta, MOD_WIN),
                    ] {
                        if held {
                            modifiers |= flag;
                        }
                    }
                    // SAFETY : raccourci du thread (sans fenêtre), numéro propre.
                    if unsafe {
                        RegisterHotKey(std::ptr::null_mut(), number, modifiers, u32::from(vk))
                    } != 0
                    {
                        active.push((number, binding.id.clone()));
                        HotkeyStatus::Active { trigger: None }
                    } else if unsafe { GetLastError() } == ERROR_HOTKEY_ALREADY_REGISTERED {
                        HotkeyStatus::Taken
                    } else {
                        HotkeyStatus::Unavailable
                    }
                }
            };
            (binding.id.clone(), status)
        })
        .collect()
}

fn release(active: &mut Vec<(i32, String)>) {
    for (number, _) in active.drain(..) {
        // SAFETY : raccourci enregistré par ce thread.
        unsafe { UnregisterHotKey(std::ptr::null_mut(), number) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hotkeys::Hotkey, ui::runtime::KeyCode};
    use std::{sync::Arc, time::Duration};

    #[test]
    fn a_hotkey_is_registered_and_a_second_use_is_taken() {
        let (sender, events) = mpsc::channel();
        let sender = std::sync::Mutex::new(sender);
        let service = Service::start(
            "",
            Arc::new(move |event| {
                let _ = sender.lock().unwrap().send(event);
            }),
        )
        .unwrap();
        // Combinaison que rien n'utilise : Ctrl+Alt+Maj+Win+F24.
        let hotkey = Hotkey::new(KeyCode::F24).control().alt().shift().meta();
        service.set(vec![
            Binding::new("first", "First", hotkey),
            Binding::new("second", "Second", hotkey),
            Binding::new("unknown", "Unknown", Hotkey::new(KeyCode::Unidentified)),
        ]);
        let event = events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(
            event,
            HotkeyEvent::Status(vec![
                ("first".into(), HotkeyStatus::Active { trigger: None }),
                ("second".into(), HotkeyStatus::Taken),
                ("unknown".into(), HotkeyStatus::Unavailable),
            ])
        );
        service.set(Vec::new());
        assert_eq!(
            events.recv_timeout(Duration::from_secs(5)).unwrap(),
            HotkeyEvent::Status(Vec::new())
        );
    }
}
