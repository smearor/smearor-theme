# D-Bus interface `io.smearor.Style1`

Live theme control driven by a
[`StyleBackend`](crates/theme/src/backend.rs) — typically
[`ThemeControl`](crates/theme/src/theme/theme.rs) from the
`smearor-theme` crate: color scheme, theme name, a pushed stylesheet
(`USER + 1` `GtkCssProvider`) and named-color overrides (`USER + 2`,
above the stylesheet so overrides beat its `:root` variables).
Served by the
`smearor-theme-dbus` crate
([`StyleService`](crates/dbus/src/service.rs)) on the host application's
own D-Bus connection. The served surface is filtered through the
backend's `StyleCapabilities`, so a partial backend declares only what
it honors (`KnownColorNames`/`SupportedProperties` are always
declared).

| | |
|---|---|
| Interface | `io.smearor.Style1` |
| Object path | `/io/smearor/Style` |
| Well-known name (NewsFlash) | `io.gitlab.news_flash.NewsFlash` |

## Methods

| Method | Signature | Description |
|---|---|---|
| `SetColorScheme` | `(s scheme) → ()` | `default`, `prefer-light`, `prefer-dark`, `force-light`, `force-dark`. Maps to `AdwStyleManager` (or `gtk-interface-color-scheme` without libadwaita). |
| `GetColorScheme` | `() → (s scheme)` | Currently requested scheme, same vocabulary. |
| `SetThemeName` | `(s name) → ()` | `GtkSettings:gtk-theme-name`; empty string resets. Mostly moot under libadwaita (`Adwaita-empty` is pinned). |
| `GetThemeName` | `() → (s name)` | The requested theme name, `''` when unset. |
| `SetNamedColors` | `(a{ss} colors) → ()` | Replaces the whole override map atomically. |
| `GetNamedColors` | `() → (a{ss} colors)` | Map of active overrides: name → normalized hex color. |
| `SetNamedColor` | `(s name, s color) → ()` | Add or replace one named-color override; `color` must parse in the `io.smearor.*` vocabulary (`#rrggbb[aa]`, `rgb()`/`rgba()`, `hsl()`/`hsla()`, named colors). See [NAMED_COLORS.md](NAMED_COLORS.md). |
| `UnsetNamedColor` | `(s name) → ()` | Drop one override; unknown names are ignored. |
| `ClearNamedColors` | `() → ()` | Drop all overrides, reverting to theme colors. |
| `SetStylesheet` | `(s css) → ()` | Load inline CSS into the dedicated stylesheet provider (`USER + 1`); `''` removes it. |
| `GetStylesheet` | `() → (s css)` | The current stylesheet text, `''` when none. |
| `SetStyleMode` | `(s mode) → ()` | `none`, `fixed`, `remember` or `follow` - the daemon's declared rollout participation for this app (meta-state; no rendering side effect). |
| `GetStyleMode` | `() → (s mode)` | The current mode declaration. |

Every `Set<Name>`/`Get<Name>` pair mirrors
`org.freedesktop.DBus.Properties.Set`/`Get` on the equally-named
property; `SetNamedColor`, `UnsetNamedColor` and `ClearNamedColors` are
the targeted convenience calls for single-entry map edits.

## Properties

The writable properties carry the requested style state; the two
read-only meta properties report what the serving backend declares.
Color values travel as strings - they accept the `io.smearor.*`
vocabulary on write and read back as canonical hex strings.

| Property | Type | Access | Description |
|---|---|---|---|
| `ColorScheme` | `s` | readwrite | `default` / `prefer-light` / `prefer-dark` / `force-light` / `force-dark`. |
| `ThemeName` | `s` | readwrite | Requested `gtk-theme-name`; `''` = unset. |
| `NamedColors` | `a{ss}` | readwrite | `name -> CSS color` overrides; setting replaces the whole map. Provider priority `USER + 2` - above the stylesheet. |
| `Stylesheet` | `s` | readwrite | Inline CSS in a dedicated provider at `USER + 1`; `''` removes it. Its concrete rules outrank theme/application CSS; its `:root` variables lose against `NamedColors`. |
| `StyleMode` | `s` | readwrite | `none`/`fixed`/`remember`/`follow` - the declared rollout participation; held and reported, never acted on by the app. |
| `KnownColorNames` | `as` | read | Named-color slots the backend honors in `NamedColors`/`SetNamedColor`. `ThemeControl` reports the GTK/libadwaita `@define-color` vocabulary (tracked against libadwaita 1.9). |
| `SupportedProperties` | `as` | read | Property names the backend declares - the capability-filtered contract surface. |

The meta properties answer through `org.freedesktop.DBus.Properties.Get`/
`GetAll` and declare no `Set*`/`Get*` convenience methods of their own.

## Signals

`org.freedesktop.DBus.Properties.PropertiesChanged` carries every
property changed inside a 200 ms settle window - named-color bursts,
D-Bus writes and application-side changes alike collapse into a single
emission once the values settle. All properties declare
`org.freedesktop.DBus.Property.EmitsChangedSignal=true`, so clients may
rely on the push notification instead of polling.

## Environment variables

The process manager passes the spawn-time configuration via
`IO_SMEAROR_STYLE_*` environment variables - one per property, named
after the D-Bus property below the `IO_SMEAROR_STYLE` prefix
(`smearor_theme_dbus::ENV_PREFIX`).
`EnvironmentOverrides::from_env().apply(&control)` applies them all
through the property setters; unparsable values are skipped with a
warning.

| Variable | Format |
|---|---|
| `IO_SMEAROR_STYLE_COLOR_SCHEME` | `default`/`prefer-light`/`prefer-dark`/`force-light`/`force-dark` |
| `IO_SMEAROR_STYLE_THEME_NAME` | theme name; empty resets |
| `IO_SMEAROR_STYLE_NAMED_COLORS` | `name=color;name2=color2`; empty clears |
| `IO_SMEAROR_STYLE_STYLESHEET` | inline CSS text; empty removes the stylesheet |
| `IO_SMEAROR_STYLE_MODE` | `none`/`fixed`/`remember`/`follow` |

## Mechanism

`SetNamedColor` validates the name (`[a-zA-Z_-][a-zA-Z0-9_-]*`) and the
color, then reloads one lazily-created `USER + 2`-priority
`CssProvider`. The `Stylesheet` provider sits one level below at
`USER + 1`: a theme may ship base styling via `Stylesheet` while
daemon-pushed named colors still win against its `:root` custom
properties.

For every name it emits **both** forms, because modern libadwaita
consumes colors as CSS custom properties:

```css
@define-color window_fg_color #ff0000;  /* @name consumers */
:root { --window-fg-color: #ff0000; }   /* var(--…) consumers */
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

# Replace the whole map at once:
gdbus call --session --dest $DEST --object-path $OBJ \
    --method org.freedesktop.DBus.Properties.Set io.smearor.Style1 NamedColors "<{'accent_color': '#dc0073'}>"

# Reset everything:
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.ClearNamedColors
gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetColorScheme default
```
