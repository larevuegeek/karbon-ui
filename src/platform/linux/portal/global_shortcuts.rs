//! Raccourcis globaux par le portail `org.freedesktop.portal.GlobalShortcuts` (Wayland) :
//! une session (`CreateSession`), les raccourcis proposés avec leur combinaison préférée
//! (`BindShortcuts`, le bureau les montre à l'utilisateur et peut en changer), puis les
//! signaux `Activated` et `ShortcutsChanged`.
//!
//! Le service a son thread et sa connexion au bus de session. L'application s'y annonce
//! d'abord (`org.freedesktop.host.portal.Registry`) : hors bac à sable, c'est ainsi que le
//! bureau sait sous quel nom garder les raccourcis. Changer la liste ferme la session et en
//! ouvre une autre : certains bureaux n'acceptent `BindShortcuts` qu'une fois par session.
use super::file_chooser::{Value, handle_token, request_path, write_options};
use crate::{
    hotkeys::{Binding, Handler, Hotkey, HotkeyEvent, HotkeyStatus},
    platform::linux::{
        ffi::dbus::{Connection, Message, Reader, SIGNAL},
        shell::key_codes,
    },
};
use std::{
    collections::HashMap,
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};

const SERVICE: &str = "org.freedesktop.portal.Desktop";
const OBJECT: &str = "/org/freedesktop/portal/desktop";
const INTERFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST: &str = "org.freedesktop.portal.Request";
const SESSION: &str = "org.freedesktop.portal.Session";
const CALL_TIMEOUT: i32 = 30_000;
/// Intervalle de lecture des changements demandés par l'application.
const POLL: i32 = 200;

/// Version du portail, `None` sans lui (bureau qui ne l'a pas, pas de bus de session).
pub(in crate::platform::linux) fn version() -> Option<u32> {
    let connection = Connection::session()?;
    let mut call = Message::method_call(SERVICE, OBJECT, "org.freedesktop.DBus.Properties", "Get")?;
    call.writer().string(INTERFACE).string("version");
    let reply = connection.request(&call, 2_000).ok()?;
    let mut reader = reply.reader();
    reader.enter()?.u32()
}

/// La combinaison écrite comme l'attend le portail (spécification « shortcuts » de XDG) :
/// `CTRL+ALT+j`.
pub(in crate::platform::linux) fn trigger(hotkey: &Hotkey) -> Option<String> {
    if !hotkey.named() {
        return None;
    }
    let mut text = String::new();
    for (held, name) in [
        (hotkey.control, "CTRL+"),
        (hotkey.alt, "ALT+"),
        (hotkey.shift, "SHIFT+"),
        (hotkey.meta, "LOGO+"),
    ] {
        if held {
            text.push_str(name);
        }
    }
    text.push_str(&key_codes::keysym_name(hotkey.key)?);
    Some(text)
}

enum Command {
    Set(Vec<Binding>),
    Configure,
    Stop,
}

pub(in crate::platform::linux) struct GlobalShortcuts {
    commands: Sender<Command>,
    configurable: bool,
    thread: Option<JoinHandle<()>>,
}

impl GlobalShortcuts {
    pub fn start(app_id: &str, handler: Handler) -> crate::Result<Self> {
        let unsupported = || crate::Error::Unsupported {
            reason: "the desktop has no GlobalShortcuts portal",
        };
        let version = version().ok_or_else(unsupported)?;
        let (commands, received) = mpsc::channel();
        let app_id = app_id.to_owned();
        let (ready, started) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("karbon-hotkeys".into())
            .spawn(move || {
                let Some(connection) = Connection::session() else {
                    let _ = ready.send(false);
                    return;
                };
                let _ = ready.send(true);
                Portal::new(connection, &app_id, handler).run(&received);
            })?;
        if started.recv() != Ok(true) {
            return Err(unsupported());
        }
        Ok(Self {
            commands,
            configurable: version >= 2,
            thread: Some(thread),
        })
    }
    pub fn set(&self, bindings: Vec<Binding>) {
        let _ = self.commands.send(Command::Set(bindings));
    }
    pub fn configure(&self) -> bool {
        self.configurable && self.commands.send(Command::Configure).is_ok()
    }
}

