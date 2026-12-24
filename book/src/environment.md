# Environment Variables

The process manager passes spawn-time configuration via
`IO_SMEAROR_STYLE_*` variables - one per `io.smearor.Style1` property,
named after the D-Bus property below the `IO_SMEAROR_STYLE` prefix
(`smearor_theme_dbus::ENV_PREFIX`).

| Variable | Format |
|---|---|
| `IO_SMEAROR_STYLE_COLOR_SCHEME` | `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark` |
| `IO_SMEAROR_STYLE_THEME_NAME` | theme name; empty string resets |
| `IO_SMEAROR_STYLE_NAMED_COLORS` | `name=color;name2=color2`; empty clears all overrides |

`EnvironmentOverrides::from_env().apply(&control)` applies everything
through the property setters - the same path a D-Bus `Properties.Set`
takes, so values land normalized and `notify` fires. Unparsable or
rejected values are dropped with a warning.

```rust,no_run
let control = ThemeControl::new();
control.set_color_scheme(ThemeScheme::Default);   // app defaults first
EnvironmentOverrides::from_env().apply(&control); // env wins
```

```sh
IO_SMEAROR_STYLE_COLOR_SCHEME=prefer-dark \
IO_SMEAROR_STYLE_NAMED_COLORS="accent_color=#dc0073;window_bg_color=#202020" \
    cargo run -p smearor-theme-dbus --example remote_control
```
