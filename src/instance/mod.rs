//! Single instance: a second launch of the application hands over to the running one
//! and quits. [`SingleInstance::claim`] decides which one the process is.
// Organisation : l'API et le jeton d'activation ici (`claim.rs`) ; le verrou et le canal
// natifs : socket Unix dans le dossier d'exécution (`unix.rs`, Linux et macOS), mutex et
// événement nommés de la session (`windows.rs`) ; ailleurs, toujours la première.
mod claim;
#[cfg(test)]
mod tests;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(target_os = "windows")]
mod windows;

pub use claim::{Claim, SingleInstance};
#[cfg(target_os = "linux")]
pub(crate) use claim::{keep_activation_token, take_activation_token};
