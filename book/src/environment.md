# Environment Overrides

The spawn-time half of the contract: producers inject
`IO_SMEAROR_STYLE_*` variables before `exec`; the consumer side reads
them at startup through `EnvironmentOverrides` and applies them through
the same setter path a D-Bus `Properties.Set` takes.

## The variables

One variable per writable property - the property's D-Bus name in
`SCREAMING_SNAKE_CASE` below `IO_SMEAROR_STYLE`
(`smearor_theme_dbus::ENV_PREFIX`):

| Variable | Format | Example |
|---|---|---|
| `IO_SMEAROR_STYLE_COLOR_SCHEME` | `default`/`prefer-light`/`prefer-dark`/`force-light`/`force-dark` | `prefer-dark` |
| `IO_SMEAROR_STYLE_THEME_NAME` | theme name; empty string resets | `Adwaita-dark` |
| `IO_SMEAROR_STYLE_NAMED_COLORS` | `name=color;name2=color2`; empty clears all overrides | `accent_color=#dc0073` |
| `IO_SMEAROR_STYLE_STYLESHEET` | inline CSS text; empty removes the stylesheet | `.box { background: #202020; }` |
| `IO_SMEAROR_STYLE_MODE` | `none`/`fixed`/`remember`/`follow` | `follow` |

The read-only `KnownColorNames`/`SupportedProperties` have no variable -
they describe the live backend and cannot be pre-seeded.

## The pipeline

```mermaid
flowchart LR
    subgraph Producer["producer side"]
        PM["process manager /<br/>launcher"]
        CFG["StyleConfig<br/>.env_pairs()"]
        PM --> CFG
    end

    subgraph Spawn["exec"]
        ENV["IO_SMEAROR_STYLE_*<br/>in child env"]
    end

    subgraph Consumer["consumer side (the app)"]
        EO["EnvironmentOverrides<br/>.from_env()"]
        APP["apply(backend)<br/>= the Properties.Set path"]
        BE["StyleBackend"]
        EO --> APP --> BE
    end

    CFG --> ENV --> EO
```

<figure class="diagram">
  <img src="img/env-injection.svg" alt="Process manager builds StyleConfig env pairs, injects them at exec, the app collects them with EnvironmentOverrides::from_env and applies them to the backend">
  <figcaption>one canonical name per writable property - shared literals prevent drift between repos</figcaption>
</figure>

## Consuming

```rust,no_run
use smearor_theme::ThemeControl;
use smearor_theme_dbus::EnvironmentOverrides;

let control = ThemeControl::new();
control.set_color_scheme(ColorScheme::Default);   // app defaults first
EnvironmentOverrides::from_env().apply(&control); // env wins
```

- `from_env` collects every present variable in `StyleProperty::ALL`
  order; absent variables stay absent, so the app's own defaults
  survive.
- `apply` parses each raw value into the setter's variant (`parse_env`)
  and drops unparsable input with a `warn!` - a mistyped
  `accent_color=bluish` never reaches the backend.
- An *empty* `IO_SMEAROR_STYLE_NAMED_COLORS` is meaningful - it clears
  all overrides.

```sh
IO_SMEAROR_STYLE_COLOR_SCHEME=prefer-dark \
IO_SMEAROR_STYLE_NAMED_COLORS="accent_color=#dc0073;window_bg_color=#202020" \
    cargo run -p smearor-theme-dbus --example remote_control
```

## Producing

On the producer side, `StyleConfig::env_pairs()` renders the same
variables from a typed config - see [the model crate](model.md):

```rust
use smearor_theme_model::{ColorScheme, StyleConfig};

let config = StyleConfig { color_scheme: Some(ColorScheme::ForceDark), ..Default::default() };
for (name, value) in config.env_pairs() {
    command.env(name, value); // before spawn
}
```
