# D-Bus interface `io.smearor.Style1`

Live theme control driven by [`ThemeControl`](src/theme/theme.rs) from the
`smearor-theme` crate — color scheme, theme name and per-name color
overrides via a `USER`-priority `GtkCssProvider`. Implemented by the host
application.

| | |
|---|---|
| Interface | `io.smearor.Style1` |
| Object path | `/io/smearor/Style` |
| Well-known name (NewsFlash) | `io.gitlab.news_flash.NewsFlash` |

## Methods

| Method | Signature | Description |
|---|---|---|
| `SetColorScheme` | `(s scheme) → ()` | `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark`. Maps to `AdwStyleManager` (or `gtk-application-prefer-dark-theme` without libadwaita). |
| `GetColorScheme` | `() → (s scheme)` | Currently applied scheme, same vocabulary. |
| `SetThemeName` | `(s name) → ()` | `GtkSettings:gtk-theme-name`; empty string resets. Mostly moot under libadwaita (`Adwaita-empty` is pinned). |
| `GetThemeName` | `() → (s name)` | The theme name GTK currently resolves. |
| `SetNamedColor` | `(s name, s color) → ()` | Named-color override; `color` must parse via `RGBA::parse` (`rgba(…)`, `#rrggbb`, web color names). See [NAMED_COLORS.md](NAMED_COLORS.md). |
| `UnsetNamedColor` | `(s name) → ()` | Drop one override; unknown names are ignored. |
| `ClearNamedColors` | `() → ()` | Drop all overrides, reverting to theme colors. |

## Properties

| Property | Type | Access | Description |
|---|---|---|---|
| `ColorScheme` | `s` | read | `default` / `prefer-light` / `prefer-dark` / `force-light` / `force-dark`. |
| `ThemeName` | `s` | read | Resolved GTK theme name (`Adwaita-empty` under libadwaita). |
| `NamedColors` | `a{ss}` | read | Map of active overrides: name → CSS color string. |

## Signals

None — properties are read-only pulls; no `PropertiesChanged` is emitted.

## Mechanism

`SetNamedColor` validates the name (`[a-zA-Z_-][a-zA-Z0-9_-]*`) and the
color, then reloads one lazily-created `USER`-priority `CssProvider`.
For every name it emits **both** forms, because modern libadwaita
consumes colors as CSS custom properties:

```css
@define-color window_fg_color rgb(255,0,0);  /* @name consumers */
:root { --window-fg-color: rgb(255,0,0); }   /* var(--…) consumers */
```

(`_` in the name becomes `-` in the variable.) The `@define-color` alone
wins `lookup_color` but does **not** re-resolve libadwaita's own `:root`
custom-property declarations — the `:root` rule is required for
`var(--window-fg-color)`-style consumers, which is what current
libadwaita widgets use.

Errors are returned as `org.freedesktop.DBus.Error.InvalidArgs`
(`invalid CSS color: …`, `invalid named color: …`, `invalid color
scheme: …`).

Named-color overrides feed straight into `io.smearor.Surface1`'s
`color-mix(@window_bg_color, …)` child-background rule — recoloring also
retints the translucency layers.

## Examples

```bash
DEST=io.gitlab.news_flash.NewsFlash
OBJ=/io/smearor/Style
IF=io.smearor.Style1

# Dark mode:
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetColorScheme prefer-dark

# Red sidebar (left column) and green article list (middle column):
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetNamedColor sidebar_bg_color "rgb(120,20,20)"
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetNamedColor secondary_sidebar_bg_color "rgb(20,80,20)"

# Inspect active overrides:
gdbus call --session --dest $DEST --object-path $OBJ \
    --method org.freedesktop.DBus.Properties.Get io.smearor.Style1 NamedColors

# Reset everything:
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.ClearNamedColors
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetColorScheme default
```
