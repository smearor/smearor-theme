# The Model Crate

`smearor-theme-model` is the wire vocabulary of `io.smearor.Style1`.
Everything in it is `std`-only at the default feature set, so headless
producers - the process manager, tests, tooling - can depend on the
contract without pulling GTK, D-Bus or compositor stacks. `serde` is
unconditional; `schemars`, `async-graphql` and `zbus` codecs live behind
feature gates named after their dependency, and `glib`/`gtk4`/`adwaita`
add the enum and settings conversions.

## What's inside

- **`property`** - one `DBusPropertyName` constant per declared contract
  property (`COLOR_SCHEME`, `THEME_NAME`, `NAMED_COLORS`, `STYLESHEET`,
  `STYLE_MODE`, `KNOWN_COLOR_NAMES`, `SUPPORTED_PROPERTIES`), shared by
  the service, the typed enum and the interface XML so wire names
  cannot drift.
- **`env`** - the `IO_SMEAROR_STYLE_*` variable names, one per writable
  property; producers write them before `exec`, consumers read them at
  startup.
- **`StyleProperty`** - the typed enum counterpart of the
  `(property-name, value)` pairs carried by `Properties.GetAll`/`Set`
  and `a{sv}` reports.
- **`StyleConfig` / `StyleReport`** - the desired-state seed and the
  read-only live mirror.
- **`StyleCapabilities`** - bitflags over the writable properties;
  which of them a backend honors.
- **`NamedColors` / `KnownColorNames` / `SupportedProperties`** - the
  property payload wrappers.
- **`ColorScheme`** - the scheme enum (`default`, `prefer-light`,
  `prefer-dark`, `force-light`, `force-dark`) with `Display`/`FromStr`
  wire names and `gtk4`/`adwaita`/`glib` conversions behind features.
- **`StyleMode`** - the participation enum (`none`, `fixed`,
  `remember`, `follow`) with `Display`/`FromStr` wire names and a
  `glib` conversion behind its feature.
- **Re-exports** - `NamedColor` from `smearor-commons-color`, so
  consumers need only this crate for the vocabulary.

## StyleProperty

One enum variant per contract property, carrying its typed value:

```rust
pub enum StyleProperty {
    ColorScheme(ColorScheme),
    ThemeName(String),
    NamedColors(NamedColors),
    Stylesheet(String),
    StyleMode(StyleMode),
    KnownColorNames(KnownColorNames),       // read-only
    SupportedProperties(SupportedProperties), // read-only
}
```

Three codecs connect it to the wire:

- `dbus_name()` - the D-Bus name declared in the interface XML;
- `Display` - the value's wire-string form, the same spelling the
  `IO_SMEAROR_STYLE_*` consumers accept;
- `from_wire(name, value)` - the fallible inverse, returning
  `InvalidStyleProperty::UnknownName` or `InvalidValue`.

Adding a contract property is a compile error in every `match` over the
enum - there is no stringly-typed fallback path. `is_writable()` marks
the read-only report properties, so writers (process-manager
forwarding) can skip them rather than reject each one. Behind the
`zbus` feature, `DBusVariantProperty::from_variant` decodes
`GetAll`/`PropertiesChanged` `(name, OwnedVariant)` pairs directly.

## StyleConfig - the desired-state seed

`StyleConfig` is the spawn-side twin of the writable properties: one
`Option` field per pick, `None` meaning "leave the variable absent so
the child keeps its own default". `env_pairs()` renders it into the
`(env name, value)` list a process manager injects at spawn; `apply()`
is the typed inverse used on the consumer side.

```rust
use smearor_theme_model::{ColorScheme, StyleConfig};

let config = StyleConfig {
    color_scheme: Some(ColorScheme::ForceDark),
    ..Default::default()
};
// [("IO_SMEAROR_STYLE_COLOR_SCHEME", "force-dark")]
let pairs = config.env_pairs();
```

Serialized `camelCase`
(`{"colorScheme":"prefer-dark","namedColors":{"accent_color":"#fff"}}`) -
with `schemars` enabled it also carries a JSON schema.

## StyleReport - the live mirror

`StyleReport` carries what the live backend *declares*:
`known_color_names` and `supported_properties`, filled from
`GetAll`/`PropertiesChanged` so consumers see the effective style
vocabulary without a second probe. Its `apply()` accepts the read-only
variants and ignores writable ones - the mirror image of
`StyleConfig::apply`.

```mermaid
graph LR
    subgraph Desired["desired state (writable)"]
        Config[StyleConfig]
        P1["ColorScheme · ThemeName · NamedColors<br/>Stylesheet · StyleMode"]
        Config --- P1
    end
    subgraph Live["live meta (read-only)"]
        Report[StyleReport]
        P2["KnownColorNames<br/>SupportedProperties"]
        Report --- P2
    end
    Config -->|"env_pairs() / apply()"| Wire[StyleProperty]
    Wire -->|"apply()"| Report
```

## StyleCapabilities

Bitflags (`u8`) over the writable properties - which of them a
`StyleBackend` honors:

```rust
StyleCapabilities::COLOR_SCHEME | StyleCapabilities::NAMED_COLORS
```

`KnownColorNames` and `SupportedProperties` are meta-information, not
capability bits: every backend serves them, so they live in
`ALWAYS_DECLARED` and `supports_property()` answers `true` for them even
on an empty flag set. The `SetNamedColor`/`UnsetNamedColor`/
`ClearNamedColors` methods follow the `NAMED_COLORS` flag.
`StyleCapabilities::ALL` is the `ThemeControl` path. The flag algebra -
`supports_property`, `supported_properties`, `interface_xml` filtering -
rides on `smearor-commons-contract`'s `ContractCapabilities`.
