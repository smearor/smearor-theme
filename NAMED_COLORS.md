# Named Colors

Named colors usable with `io.smearor.Style1` `SetNamedColor` /
`ThemeControl::set_named_color`. `SetNamedColor` emits both an
`@define-color` redefinition and a `:root` custom property (name with `_`
replaced by `-`), so both GTK3-style `@name` consumers and modern
libadwaita `var(--name)` consumers pick the override up.

Values below are the defaults shipped by libadwaita 1.x
(`Adwaita-empty`). Applications may redefine any of them — NewsFlash does
via its `recoloring` provider at `STYLE_PROVIDER_PRIORITY_THEME + 2`;
the overrides provider at `USER + 2` still wins.

Provider layering inside `ThemeControl`: a pushed `Stylesheet` rides at
`USER + 1`, the `NamedColors` overrides at `USER + 2` — so a theme's
stylesheet may declare `:root` custom properties and base rules while
per-color daemon overrides still beat them in the cascade.

## Window & views

| Named color | Custom property | Light | Dark | Paints |
|---|---|---|---|---|
| `window_bg_color` | `--window-bg-color` | `#fafafb` | `#222226` | Window background |
| `window_fg_color` | `--window-fg-color` | `RGB(0 0 6 / 80%)` | `white` | Window text |
| `view_bg_color` | `--view-bg-color` | `#ffffff` | `#1d1d20` | Content/list views |
| `view_fg_color` | `--view-fg-color` | `RGB(0 0 6 / 80%)` | `white` | View text |
| `thumbnail_bg_color` | `--thumbnail-bg-color` | `#ffffff` | `#39393d` | Thumbnails |
| `thumbnail_fg_color` | `--thumbnail-fg-color` | `RGB(0 0 6 / 80%)` | `white` | Thumbnail text |
| `shade_color` | `--shade-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 25%)` | Generic shading |
| `borders` | — | `currentColor 15%` | `currentColor 50%` | Borders |
| `unfocused_borders` | — | `@borders` | `@borders` | Unfocused borders |
| `scrollbar_outline_color` | `--scrollbar-outline-color` | `white` | `RGB(0 0 12 / 95%)` | Scrollbar outline |

## Headerbar

| Named color | Custom property | Light | Dark |
|---|---|---|---|
| `headerbar_bg_color` | `--headerbar-bg-color` | `#ffffff` | `#2e2e32` |
| `headerbar_fg_color` | `--headerbar-fg-color` | `RGB(0 0 6 / 80%)` | `white` |
| `headerbar_border_color` | `--headerbar-border-color` | `RGB(0 0 6 / 80%)` | `white` |
| `headerbar_backdrop_color` | `--headerbar-backdrop-color` | `@window_bg_color` | `@window_bg_color` |
| `headerbar_shade_color` | `--headerbar-shade-color` | `RGB(0 0 6 / 12%)` | `RGB(0 0 6 / 36%)` |
| `headerbar_darker_shade_color` | `--headerbar-darker-shade-color` | `RGB(0 0 6 / 12%)` | `RGB(0 0 12 / 90%)` |

## Sidebars

The sidebar colors apply to `AdwNavigationSplitView`/`AdwOverlaySplitView`
sidebar pages; `secondary_sidebar_*` targets a second nested sidebar
(split-view inside a split-view). `backdrop` variants paint the
unfocused-window state.

| Named color | Custom property | Light | Dark |
|---|---|---|---|
| `sidebar_bg_color` | `--sidebar-bg-color` | `#ebebed` | `#2e2e32` |
| `sidebar_fg_color` | `--sidebar-fg-color` | `RGB(0 0 6 / 80%)` | `white` |
| `sidebar_backdrop_color` | `--sidebar-backdrop-color` | `#f2f2f4` | `#28282c` |
| `sidebar_border_color` | `--sidebar-border-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 36%)` |
| `sidebar_shade_color` | `--sidebar-shade-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 25%)` |
| `secondary_sidebar_bg_color` | `--secondary-sidebar-bg-color` | `#f3f3f5` | `#28282c` |
| `secondary_sidebar_fg_color` | `--secondary-sidebar-fg-color` | `RGB(0 0 6 / 80%)` | `white` |
| `secondary_sidebar_backdrop_color` | `--secondary-sidebar-backdrop-color` | `#f6f6fa` | `#252529` |
| `secondary_sidebar_border_color` | `--secondary-sidebar-border-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 36%)` |
| `secondary_sidebar_shade_color` | `--secondary-sidebar-shade-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 25%)` |

NewsFlash columns (default layout): left feed/tag sidebar =
`sidebar_bg_color`, middle article list = `secondary_sidebar_bg_color`,
right article view = `view_bg_color`.

## Cards, dialogs, popovers

