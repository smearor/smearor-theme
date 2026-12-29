# smearor-theme

[![Version](https://img.shields.io/badge/version-0.2.0-f5b700.svg)](https://github.com/smearor/smearor-theme)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![GTK4](https://img.shields.io/badge/GTK4-v4__20-dc0073.svg)](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Book](https://img.shields.io/badge/book-mdBook-89fc00.svg)](https://smearor.github.io/smearor-theme/book/)
[![Docs](https://img.shields.io/badge/docs-rustdoc-04e762.svg)](https://smearor.github.io/smearor-theme/docs/)
[![crates.io](https://img.shields.io/badge/crates.io-publish-dc0073.svg)](https://crates.io/crates/smearor-theme)

Mono-workspace behind `io.smearor.Style1` - the D-Bus contract that lets
the Smearor desktop environment recolor and re-scheme a running GTK4
application: named-color overrides through a single `USER`-priority CSS
provider, dark/light switching and live theme names, at spawn time and
at runtime.

<img src="assets/smearor.png">

## Crates

| Crate | Description |
|---|---|
| `smearor-theme-model` | Wire vocabulary of `io.smearor.Style1`: `IO_SMEAROR_STYLE_*` variable names, the typed `StyleProperty` enum, `StyleConfig`/`StyleReport` and `StyleCapabilities` - pure `std` for headless producers |
| `smearor-theme` | `ThemeControl`, a GObject control owning one lazily created `USER`-priority `Gtk.CssProvider`; exposes the style state as GObject properties and implements `StyleBackend` with full capabilities |
| `smearor-theme-dbus` | `StyleService` serving `io.smearor.Style1` at `/io/smearor/Style`, plus `EnvironmentOverrides` applying the spawn-time configuration |

## The contract

<p align="center">
  <img src="book/src/img/contract.svg" alt="io.smearor.Style1 - three writable desired-state properties plus two read-only meta properties" width="85%">
</p>

- **Named-color overrides** - every `name -> color` override emits both
  `@define-color name color;` for `@name` consumers and
  `:root { --name: color; }` for libadwaita's `var(--name)` custom
  properties - one provider reload re-resolves the whole cascade (the
  mechanism Gradience uses).
- **Spawn-time configuration** - producers inject
  `IO_SMEAROR_STYLE_*` variables before `exec`; `EnvironmentOverrides`
  applies them through the same setter path as `Properties.Set`.
- **Runtime control** - every writable property is reachable through
  `GetX`/`SetX` methods and `org.freedesktop.DBus.Properties`; changes
  emit `PropertiesChanged` after a 200 ms settle window.
- **Meta-information** - `KnownColorNames` reports the named-color slots
  the backend honors (libadwaita's full `@define-color` vocabulary on
  `ThemeControl`); `SupportedProperties` lists the declared contract
  surface.
- **Backend abstraction** - `StyleBackend` plus `StyleCapabilities` let
  GObject-free backends (game engines, panel adapters, test doubles)
  serve a capability-filtered contract.

<p align="center">
  <img src="book/src/img/named-color-cascade.svg" alt="One override emits @define-color and a :root rule - @name lookups and var(--name) consumers re-resolve alike" width="80%">
</p>

## Usage

```rust
use smearor_theme::ThemeControl;
use smearor_theme_dbus::{EnvironmentOverrides, StyleService};
use smearor_theme_model::ColorScheme;

let control = ThemeControl::new();
control.install(&display);                    // optional: first override installs lazily
control.set_color_scheme(ColorScheme::PreferDark);
control.set_named_color("accent_color", "#dc0073")?;
EnvironmentOverrides::from_env().apply(&control);
let _service = StyleService::register_for_application(&application, &control);
```

```sh
gdbus call --session --dest <app-id> --object-path /io/smearor/Style \
    --method io.smearor.Style1.SetNamedColor accent_color "#04e762"
```

<p align="center">
  <img src="book/src/img/env-injection.svg" alt="Process manager injects IO_SMEAROR_STYLE_* env vars at exec; the app applies them via EnvironmentOverrides" width="75%">
</p>

## Design

- Mono-workspace with shared `workspace.package` metadata and a common
  release version - the `smearor-commons` conventions.
- `smearor-theme-model` is pure `std`: headless producers (process
  manager, tests, tooling) depend on the contract without pulling GUI
  stacks.
- Optional integrations (`async-graphql`, `schemars`, `zbus`, `glib`,
  `gtk4`, `adwaita`) live behind feature gates named after their
  dependency; `serde` is unconditional.
- Wire names (`property::*`, `env::*`, `property_name::*`) are shared
  constants, so interface XML, dispatch enums and environment variables
  cannot drift.
- Panic-free code: setter paths validate and warn instead of panicking;
  errors are `thiserror` types.

See [DBUS.md](DBUS.md) for the full contract and
[NAMED_COLORS.md](NAMED_COLORS.md) for the libadwaita color catalog.

## License

MIT
