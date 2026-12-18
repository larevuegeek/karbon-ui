//! Objet `/MenuBar` (interface `com.canonical.dbusmenu`, version 3) : le menu de l'icône,
//! affiché par l'hôte. Racine d'identifiant 0, lignes numérotées par `menu::numbers` ; un
//! clic (`Event` ou `EventGroup`, événement `clicked`) remet `TrayEvent::MenuItem` avec
//! l'identifiant choisi par l'application.
use super::menu::{Value, clicked, numbers, properties as line_properties};
use super::service::{Description, UNKNOWN_METHOD, properties_call, variant};
use crate::{
    platform::linux::ffi::dbus::{Message, Reader, Writer},
    window::{TrayEvent, TrayMenuItem},
};

pub(super) const INTERFACE: &str = "com.canonical.dbusmenu";

pub(super) const INTROSPECTION: &str = "<interface name=\"com.canonical.dbusmenu\">\
    <property name=\"Version\" type=\"u\" access=\"read\"/>\
    <property name=\"TextDirection\" type=\"s\" access=\"read\"/>\
    <property name=\"Status\" type=\"s\" access=\"read\"/>\
    <property name=\"IconThemePath\" type=\"as\" access=\"read\"/>\
    <method name=\"GetLayout\"><arg type=\"i\" name=\"parentId\" direction=\"in\"/><arg type=\"i\" name=\"recursionDepth\" direction=\"in\"/><arg type=\"as\" name=\"propertyNames\" direction=\"in\"/><arg type=\"u\" name=\"revision\" direction=\"out\"/><arg type=\"(ia{sv}av)\" name=\"layout\" direction=\"out\"/></method>\
    <method name=\"GetGroupProperties\"><arg type=\"ai\" name=\"ids\" direction=\"in\"/><arg type=\"as\" name=\"propertyNames\" direction=\"in\"/><arg type=\"a(ia{sv})\" name=\"properties\" direction=\"out\"/></method>\
    <method name=\"GetProperty\"><arg type=\"i\" name=\"id\" direction=\"in\"/><arg type=\"s\" name=\"name\" direction=\"in\"/><arg type=\"v\" name=\"value\" direction=\"out\"/></method>\
    <method name=\"Event\"><arg type=\"i\" name=\"id\" direction=\"in\"/><arg type=\"s\" name=\"eventId\" direction=\"in\"/><arg type=\"v\" name=\"data\" direction=\"in\"/><arg type=\"u\" name=\"timestamp\" direction=\"in\"/></method>\
    <method name=\"EventGroup\"><arg type=\"a(isvu)\" name=\"events\" direction=\"in\"/><arg type=\"ai\" name=\"idErrors\" direction=\"out\"/></method>\
    <method name=\"AboutToShow\"><arg type=\"i\" name=\"id\" direction=\"in\"/><arg type=\"b\" name=\"needUpdate\" direction=\"out\"/></method>\
    <method name=\"AboutToShowGroup\"><arg type=\"ai\" name=\"ids\" direction=\"in\"/><arg type=\"ai\" name=\"updatesNeeded\" direction=\"out\"/><arg type=\"ai\" name=\"idErrors\" direction=\"out\"/></method>\
    <signal name=\"ItemsPropertiesUpdated\"><arg type=\"a(ia{sv})\"/><arg type=\"a(ias)\"/></signal>\
    <signal name=\"LayoutUpdated\"><arg type=\"u\"/><arg type=\"i\"/></signal>\
    <signal name=\"ItemActivationRequested\"><arg type=\"i\"/><arg type=\"u\"/></signal>\
    </interface>";

