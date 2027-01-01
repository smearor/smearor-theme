# Named Colors

Every override in `named-colors` emits **both** declaration forms into
the provider:

```css
@define-color window_fg_color #ff0000;  /* @name consumers */
:root { --window-fg-color: #ff0000; }   /* var(--name) consumers */
```

(`_` in the name becomes `-` in the variable.)

Both are needed: the `@define-color` alone wins `lookup_color` and every
`@name` consumer, but does **not** re-resolve libadwaita's own `:root`
custom-property declarations - modern libadwaita widgets consume
`var(--window-fg-color)` style variables, so the `:root` rule is what
re-colors them.

A single `load_from_string` per change re-resolves the whole cascade:
chained definitions (`@define-color a @b`) and `color-mix()` expressions
referencing the overridden names recompute automatically.

<figure class="diagram">
  <img src="img/named-color-cascade.svg" alt="One override emits @define-color and a :root custom property into the USER + 2 provider, above the pushed stylesheet at USER + 1; one reload re-resolves @name and var(--name) consumers alike">
  <figcaption>one provider reload re-resolves both consumer kinds across the whole app</figcaption>
</figure>

## Known color names

The read-only `KnownColorNames` contract property reports the slots the
backend honors in `NamedColors`/`SetNamedColor`. `ThemeControl` answers
the full GTK/libadwaita `@define-color` vocabulary - the standalone
palette (`blue_1`..`dark_5`), the semantic colors (`window_*`,
`view_*`, `headerbar_*`, `insensitive_*`, ...) and the `theme_*`
GTK3-compat palette, tracked against libadwaita 1.9's 108 names. GTK
accepts any CSS identifier, so the list is advisory, not exhaustive -
it tells `io.smearor.Style1` clients which slots re-resolve theme
declarations.

## Palette bulk-apply

`set_named_colors` replaces the map atomically - one provider reload,
one `notify`. With `smearor-commons-color`'s palettes a theme apply is:

```rust,no_run
use smearor_commons_color::{Color, NamedColor, PaletteDefinition, SMEAROR};
use std::collections::BTreeMap;

let map: BTreeMap<NamedColor, String> = SMEAROR
    .iter()
    .map(|(slot, color)| (NamedColor::from(slot.name().replace('-', "_")), Color::<f64>::from(*color).to_string()))
    .collect();
control.set_named_colors(map)?;
```

## Catalog

The default libadwaita color catalog - which names recolor what - lives
in [NAMED_COLORS.md](https://github.com/smearor/smearor-theme/blob/main/NAMED_COLORS.md).
