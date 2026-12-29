# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

### Changed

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
