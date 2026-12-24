//! smearor-theme-dbus: D-Bus integration for `ThemeControl`
//!
//! Serves the `io.smearor.Style1` interface at `/io/smearor/Style` on the
//! host application's own D-Bus connection so external tools - the
//! smearor process manager in particular - can re-color and re-scheme the
//! application at runtime the same way MPRIS controls media players.
//!
//! ```no_run
//! # use gtk4::gio::prelude::ApplicationExt;
//! # use gtk4::prelude::*;
//! # use smearor_theme_dbus::StyleService;
//! # use smearor_theme::ThemeControl;
//! # fn activate(window: &gtk4::ApplicationWindow) {
//! let control = ThemeControl::new();
//! if let Some(application) = window.application() {
//!     // Dropping the service unregisters the object again.
//!     let _service = StyleService::register_for_application(&application, &control);
//! }
//! # }
//! ```

mod environment;
mod forward_state;
mod forwarding;
mod method;
mod names;
mod property;
mod service;
mod unknown_method;
mod unknown_property;

pub use environment::EnvironmentOverrides;
pub use names::ENV_PREFIX;
pub use names::INTERFACE_NAME;
pub use names::OBJECT_PATH;
pub use service::StyleService;
