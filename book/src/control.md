# The ThemeControl

`ThemeControl` is a `glib::Object` registered as `SmearorThemeControl`.
It owns two lazily created `Gtk.CssProvider`s above
`STYLE_PROVIDER_PRIORITY_USER`: the pushed `stylesheet` at `USER + 1`
and the named-color overrides at `USER + 2` - so per-color overrides
beat the stylesheet's `:root` custom properties while its concrete
rules still outrank theme and application providers.

## Properties

| Property | Type | Description |
|---|---|---|
| `color-scheme` | enum `ColorScheme` | `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark` |
| `theme-name` | nullable `s` | requested `gtk-theme-name`; `None` keeps the GTK default |
| `named-colors` | variant `a{ss}` | `name -> normalized CSS color` overrides |
| `stylesheet` | `s` | inline CSS for the dedicated provider; `''` removes it |
| `style-mode` | enum `StyleMode` | `none`, `fixed` (default), `remember`, `follow` - declared rollout participation |

The properties hold the **requested** state. The setters additionally
push to GTK:

- `color-scheme` → `AdwStyleManager:color-scheme` (adwaita feature) or
  `gtk-interface-color-scheme`
- `theme-name` → `GtkSettings:gtk-theme-name`
- `named-colors` → reloads the overrides provider (see
  [Named Colors](named-colors.md))
- `stylesheet` → loads/removes the stylesheet provider
- `style-mode` → meta-state only; held and reported, no rendering side
  effect

Because the state lives in properties, `connect_notify_local` observes
every change path - and the `io.smearor.Style1` service forwards it as
debounced `PropertiesChanged`. The GObject names live in
`smearor_theme::theme::property_name` (`COLOR_SCHEME`, `THEME_NAME`,
`NAMED_COLORS`, `STYLESHEET`, `STYLE_MODE`), so specs, setters and
`notify` subscriptions share one literal.

## Named-color API

```rust,no_run
control.set_named_color("accent_color", "#dc0073")?;   // add/replace one
control.unset_named_color("accent_color");             // drop one
control.set_named_colors(map)?;                        // replace whole map
control.clear_named_colors();                          // drop all
control.named_colors();                                // BTreeMap snapshot
control.css();                                         // emitted block
```

Colors are validated through `smearor-commons-color`'s `Color<f64>`
parser (hex, `rgb()`/`rgba()`, `hsl()`/`hsla()`, CSS named colors - the
same vocabulary `io.smearor.Surface1` speaks) and stored in canonical
`#rrggbb[aa]` form. Names must match `[a-zA-Z_-][a-zA-Z0-9_-]*` and are
carried as `NamedColor`s - the map is a
`BTreeMap<NamedColor, String>`.

## StyleBackend implementation

`ThemeControl` implements [`StyleBackend`](backend.md) with
`StyleCapabilities::ALL`: the getter/setter pairs map onto the GObject
properties, `known_color_names` reports the full GTK/libadwaita
`@define-color` vocabulary (tracked against libadwaita 1.9), and `watch`
arms `connect_notify_local` over all pspecs. Serving the control on
D-Bus needs no adapter:

```rust,no_run
let service = StyleService::register_for_application(&application, &control);
```

## Provider lifecycle

`install(&display)` installs the overrides provider eagerly. Without
it, the first named-color change lazily installs on the default
display; the stylesheet provider installs likewise on the first
non-empty `stylesheet`. The control is fully usable headless before
`gtk4::init()` (map and `css()` work; nothing reaches a screen).
