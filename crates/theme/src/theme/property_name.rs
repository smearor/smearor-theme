//! GObject property names of [`ThemeControl`](crate::ThemeControl), in
//! kebab-case.
//!
//! Shared by the `ParamSpec` registration in `imp`, the public setters
//! routing through `set_property`, `connect_notify_local` subscriptions
//! and the `smearor-theme-dbus` property mapping - one canonical name
//! per property instead of string literals spread across the code.

use smearor_commons_contract::PspecName;

/// `color-scheme` (enum `ColorScheme`) - the requested scheme applied to
/// the display's style manager or settings.
pub const COLOR_SCHEME: PspecName<'static> = PspecName::new("color-scheme");

/// `theme-name` (nullable string) - the requested `gtk-theme-name`;
/// `None` keeps the GTK default theme.
pub const THEME_NAME: PspecName<'static> = PspecName::new("theme-name");

/// `named-colors` (variant `a{ss}`) - `name -> CSS color` overrides
/// emitted as `@define-color` and `:root` rules by the control's
/// provider.
pub const NAMED_COLORS: PspecName<'static> = PspecName::new("named-colors");

/// `stylesheet` (string) - inline CSS loaded into the control's
/// dedicated stylesheet provider; the empty string removes it.
pub const STYLESHEET: PspecName<'static> = PspecName::new("stylesheet");

/// `style-mode` (enum `StyleMode`) - the declared rollout
/// participation; meta-state with no rendering side effect.
pub const STYLE_MODE: PspecName<'static> = PspecName::new("style-mode");

/// `known-color-names` - the canonical notify name the
/// `io.smearor.Style1` contract maps `KnownColorNames` onto. There is
/// no real pspec (the vocabulary is static), so `watch` never sees it.
pub const KNOWN_COLOR_NAMES: PspecName<'static> = PspecName::new("known-color-names");

/// `supported-properties` - the canonical notify name the
/// `io.smearor.Style1` contract maps `SupportedProperties` onto.
/// There is no real pspec (the declaration is static per backend), so
/// `watch` never sees it.
pub const SUPPORTED_PROPERTIES: PspecName<'static> = PspecName::new("supported-properties");
