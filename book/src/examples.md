# Examples

## `theme_demo` (crates/theme)

An adwaita window driven by a `ThemeControl`: a scheme dropdown
exercises `color-scheme` (`prefer-*` yields to a set system
preference - only `force-*` overrides it), and a swatch row built from
the Smearor brand
palette (`smearor_commons_color::SMEAROR`) applies `accent_color`,
`accent_bg_color` and `accent_fg_color` named-color overrides - the
`suggested-action` button and checked switches re-resolve live.
`accent_bg_color` is the override that paints suggested-action
backgrounds; libadwaita computes it in C from the accent preset, so an
`accent_color`-only override would leave it alone.

```sh
cargo run -p smearor-theme --features adwaita --example theme_demo
```

## `remote_control` (crates/dbus)

An adwaita window serving `io.smearor.Style1` - the demo for driving the
theme from another process, including `IO_SMEAROR_STYLE_*` spawn-time
configuration.

```sh
cargo run -p smearor-theme-dbus --features smearor-theme/adwaita --example remote_control

gdbus call --session --dest io.smearor.theme.dbus_demo \
    --object-path /io/smearor/Style \
    --method io.smearor.Style1.SetNamedColor accent_color "#dc0073"
```