| Named color | Custom property | Light | Dark |
|---|---|---|---|
| `card_bg_color` | `--card-bg-color` | `#ffffff` | `RGB(255 255 255 / 8%)` |
| `card_fg_color` | `--card-fg-color` | `RGB(0 0 6 / 80%)` | `white` |
| `card_shade_color` | `--card-shade-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 36%)` |
| `dialog_bg_color` | `--dialog-bg-color` | `#fafafb` | `#36363a` |
| `dialog_fg_color` | `--dialog-fg-color` | `RGB(0 0 6 / 80%)` | `white` |
| `popover_bg_color` | `--popover-bg-color` | `#ffffff` | `#36363a` |
| `popover_fg_color` | `--popover-fg-color` | `RGB(0 0 6 / 80%)` | `white` |
| `popover_shade_color` | `--popover-shade-color` | `RGB(0 0 6 / 7%)` | `RGB(0 0 6 / 25%)` |

## Accent & status colors

Each status family: `*_bg_color` = filled surfaces, `*_fg_color` = text on
those surfaces, `*_color` = standalone usage (links, labels, icons).

| Family | `*_bg_color` (light / dark) | `*_fg_color` | `*_color` |
|---|---|---|---|
| `accent` | `#3584e4` / `#78aeed`-ish | `white` | derived via `oklab` from bg |
| `destructive` | `@red_3` / `@red_4` | `white` | derived |
| `success` | `@green_4` / `@green_5` | `white` | derived |
| `warning` | `#cd9309` / `@yellow_5` | `RGB(0 0 0 / 80%)` | derived |
| `error` | `@red_3` / `@red_4` | `white` | derived |

Note: since GTK 4.24 `GtkSettings:gtk-accent-color` supplies
`accent_color` at `SETTINGS` priority — NewsFlash therefore writes
`--accent-color` as a custom property directly. `SetNamedColor accent_color …`
emits both forms, so it still works.

## Misc semantic colors

| Named color | Resolves to |
|---|---|
| `insensitive_bg_color` | `color-mix(@window_bg_color 60%, @view_bg_color)` |
| `insensitive_fg_color` | `color-mix(@window_fg_color 50%, transparent)` |
| `insensitive_base_color` | `@view_bg_color` |
| `unfocused_insensitive_color` | `@insensitive_bg_color` |

## GTK compatibility aliases (`theme_*`)

Legacy names kept for apps/styles still referencing GTK3-era variables:

| Named color | Resolves to |
|---|---|
| `theme_bg_color` | `@window_bg_color` |
| `theme_fg_color` | `@window_fg_color` |
| `theme_base_color` | `@view_bg_color` |
| `theme_text_color` | `@view_fg_color` |
| `theme_selected_bg_color` | `@accent_bg_color` |
| `theme_selected_fg_color` | `@accent_fg_color` |
| `theme_unfocused_bg_color` | `@window_bg_color` |
| `theme_unfocused_fg_color` | `@window_fg_color` |
| `theme_unfocused_base_color` | `@view_bg_color` |
| `theme_unfocused_text_color` | `@view_fg_color` |
| `theme_unfocused_selected_bg_color` | `@accent_bg_color` |
| `theme_unfocused_selected_fg_color` | `@accent_fg_color` |

## Palette scales

Pure palette constants; overriding them shifts everything derived.

| Scale | 1 → 5 |
|---|---|
| `blue_1` … `blue_5` | `#99c1f1 #62a0ea #3584e4 #1c71d8 #1a5fb4` |
| `green_1` … `green_5` | `#8ff0a4 #57e389 #33d17a #2ec27e #26a269` |
| `yellow_1` … `yellow_5` | `#f9f06b #f8e45c #f6d32d #f5c211 #e5a50a` |
| `orange_1` … `orange_5` | `#ffbe6f #ffa348 #ff7800 #e66100 #c64600` |
| `red_1` … `red_5` | `#f66151 #ed333b #e01b24 #c01c28 #a51d2d` |
| `purple_1` … `purple_5` | `#dc8add #c061cb #9141ac #813d9c #613583` |
| `brown_1` … `brown_5` | `#cdab8f #b5835a #986a44 #865e3c #63452c` |
| `light_1` … `light_5` | `#ffffff #f6f5f4 #deddda #c0bfbc #9a9996` |
| `dark_1` … `dark_5` | `#77767b #5e5c64 #3d3846 #241f31 #000000` |

## NewsFlash additions

Defined by NewsFlash's `recoloring` provider (`src/themes/style_manager.rs`),
not by Adwaita — overridable the same way:

| Named color | Used for |
|---|---|
| `dark_fill_bg_color` | `headerbar_bg_color` alias for dark fills |
| `source_foreground` | Inline code / code blocks in articles |
| `source_border` | Code-block border |
| `source_background` | Code-block background |

Custom properties NewsFlash sets directly: `--accent-color`,
`--accent-bg-color`, `--accent-fg-color` (writable via `SetNamedColor`
with the `accent_color`/`accent_bg_color`/`accent_fg_color` names).
