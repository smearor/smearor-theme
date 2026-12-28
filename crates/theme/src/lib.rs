//! Live theme control for GTK4 and libadwaita applications.
//!
//! [`ThemeControl`] owns a single `Gtk.CssProvider` installed at `USER`
//! priority and applies three kinds of runtime changes without an app
//! restart:
//!
//! - **named-color overrides** — `@define-color` re-definitions re-resolve
//!   every theme/app declaration referencing the variable (the same
//!   mechanism Gradience uses to recolor libadwaita apps),
//! - **color scheme** — dark/light switching via `AdwStyleManager` when the
//!   `adwaita` feature is enabled, else the `gtk-interface-color-scheme`
//!   setting,
//! - **theme name** — `GtkSettings:gtk-theme-name` reloads the whole theme
//!   live (mostly moot under libadwaita, which pins its own theme).
//!
//! State lives in GObject properties (`color-scheme`, `theme-name`,
//! `named-colors`), so the `smearor-theme-dbus` companion crate can
//! forward `notify` signals to `io.smearor.Style1`.

pub mod backend;
pub mod theme;

pub use crate::backend::StyleBackend;
pub use crate::backend::WatchCallback;
pub use crate::theme::theme::ThemeControl;
pub use crate::theme::theme::ThemeError;
