//! The `IO_SMEAROR_STYLE_*` environment variable names.
//!
//! One canonical name per `io.smearor.Style1` property: the producer
//! side (process manager, launchers) writes them before `exec`, the
//! consumer side (`smearor-theme-dbus`'s `EnvironmentOverrides`) reads
//! them at startup. Sharing the literals prevents drift between the
//! two repos.

/// `ColorScheme` (s) - [`crate::ColorScheme`]'s `Display` form:
/// `"default"`, `"prefer-light"`, `"prefer-dark"`, `"force-light"` or
/// `"force-dark"`.
pub const IO_SMEAROR_STYLE_COLOR_SCHEME: &str = "IO_SMEAROR_STYLE_COLOR_SCHEME";

/// `ThemeName` (s) - the `gtk-theme-name`; an empty value resets the
/// override.
pub const IO_SMEAROR_STYLE_THEME_NAME: &str = "IO_SMEAROR_STYLE_THEME_NAME";

/// `NamedColors` (a{ss}) - [`crate::NamedColors`]'s `Display` form:
/// `name=color;name2=color2`; an empty value clears all overrides.
pub const IO_SMEAROR_STYLE_NAMED_COLORS: &str = "IO_SMEAROR_STYLE_NAMED_COLORS";
