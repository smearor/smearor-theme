# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `io.smearor.Style1` gained two properties: `Stylesheet` (s,
  readwrite - inline CSS for a dedicated `CssProvider`; `''` removes
  it) and `StyleMode` (s, readwrite - `none`/`fixed`/`remember`/
  `follow`; the daemon's declared rollout participation, held as
  meta-state with no rendering side effect). Both come with the
  `Set*`/`Get*` method pair and a `IO_SMEAROR_STYLE_*` variable
  (`IO_SMEAROR_STYLE_STYLESHEET`, `IO_SMEAROR_STYLE_MODE`).
- `smearor-theme-model`: `StyleMode` enum (`FromStr`/`Display` in the
  contract vocabulary, serde, `glib::Enum` under `glib`),
  `StyleProperty::{Stylesheet, StyleMode}` variants,
  `StyleConfig::{stylesheet, style_mode}` fields and
  `StyleCapabilities::{STYLESHEET, STYLE_MODE}` flags.
- `smearor-theme`: `stylesheet`/`style-mode` GObject properties on
  `ThemeControl` plus matching `StyleBackend` getters/setters; the
  `Stylesheet` provider installs lazily on the default display.
- `smearor-theme-model`: `ThemeName` and `Stylesheet` newtypes -
  infallible `#[serde(transparent)]` string wrappers documenting the
  contract's empty-string semantics (`ThemeName`: `""` resets to the
  GTK default; `Stylesheet`: `""` removes the provider).

### Fixed

### Changed

- **Breaking**: `StyleProperty::{ThemeName, Stylesheet}` payloads and
  the `StyleConfig::{theme_name, stylesheet}` fields are typed as the
  new `ThemeName`/`Stylesheet` newtypes instead of `String`; wire
  format, serde shape and JSON schema are unchanged.
- **Breaking**: the named-color overrides provider moved from `USER`
  to `USER + 2`, with the new stylesheet provider at `USER + 1` -
  daemon-pushed `@define-color`/`:root` rules now beat a pushed
  stylesheet's `:root` custom properties while its concrete rules
  still outrank theme/application CSS.



- Split the wire vocabulary into `smearor-theme-model` (pure `std` at the
  default feature set): the `property::*`/`env::*` name constants,
  `ColorScheme`, `NamedColors`, `StyleProperty`, `StyleConfig`,
  `StyleReport`, `StyleCapabilities`, `KnownColorNames` and
  `SupportedProperties` - headless producers depend on the contract
  without pulling GTK or D-Bus stacks.
- `ThemeScheme` moved and renamed to
  `smearor_theme_model::ColorScheme`.
- `StyleService` serves any `Rc<dyn StyleBackend>` via
  `StyleService::register_backend`; the registered interface XML is
  filtered through the backend's `StyleCapabilities`, and
  `BackendSource` reads values live through the trait instead of
  GObject `notify` (the backend-agnostic `watch()` callback is the
  change source).
- Restructured into a `crates/*` workspace: `smearor-theme` (the control)
  and `smearor-theme-dbus` (the `io.smearor.Style1` service) are separate
  crates now, both at version 0.2.0; the `dbus` feature was replaced by
  the sibling crate.
- `ThemeControl` is a `glib::Object` with `color-scheme`, `theme-name`
  and `named-colors` (`a{ss}`) properties, so every change path emits
  `notify`.
- `io.smearor.Style1`: `ColorScheme`, `ThemeName` and `NamedColors` are
  `readwrite` now (`SetNamedColors`/`GetNamedColors` method pair added);
  changes emit debounced `PropertiesChanged` signals.
- Named-color values validate through the `smearor-commons-color`
  `Color<f64>` vocabulary and store back in canonical hex form.
- Color-scheme application without libadwaita uses GTK 4.20's
  `gtk-interface-color-scheme` setting (the previous
  `gtk-application-prefer-dark-theme` is deprecated).

### Added

- `StyleBackend` trait (`smearor-theme`) - the semantics behind
  `io.smearor.Style1`; `ThemeControl` implements it with
  `StyleCapabilities::ALL` and reports libadwaita's full
  `@define-color` vocabulary as its known color names.
- `io.smearor.Style1`: read-only `KnownColorNames` (`as`) and
  `SupportedProperties` (`as`) meta properties, served by every backend.
- `IO_SMEAROR_STYLE_COLOR_SCHEME`, `IO_SMEAROR_STYLE_THEME_NAME` and
  `IO_SMEAROR_STYLE_NAMED_COLORS` (`name=color;name2=color2`) environment
  overrides via `smearor_theme_dbus::EnvironmentOverrides`.
- `theme_demo` and `remote_control` examples, README, DBUS.md and the
  mdBook under `book/`.
