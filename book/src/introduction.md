# Introduction

`smearor-theme` is a GTK4 control object that recolors a running
application **without** restarting it or patching the theme. Create one
`ThemeControl` and you get the three ingredients of live theming:

- **Named-color overrides** - `@define-color` re-definitions and `:root`
  custom properties emitted through one `USER`-priority `CssProvider`, so
  every `@name` and `var(--name)` consumer across the app re-resolves at
  once - the same mechanism Gradience uses.
- **Color scheme** - `default`, `prefer-light`, `prefer-dark`,
  `force-light`, `force-dark` mapped onto `AdwStyleManager` (with the
  `adwaita` feature) or `gtk-interface-color-scheme`.
- **Theme name** - live `GtkSettings:gtk-theme-name` switching.

All state lives in GObject properties (`color-scheme`, `theme-name`,
`named-colors`), so `notify` subscribers observe every change path -
application code, D-Bus writes and environment overrides alike.

The crate pair ships two more integrations on top of the control:

- **`smearor-theme-dbus`** serves `io.smearor.Style1` at
  `/io/smearor/Style` so external tools - the smearor process manager in
  particular - can re-color and re-scheme the application at runtime -
  see [D-Bus Control](dbus.md).
- **`IO_SMEAROR_STYLE_*` environment variables** inject the same
  configuration at spawn time - see
  [Environment Variables](environment.md).

## Workspace layout

```
crates/
├── theme/   # the control: properties, provider, scheme/name application
└── dbus/    # io.smearor.Style1 service + env overrides
```

The control crate has no D-Bus dependency; consumers that need remote
control add the `smearor-theme-dbus` sibling crate.
