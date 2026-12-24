# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

### Changed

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

- `IO_SMEAROR_STYLE_COLOR_SCHEME`, `IO_SMEAROR_STYLE_THEME_NAME` and
  `IO_SMEAROR_STYLE_NAMED_COLORS` (`name=color;name2=color2`) environment
  overrides via `smearor_theme_dbus::EnvironmentOverrides`.
- `theme_demo` and `remote_control` examples, README, DBUS.md and the
  mdBook under `book/`.
