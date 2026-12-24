# smearor-theme

[![Version](https://img.shields.io/badge/version-0.2.0-f5b700.svg)](https://github.com/smearor/smearor-theme)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![GTK4](https://img.shields.io/badge/GTK4-v4__20-dc0073.svg)](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Book](https://img.shields.io/badge/book-mdBook-89fc00.svg)](https://smearor.github.io/smearor-theme/book/)
[![Docs](https://img.shields.io/badge/docs-rustdoc-04e762.svg)](https://smearor.github.io/smearor-theme/docs/)
[![crates.io](https://img.shields.io/badge/crates.io-publish-dc0073.svg)](https://crates.io/crates/smearor-theme)

`smearor-theme` is a high-performance, robust, and idiomatically written Rust library providing live theme control for
GTK4/libadwaita applications - color schemes, theme names and named-color overrides through a single `USER`-priority CSS
provider - plus a complete `io.smearor.Style1` D-Bus remote-control service with environment-based spawn-time configuration.

---

<img src="assets/smearor.png">

## Abstract

Recoloring a running GTK application traditionally means either shipping a fixed set of app-defined style variants or patching
the theme itself. `smearor-theme` provides a third option: a single `ThemeControl` object whose `@define-color` re-definitions
re-resolve every theme and application declaration referencing the variables - the same mechanism Gradience uses - combined
with live `AdwStyleManager`/settings control for dark/light switching and theme names.

`smearor-theme` provides a modern, production-grade GTK4 control object-`ThemeControl`-built on Rust Edition 2024. It keeps
all state in GObject properties (`color-scheme`, `theme-name`, `named-colors`), so every change path - application code, D-Bus
writes or environment overrides - surfaces through `notify` and the `io.smearor.Style1` contract emits debounced
`PropertiesChanged` signals once values settle.

## Description

`ThemeControl` (registered in GObject as `SmearorThemeControl`) owns one lazily created `Gtk.CssProvider` installed at
`USER` priority:

1. **Named-Color Overrides**:
    - Every `name -> color` override emits **both** forms modern GTK consumes: `@define-color name color;` for `@name`
      consumers and `:root { --name: color; }` for libadwaita's `var(--name)` custom-property consumers.
    - Colors validate through the `io.smearor.*` vocabulary (`smearor-commons-color::Color<f64>`: hex, `rgb()`/`rgba()`,
      `hsl()`/`hsla()`, named colors) and store back in canonical `#rrggbb(aa)` form.
    - One provider reload per change re-resolves every declaration across the whole application - `accent_color` swatches,
      `window_bg_color` recolors, `sidebar_bg_color` retints alike.

2. **Color Scheme & Theme Name**:
    - `color-scheme` (`default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark`) maps onto
      `AdwStyleManager:color-scheme` under the `adwaita` feature, else `gtk-interface-color-scheme`.
    - `theme-name` sets `GtkSettings:gtk-theme-name`; `None` resets to the GTK default.

3. **D-Bus Remote Control (`smearor-theme-dbus`)**:
    - `io.smearor.Style1` on `/io/smearor/Style`: three readwrite properties (`ColorScheme`, `ThemeName`, `NamedColors`)
      plus `Set*`/`Get*` method pairs and the targeted `SetNamedColor`/`UnsetNamedColor`/`ClearNamedColors` calls.
    - Every property change accumulates into a debounced `PropertiesChanged` signal - named-color bursts collapse into
      a single emission.
    - `IO_SMEAROR_STYLE_*` environment variables offer the full property surface at spawn time, injected by the process
      manager.

---

## Usage

```rust
use smearor_theme::ThemeControl;
use smearor_theme::ThemeScheme;

// ThemeControl is a glib::Object - state lives in its properties.
let control = ThemeControl::new();
control.install(&display);              // optional: first override installs lazily
control.set_color_scheme(ThemeScheme::PreferDark);
control.set_named_color("accent_color", "#dc0073")?;
control.unset_named_color("accent_color");
```

Serve `io.smearor.Style1` with `smearor-theme-dbus` and control the app externally:

```rust
use smearor_theme_dbus::StyleService;

let _service = StyleService::register_for_application(&application, &control);
```

```sh
gdbus call --session --dest <app-id> --object-path /io/smearor/Style \
    --method io.smearor.Style1.SetNamedColor accent_color "#04e762"
```

---

## Features

- **Named-color overrides**: `@define-color` + `:root` custom-property rules re-resolve `@name` and `var(--name)` consumers
- **Color scheme control**: `AdwStyleManager` (adwaita feature) or `gtk-interface-color-scheme`
- **Theme name control**: live `gtk-theme-name` switching
- **GObject properties**: `color-scheme`, `theme-name`, `named-colors` (`a{ss}`) with `notify` on every change path
- **D-Bus service**: `io.smearor.Style1` with readwrite properties, debounced `PropertiesChanged`, `EnvironmentOverrides`
- **Palette-ready**: bulk `set_named_colors` + `smearor-commons-color` color vocabulary and palettes

## Configurability

Control object (`smearor-theme`):

| Method / Property | Description |
|---|---|
| `set_color_scheme` / `color-scheme` | `default` / `prefer-light` / `prefer-dark` / `force-light` / `force-dark` |
| `set_theme_name` / `theme-name` | `gtk-theme-name`; `None` resets |
| `set_named_color(name, color)` | Add/replace one override |
| `unset_named_color(name)` | Drop one override |
| `set_named_colors(map)` / `named-colors` | Replace the whole `a{ss}` map atomically |
| `clear_named_colors()` | Drop all overrides |
| `install(display)` | Eagerly install the provider on a display |

D-Bus/environment (`smearor-theme-dbus`):

| Variable | Format |
|---|---|
| `IO_SMEAROR_STYLE_COLOR_SCHEME` | scheme name |
| `IO_SMEAROR_STYLE_THEME_NAME` | theme name; empty resets |
| `IO_SMEAROR_STYLE_NAMED_COLORS` | `name=color;name2=color2`; empty clears |

See [DBUS.md](DBUS.md) for the full contract and [NAMED_COLORS.md](NAMED_COLORS.md) for the libadwaita color catalog.

---

## Architecture

```mermaid
graph LR
    subgraph Inputs
        A[Application code]:::input
        B["D-Bus Set*/Properties.Set"]:::dbus
        C["IO_SMEAROR_STYLE_* env"]:::env
    end
    subgraph Control
        T["ThemeControl<br>(GObject properties)"]:::control
        P["USER-priority CssProvider<br>@define-color + :root rules"]:::provider
    end
    subgraph Consumers
        G["GTK cascade<br>@name lookups"]:::gtk
        L["libadwaita var(--name)"]:::adw
        D["io.smearor.Style1<br>PropertiesChanged"]:::signal
    end
    A --> T
    B --> T
    C --> T
    T -->|notify| D
    T --> P
    P --> G
    P --> L

    classDef input fill:#00a1e4,color:#fff,stroke:none
    classDef dbus fill:#dc0073,color:#fff,stroke:none
    classDef env fill:#89fc00,color:#000,stroke:none
    classDef control fill:#f5b700,color:#000,stroke:none
    classDef provider fill:#04e762,color:#000,stroke:none
    classDef gtk fill:#00a1e4,color:#fff,stroke:none
    classDef adw fill:#dc0073,color:#fff,stroke:none
    classDef signal fill:#89fc00,color:#000,stroke:none
```
