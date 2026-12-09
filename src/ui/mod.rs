//! Native UI: foundations, composition, components, layout, interaction and rendering.
//!
//! Most applications only need [`prelude`]. The submodules are grouped by concern:
//! [`core`] (elements, geometry, themes), [`view`] (builder functions such as
//! `row`/`column`), [`components`] (buttons, inputs, choices, sliders, selects…),
//! [`layout`], [`styling`], [`animation`], [`overlays`] (modals, popovers, tooltips),
//! [`template`] (support for the [`ui!`](crate::ui!) macros), [`rendering`] (scene and
//! paint types) and [`runtime`] (event handling, used by backends and tests).
//!
//! Two groups of modules are compiled only on request, by an option of the crate:
//! `editor` (the components of editing tools: `editor`, `dock` and the command palette of
//! [`commands`]) and `shared-surface` (`shared_surface`, an image of another renderer
//! shown under the interface).
//!
//! The flat re-exports below (`ui::element`, `ui::scroll`, `ui::widgets`…) are the
//! historical paths, kept for compatibility; each points to the single implementation
//! in its submodule.
pub mod animation;
pub mod bootstrap;
pub mod commands;
pub mod components;
pub mod core;
#[cfg(feature = "editor")]
#[cfg_attr(docsrs, doc(cfg(feature = "editor")))]
pub mod dock;
#[cfg(feature = "editor")]
#[cfg_attr(docsrs, doc(cfg(feature = "editor")))]
pub mod editor;
pub mod kit;
pub mod layout;
pub mod overlays;
pub mod prelude;
pub mod rendering;
pub mod runtime;
#[cfg(feature = "shared-surface")]
#[cfg_attr(docsrs, doc(cfg(feature = "shared-surface")))]
pub mod shared_surface;
pub mod styling;
pub mod template;
#[cfg(test)]
pub(crate) mod tests;
pub mod view;

// Chemins historiques conservés ; chaque module possède une seule implémentation.
// Chemin utilisé par le code généré par ui-macros.
pub use components as widgets;
// Chemin utilisé par le code généré par ui-macros.
pub use core::{element, theme};
// Chemin utilisé par le code généré par ui-macros.
pub use layout::virtual_list;
// La grille de vignettes virtualisée, rangée avec la liste.
pub use layout::virtual_grid;
// La grille fenêtrée (`<k-virtual-grid>`) : l'application construit la plage demandée.
pub use layout::virtual_items;
// Chemin utilisé par le code généré par ui-macros.
pub use overlays::{modal, popover};
// Chemin utilisé par le code généré par ui-macros.
pub use rendering::font;
// Chemin utilisé par le code généré par ui-macros.
pub use runtime::drag;
pub use runtime::drag_drop;
// Chemins publics conservés pour les exemples, les tests et les applications.
pub use components::{choices, select, slider, text_input, title_bar};
pub use core::{geometry, style};
pub use layout::scroll;
pub use overlays::{layers, tooltip};
pub use rendering::{scene, vector};
