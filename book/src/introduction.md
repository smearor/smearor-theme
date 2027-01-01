# Introduction

Welcome to the documentation for `smearor-theme`.

`smearor-theme` is a mono-workspace of three Rust crates that let the
Smearor desktop environment re-color and re-scheme a **running** GTK4
application - named-color overrides, dark/light switching and theme
names - all behind one D-Bus contract, `io.smearor.Style1`.

## Why smearor-theme?

Recoloring a running GTK application traditionally means either shipping
a fixed set of app-defined style variants or patching the theme itself.
`smearor-theme` provides a third option: a single `ThemeControl` object
whose `@define-color` re-definitions re-resolve every theme and
application declaration referencing the variables - the same mechanism
Gradience uses - combined with live `AdwStyleManager`/settings control
for dark/light switching and theme names:

1. **Spawn-time configuration**: producers (the process manager,
   launchers) inject `IO_SMEAROR_STYLE_*` environment variables before
   `exec`; the application applies them as its initial style state.
2. **Runtime control**: the same properties are served on the
   application's D-Bus connection, so shells, menus and test tooling can
   read and change them live - every change is reported via
   `PropertiesChanged`.
3. **Backend abstraction**: any object implementing `StyleBackend` can
   serve the contract - a GTK4 `ThemeControl`, a game engine's style
   adapter, or a headless test double.

## The crates

- **`smearor-theme-model`** - the wire vocabulary of `io.smearor.Style1`:
  the `IO_SMEAROR_STYLE_*` variable names, the typed `StyleProperty`
  enum, `StyleConfig`/`StyleReport` and the `StyleCapabilities`
  bitflags. Pure `std` - headless producers depend on it without pulling
  GUI stacks.
- **`smearor-theme`** - `ThemeControl`, a GObject control owning two
  stacked `Gtk.CssProvider`s above `USER` (stylesheet at `USER + 1`,
  named-color overrides at `USER + 2`); exposes the style state as
  GObject properties and implements `StyleBackend` with full
  capabilities.
- **`smearor-theme-dbus`** - `StyleService`, which serves
  `io.smearor.Style1` at `/io/smearor/Style` on an application's bus
  connection, plus `EnvironmentOverrides`, which applies the spawn-time
  `IO_SMEAROR_STYLE_*` configuration.

## Dependency map

```mermaid
graph LR
    model[smearor-theme-model]
    theme[smearor-theme]
    dbus[smearor-theme-dbus]
    contract[smearor-commons-contract]
    color[smearor-commons-color]
    daemon[smearor-commons-daemon]

    dbus --> theme
    dbus --> daemon
    theme --> model
    dbus --> model
    model --> contract
    theme --> contract
    model --> color
    theme --> color
    theme -.->|adwaita feature| adw[libadwaita]
    model -.->|optional zbus feature| zbus[zbus]
```

## Getting started

Head over to the [Quick Start](quickstart.md) page to wire the control
into a GTK4 application in a few lines. The
[contract chapter](contract.md) documents every property and method the
D-Bus interface declares.