impl Drop for GlobalShortcuts {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Requête en attente de sa réponse : chemins possibles et ce qu'elle fait.
struct Pending {
    paths: [String; 2],
    step: Step,
}
enum Step {
    CreateSession,
    Bind,
}

struct Portal {
    connection: Connection,
    handler: Handler,
    session: Option<String>,
    pending: Option<Pending>,
    /// Liste demandée par l'application.
    bindings: Vec<Binding>,
}

impl Portal {
    fn new(connection: Connection, app_id: &str, handler: Handler) -> Self {
        // Annonce de l'application (portail 1.19 et suivants) ; une erreur (ancien
        // portail, bac à sable) est sans conséquence.
        if !app_id.is_empty()
            && let Some(mut call) = Message::method_call(
                SERVICE,
                OBJECT,
                "org.freedesktop.host.portal.Registry",
                "Register",
            )
        {
            {
                let mut writer = call.writer();
                writer.string(app_id);
                write_options(&mut writer, &[]);
            }
            let _ = connection.request(&call, CALL_TIMEOUT);
        }
        connection.add_match(&format!(
            "type='signal',interface='{REQUEST}',member='Response'"
        ));
        connection.add_match(&format!("type='signal',interface='{INTERFACE}'"));
        Self {
            connection,
            handler,
            session: None,
            pending: None,
            bindings: Vec::new(),
        }
    }
    fn run(mut self, commands: &Receiver<Command>) {
        loop {
            for command in commands.try_iter() {
                match command {
                    Command::Set(bindings) => self.replace(bindings),
                    Command::Configure => self.configure(),
                    Command::Stop => {
                        self.close_session();
                        return;
                    }
                }
            }
            while let Some(message) = self.connection.pop() {
                if message.kind() == SIGNAL {
                    self.signal(&message);
                }
            }
            if !self.connection.wait(POLL) {
                return;
            }
        }
    }
    fn replace(&mut self, bindings: Vec<Binding>) {
        self.close_session();
        self.pending = None;
        self.bindings = bindings;
        if self.bindings.is_empty() {
            (self.handler)(HotkeyEvent::Status(Vec::new()));
            return;
        }
        let token = handle_token();
        let session_token = handle_token();
        let Some(mut call) = Message::method_call(SERVICE, OBJECT, INTERFACE, "CreateSession")
        else {
            return self.unavailable();
        };
        write_options(
            &mut call.writer(),
            &[
                ("handle_token", Value::Text(token.clone())),
                ("session_handle_token", Value::Text(session_token)),
            ],
        );
        self.request(&call, &token, Step::CreateSession);
    }
    /// Envoie `call`, qui crée la requête de jeton `token`, et attend sa réponse.
    fn request(&mut self, call: &Message, token: &str, step: Step) {
        let expected = request_path(&self.connection.unique_name(), token);
        match self.connection.request(call, CALL_TIMEOUT) {
            Ok(reply) => {
                let handle = reply.reader().string().unwrap_or_else(|| expected.clone());
                self.pending = Some(Pending {
                    paths: [handle, expected],
                    step,
                });
            }
            Err(_) => self.unavailable(),
        }
    }
    fn signal(&mut self, message: &Message) {
        let path = message.path();
        match (message.interface().as_str(), message.member().as_str()) {
            (REQUEST, "Response") => {
                let Some(pending) = self.pending.take_if(|p| p.paths.contains(&path)) else {
                    return;
                };
                let mut reader = message.reader();
                let code = reader.u32();
                let results = reader.enter();
                match (pending.step, code, results) {
                    (Step::CreateSession, Some(0), Some(results)) => {
                        match entry(results, "session_handle", |mut v| v.string()) {
                            Some(session) => self.bind(session),
                            None => self.unavailable(),
                        }
                    }
                    (Step::Bind, Some(0), Some(results)) => {
                        let triggers =
                            entry(results, "shortcuts", |mut v| v.enter().map(shortcuts))
                                .unwrap_or_default();
                        self.report(&triggers);
                    }
                    _ => self.unavailable(),
                }
            }
            (INTERFACE, "Activated") => {
                let mut reader = message.reader();
                if reader.string() == self.session
                    && let Some(id) = reader.string()
                {
                    // Horodatage, puis le jeton qui permet de passer au premier plan.
                    reader.skip();
                    if let Some(options) = reader.enter()
                        && let Some(token) = entry(options, "activation_token", |mut v| v.string())
                    {
                        crate::instance::keep_activation_token(&token);
                    }
                    (self.handler)(HotkeyEvent::Pressed(id));
                }
            }
            (INTERFACE, "ShortcutsChanged") => {
                let mut reader = message.reader();
                if reader.string() == self.session
                    && let Some(list) = reader.enter()
                {
                    self.report(&shortcuts(list));
                }
            }
            _ => {}
        }
    }
    /// Propose la liste dans la session ouverte.
    fn bind(&mut self, session: String) {
        self.session = Some(session.clone());
        let token = handle_token();
        let Some(mut call) = Message::method_call(SERVICE, OBJECT, INTERFACE, "BindShortcuts")
        else {
            return self.unavailable();
        };
        {
            let mut writer = call.writer();
            writer.path(&session).open(b'a', Some("(sa{sv})"));
            for binding in &self.bindings {
                let mut options = vec![("description", Value::Text(binding.description.clone()))];
                if let Some(trigger) = trigger(&binding.hotkey) {
                    options.push(("preferred_trigger", Value::Text(trigger)));
                }
                writer.open(b'r', None).string(&binding.id);
                write_options(&mut writer, &options);
                writer.close();
            }
            writer.close().string("");
            write_options(&mut writer, &[("handle_token", Value::Text(token.clone()))]);
        }
        self.request(&call, &token, Step::Bind);
    }
    /// L'état de chaque raccourci demandé, d'après les combinaisons retenues par le bureau.
    fn report(&self, triggers: &HashMap<String, String>) {
        let status = self
            .bindings
            .iter()
            .map(|binding| {
                let status = match triggers.get(&binding.id) {
                    Some(trigger) => HotkeyStatus::Active {
                        trigger: (!trigger.is_empty()).then(|| trigger.clone()),
                    },
                    None => HotkeyStatus::Unavailable,
                };
                (binding.id.clone(), status)
            })
            .collect();
        (self.handler)(HotkeyEvent::Status(status));
    }
    fn unavailable(&self) {
        self.report(&HashMap::new());
    }
    /// Réglages du bureau pour ces raccourcis (portail version 2).
    fn configure(&self) {
        let Some(session) = &self.session else {
            return;
        };
        if let Some(mut call) =
            Message::method_call(SERVICE, OBJECT, INTERFACE, "ConfigureShortcuts")
        {
            {
                let mut writer = call.writer();
                writer.path(session).string("");
                write_options(&mut writer, &[]);
            }
            self.connection.send(&call);
            self.connection.flush();
        }
    }
    fn close_session(&mut self) {
        if let Some(session) = self.session.take()
            && let Some(call) = Message::method_call(SERVICE, &session, SESSION, "Close")
        {
            self.connection.send(&call);
            self.connection.flush();
        }
    }
}

/// La valeur de `key` dans un dictionnaire `a{sv}`, lue par `read` dans sa variante.
fn entry<T>(
    mut dictionary: Reader<'_>,
    key: &str,
    read: impl Fn(Reader<'_>) -> Option<T>,
) -> Option<T> {
    while let Some(mut pair) = dictionary.enter() {
        if pair.string().as_deref() == Some(key) {
            return read(pair.enter()?);
        }
    }
    None
}

/// Liste `a(sa{sv})` des raccourcis retenus : identifiant et combinaison décrite.
fn shortcuts(mut list: Reader<'_>) -> HashMap<String, String> {
    let mut found = HashMap::new();
    while let Some(mut shortcut) = list.enter() {
        let Some(id) = shortcut.string() else {
            continue;
        };
        let trigger = shortcut
            .enter()
            .and_then(|options| entry(options, "trigger_description", |mut v| v.string()))
            .unwrap_or_default();
        found.insert(id, trigger);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::runtime::KeyCode;

    #[test]
    fn triggers_follow_the_shortcuts_specification() {
        let hotkey = Hotkey::new(KeyCode::J).control().alt();
        assert_eq!(trigger(&hotkey).as_deref(), Some("CTRL+ALT+j"));
        let hotkey = Hotkey::new(KeyCode::F9).meta().shift();
        assert_eq!(trigger(&hotkey).as_deref(), Some("SHIFT+LOGO+F9"));
        assert_eq!(trigger(&Hotkey::new(KeyCode::Unidentified)), None);
    }
}
