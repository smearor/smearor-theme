//! The `io.smearor.Style1` D-Bus property names.
//!
//! One canonical name per property of the interface: the serving side
//! (`smearor-theme-dbus`) maps them to `ParamSpec`s, proxy callers
//! (process manager, `gdbus`) address them by these literals. Sharing
//! the names prevents drift between server and clients.

use smearor_commons_contract::DBusPropertyName;

/// `ColorScheme` (s) - [`crate::ColorScheme`]'s `Display` form.
pub const COLOR_SCHEME: DBusPropertyName<'static> = DBusPropertyName::new("ColorScheme");

/// `ThemeName` (s) - the requested `gtk-theme-name`.
pub const THEME_NAME: DBusPropertyName<'static> = DBusPropertyName::new("ThemeName");

/// `NamedColors` (a{ss}) - `name -> CSS color` overrides.
pub const NAMED_COLORS: DBusPropertyName<'static> = DBusPropertyName::new("NamedColors");

/// `Stylesheet` (s) - inline CSS loaded into a dedicated provider
/// below the named-color overrides; an empty value removes it.
pub const STYLESHEET: DBusPropertyName<'static> = DBusPropertyName::new("Stylesheet");

/// `StyleMode` (s) - [`crate::StyleMode`]'s `Display` form:
/// `"none"`, `"fixed"`, `"remember"` or `"follow"`.
pub const STYLE_MODE: DBusPropertyName<'static> = DBusPropertyName::new("StyleMode");

/// `KnownColorNames` (as) - the named-color keys the backend honors;
/// read-only.
pub const KNOWN_COLOR_NAMES: DBusPropertyName<'static> = DBusPropertyName::new("KnownColorNames");

/// `SupportedProperties` (as, read) - the property names the backend
/// declares. Read-only meta-information: no `IO_SMEAROR_STYLE_*`
/// variable exists.
pub const SUPPORTED_PROPERTIES: DBusPropertyName<'static> = DBusPropertyName::new("SupportedProperties");