pub(super) fn call(
    message: &Message,
    description: &Description,
    revision: u32,
    notify: &dyn Fn(TrayEvent),
) -> Option<Message> {
    let menu = &description.menu;
    let mut args = message.reader();
    match message.member().as_str() {
        "GetLayout" => {
            let parent = args.i32().unwrap_or(0);
            let mut reply = message.reply()?;
            {
                let mut out = reply.writer();
                out.u32(revision);
                layout(&mut out, menu, parent);
            }
            Some(reply)
        }
        "GetGroupProperties" => {
            let ids = integers(&mut args);
            let mut reply = message.reply()?;
            {
                let mut out = reply.writer();
                out.open(b'a', Some("(ia{sv})"));
                for id in ids {
                    out.open(b'r', None).i32(id);
                    entry_properties(&mut out, menu, id);
                    out.close();
                }
                out.close();
            }
            Some(reply)
        }
        "GetProperty" => {
            let (id, name) = (args.i32().unwrap_or(-1), args.string().unwrap_or_default());
            let mut reply = message.reply()?;
            {
                let mut out = reply.writer();
                let value = line_properties(menu, id)
                    .into_iter()
                    .find(|(property, _)| *property == name);
                write_value(&mut out, &value.map_or(Value::Text(String::new()), |v| v.1));
            }
            Some(reply)
        }
        "Event" => {
            let (id, event) = (args.i32().unwrap_or(-1), args.string().unwrap_or_default());
            clicked(menu, id, &event, notify);
            message.reply()
        }
        "EventGroup" => {
            if let Some(mut events) = args.enter() {
                while let Some(mut event) = events.enter() {
                    let (id, name) = (
                        event.i32().unwrap_or(-1),
                        event.string().unwrap_or_default(),
                    );
                    clicked(menu, id, &name, notify);
                }
            }
            let mut reply = message.reply()?;
            reply.writer().open(b'a', Some("i")).close();
            Some(reply)
        }
        "AboutToShow" => {
            let mut reply = message.reply()?;
            reply.writer().bool(false);
            Some(reply)
        }
        "AboutToShowGroup" => {
            let mut reply = message.reply()?;
            {
                let mut out = reply.writer();
                out.open(b'a', Some("i")).close();
                out.open(b'a', Some("i")).close();
            }
            Some(reply)
        }
        _ => message.error(UNKNOWN_METHOD, "unknown method"),
    }
}

pub(super) fn properties(message: &Message) -> Option<Message> {
    let names = ["Version", "TextDirection", "Status", "IconThemePath"];
    properties_call(message, INTERFACE, &names, |name, out| match name {
        "Version" => variant(out, "u", |w| _ = w.u32(3)),
        "IconThemePath" => variant(out, "as", |w| {
            w.open(b'a', Some("s")).close();
        }),
        "TextDirection" => variant(out, "s", |w| _ = w.string("ltr")),
        _ => variant(out, "s", |w| _ = w.string("normal")),
    })
}

/// `(ia{sv}av)` de l'entrée `parent` : la racine avec toutes les entrées, ou une entrée
/// seule.
fn layout(out: &mut Writer, menu: &[TrayMenuItem], parent: i32) {
    out.open(b'r', None).i32(parent);
    entry_properties(out, menu, parent);
    out.open(b'a', Some("v"));
    if parent == 0 {
        for id in numbers(menu) {
            variant(out, "(ia{sv}av)", |w| {
                w.open(b'r', None).i32(id);
                entry_properties(w, menu, id);
                w.open(b'a', Some("v")).close();
                w.close();
            });
        }
    }
    out.close();
    out.close();
}

/// `a{sv}` de la ligne `id` (racine : sous-menu).
fn entry_properties(out: &mut Writer, menu: &[TrayMenuItem], id: i32) {
    out.open(b'a', Some("{sv}"));
    for (name, value) in line_properties(menu, id) {
        out.open(b'e', None).string(name);
        write_value(out, &value);
        out.close();
    }
    out.close();
}

fn write_value(out: &mut Writer, value: &Value) {
    match value {
        Value::Text(text) => variant(out, "s", |w| _ = w.string(text)),
        Value::Flag(flag) => variant(out, "b", |w| _ = w.bool(*flag)),
    }
}

/// Tableau `ai`.
fn integers(args: &mut Reader) -> Vec<i32> {
    let mut values = Vec::new();
    if let Some(mut array) = args.enter() {
        while let Some(value) = array.i32() {
            values.push(value);
        }
    }
    values
}
