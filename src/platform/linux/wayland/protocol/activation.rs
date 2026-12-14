//! Passage au premier plan avec un jeton (`xdg-activation`), transcrit de
//! `staging/xdg-activation/xdg-activation-v1.xml` (wayland-protocols) : le jeton vient du
//! lanceur d'une seconde instance (`XDG_ACTIVATION_TOKEN`).
use crate::platform::linux::ffi::wayland::{Interface, Message, interface, message};

pub(in crate::platform::linux) static XDG_ACTIVATION_V1: Interface = interface(
    c"xdg_activation_v1",
    1,
    &XDG_ACTIVATION_V1_REQUESTS,
    &XDG_ACTIVATION_V1_EVENTS,
);
static XDG_ACTIVATION_V1_REQUESTS: [Message; 3] = [
    message(c"destroy", c""),
    message(c"get_activation_token", c"n"),
    message(c"activate", c"so"),
];
static XDG_ACTIVATION_V1_EVENTS: [Message; 0] = [];
/// Numéros de `xdg_activation_v1` : requêtes.
pub(in crate::platform::linux) mod xdg_activation_v1 {
    pub const DESTROY: u32 = 0;
    pub const GET_ACTIVATION_TOKEN: u32 = 1;
    pub const ACTIVATE: u32 = 2;
}
