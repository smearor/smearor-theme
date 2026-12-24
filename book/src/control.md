# The ThemeControl

`ThemeControl` is a `glib::Object` registered as `SmearorThemeControl`.
It owns one lazily created `Gtk.CssProvider` installed at
`STYLE_PROVIDER_PRIORITY_USER` - the highest user-facing priority, above
theme and application providers.

## Properties

| Property | Type | Description |
|---|---|---|
| `color-scheme` | enum `ThemeScheme` | `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark` |
| `theme-name` | nullable `s` | requested `gtk-theme-name`; `None` keeps the GTK default |
| `named-colors` | variant `a{ss}` | `name -> normalized CSS color` overrides |

The properties hold the **requested** state. The setters additionally
push to GTK:

- `color-scheme` → `AdwStyleManager:color-scheme` (adwaita feature) or
  `gtk-interface-color-scheme`
- `theme-name` → `GtkSettings:gtk-theme-name`
- `named-colors` → reloads the provider (see
  [Named Colors](named-colors.md))

Because the state lives in properties, `connect_notify_local` observes
every change path - and the `io.smearor.Style1` service forwards it as
debounced `PropertiesChanged`.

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
`#rrggbb[aa]` form. Names must match `[a-zA-Z_-][a-zA-Z0-9_-]*`.

## Provider lifecycle

`install(&display)` installs the provider eagerly. Without it, the first
named-color change lazily installs on the default display - the control
is fully usable headless before `gtk4::init()` (map and `css()` work;
nothing reaches a screen).
