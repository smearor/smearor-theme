//! The wire vocabulary of `io.smearor.Style1`.
//!
//! Everything here is `std`-only at the default feature set so headless
//! producers (process manager, launchers, tooling) can depend on the
//! contract without pulling GUI stacks. Optional integrations are
//! gated per dependency: `glib` adds the `glib::Enum` wiring used by
//! `smearor-theme`'s `ParamSpec`s, `gtk4` the `InterfaceColorScheme`
//! conversion, `adwaita` the `AdwColorScheme` conversions; `schemars`
//! and `async-graphql` add schema derivations for model-shaped
//! consumers.

mod color_scheme;
pub mod env;
mod invalid_named_colors;
mod invalid_style_property;
mod named_colors;
pub mod property;
mod style_config;
mod style_property;
mod unknown_color_scheme;

pub use color_scheme::ColorScheme;
pub use invalid_named_colors::InvalidNamedColors;
pub use invalid_style_property::InvalidStyleProperty;
pub use named_colors::NamedColors;
pub use style_config::StyleConfig;
pub use style_property::StyleProperty;
pub use unknown_color_scheme::UnknownColorScheme;
