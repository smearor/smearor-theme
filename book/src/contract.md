# The io.smearor.Style1 Contract

`io.smearor.Style1` is the D-Bus contract every smearor-integrated
application may implement. It is served on the application's own bus
connection:

| | |
|---|---|
| **Interface** | `io.smearor.Style1` |
| **Object path** | `/io/smearor/Style` |
| **Env prefix** | `IO_SMEAROR_STYLE` |

The interface XML lives in the service crate at
`crates/dbus/src/io.smearor.Style1.xml`; a unit test walks the declaration
and the dispatch enums in both directions, so the XML, the method parser
and the property table cannot drift apart.

## Desired state vs. meta-information

The contract separates *what the app should look like* from *what the
serving backend declares*:

- **Writable properties** carry desired picks. They apply immediately:
  `ColorScheme` pushes to `AdwStyleManager`/`gtk-interface-color-scheme`,
  `ThemeName` to `gtk-theme-name`, `NamedColors` reloads the overrides
  provider, `Stylesheet` loads its own dedicated provider. `StyleMode`
  is the exception: it is held and reported as the daemon's declared
  rollout participation, with no rendering side effect.
- **Read-only meta-information** (`KnownColorNames`,
  `SupportedProperties`) declares which named-color slots and which
  contract properties the serving backend honors - see
  [capabilities](backend.md#capabilities). They are *always declared*,
  even by a backend that honors nothing else.

All changes emit `org.freedesktop.DBus.Properties.PropertiesChanged`
after a 200 ms settle window, so a burst of writes collapses into one
signal.

## Properties

<figure class="diagram">
  <img src="img/contract.svg" alt="The contract properties in two groups: writable desired-state properties and read-only meta properties">
  <figcaption>writable picks, two capability listings - the meta pair is served by every backend</figcaption>
</figure>

| Property | Type | Access | Env variable | Meaning |
|---|---|---|---|---|
| `ColorScheme` | `s` | readwrite | `IO_SMEAROR_STYLE_COLOR_SCHEME` | Desired scheme: `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark` |
| `ThemeName` | `s` | readwrite | `IO_SMEAROR_STYLE_THEME_NAME` | Requested `gtk-theme-name`; `''` resets to the GTK default |
| `NamedColors` | `a{ss}` | readwrite | `IO_SMEAROR_STYLE_NAMED_COLORS` | `name -> CSS color` overrides; setting replaces the whole map |
| `Stylesheet` | `s` | readwrite | `IO_SMEAROR_STYLE_STYLESHEET` | Inline CSS in a dedicated provider at `USER + 1`; `''` removes it |
| `StyleMode` | `s` | readwrite | `IO_SMEAROR_STYLE_MODE` | `none`/`fixed`/`remember`/`follow` - declared rollout participation, held as meta-state |
| `KnownColorNames` | `as` | read | - | Named-color slots the backend honors in `NamedColors`/`SetNamedColor` |
| `SupportedProperties` | `as` | read | - | Property names the backend declares |

## Methods

Every writable property is reachable through a `GetX`/`SetX` method
pair; the three named-color calls are convenience for single-entry
edits. Read-only properties answer through the standard
`org.freedesktop.DBus.Properties` interface (`Get`/`GetAll`):

```
SetColorScheme(s value)         GetColorScheme() -> (s value)
SetThemeName(s value)           GetThemeName() -> (s value)
SetNamedColors(a{ss} value)     GetNamedColors() -> (a{ss} value)
SetStylesheet(s value)          GetStylesheet() -> (s value)
SetStyleMode(s value)           GetStyleMode() -> (s value)
SetNamedColor(s name, s color)
UnsetNamedColor(s name)
ClearNamedColors()
```

Unknown method names are answered with
`org.freedesktop.DBus.Error.UnknownMethod`; writes to read-only or
undeclared properties, parameter mismatches and rejected named-color
pairs are answered with `org.freedesktop.DBus.Error.InvalidArgs`.
`GetAll` reports every declared property.

## Signals

`PropertiesChanged` carries every property changed inside a **200 ms
settle window** - named-color bursts, D-Bus writes and application-side
changes collapse into a single emission once values settle. All
properties declare `EmitsChangedSignal=true`, so clients may rely on the
push notification instead of polling.

<img src="img/dbus-debounce.svg" alt="Changes inside the settle window collapse into one PropertiesChanged">

## Wire spellings

| Type | Spellings |
|---|---|
| `ColorScheme` | `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark` |
| `ThemeName` | any string; `''` resets to the GTK default |
| `NamedColors` | `a{ss}` map; env-string form `name=color;name2=color2`; empty clears all overrides |
| `Stylesheet` | inline CSS text; `''` removes the stylesheet provider |
| `StyleMode` | `none`, `fixed`, `remember`, `follow` |
| `KnownColorNames` / `SupportedProperties` | `as` list; wire-string form `name;name2` |
| color values | `#rrggbb[aa]`, `rgb()`/`rgba()`, `hsl()`/`hsla()`, CSS named colors - stored back as canonical `#rrggbb[aa]` |
| color names | `[a-zA-Z_-][a-zA-Z0-9_-]*` |
