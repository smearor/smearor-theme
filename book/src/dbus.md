# D-Bus Control

`smearor-theme-dbus` serves `io.smearor.Style1` at `/io/smearor/Style` on
the application's own D-Bus connection:

```rust,no_run
let service = StyleService::register_for_application(application, &control);
// Keep `service` alive - dropping it unregisters the object.
```

## Contract

| Method | Signature | Description |
|---|---|---|
| `SetColorScheme` / `GetColorScheme` | `(s)` / `() → (s)` | Scheme name |
| `SetThemeName` / `GetThemeName` | `(s)` / `() → (s)` | Theme name; `''` = unset |
| `SetNamedColors` / `GetNamedColors` | `(a{ss})` / `() → (a{ss})` | Whole-map replace / read |
| `SetNamedColor` | `(s name, s color)` | Add or replace one override |
| `UnsetNamedColor` | `(s name)` | Drop one override |
| `ClearNamedColors` | `()` | Drop all overrides |

| Property | Type | Access |
|---|---|---|
| `ColorScheme` | `s` | readwrite |
| `ThemeName` | `s` | readwrite |
| `NamedColors` | `a{ss}` | readwrite |

The `Set<Name>`/`Get<Name>` pairs mirror
`org.freedesktop.DBus.Properties.Set`/`Get`; the three named-color calls
are convenience for single-entry edits (no `a{ss}` payload needed).

## Signals

`org.freedesktop.DBus.Properties.PropertiesChanged` carries every
property changed inside a **200 ms settle window** - named-color bursts,
D-Bus writes and application-side changes collapse into a single
emission once values settle.

<img src="img/dbus-debounce.svg" alt="Changes inside the settle window collapse into one PropertiesChanged">

## Examples

```sh
DEST=<app-id>
OBJ=/io/smearor/Style
IF=io.smearor.Style1

gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetColorScheme prefer-dark

gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetNamedColor accent_color "#04e762"

gdbus call --session --dest $DEST --object-path $OBJ \
    --method org.freedesktop.DBus.Properties.Set io.smearor.Style1 \
    NamedColors "<{'accent_color': '#dc0073', 'window_bg_color': '#202020'}>"
```
