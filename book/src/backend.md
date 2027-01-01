# The StyleBackend Trait

`StyleBackend` is the semantics behind `io.smearor.Style1` - which
object holds the style state and which of the contract properties are
honored. The D-Bus service is backend-agnostic: it serves any
`Rc<dyn StyleBackend>`, so game engines, panel adapters and test doubles
can expose the contract without a GTK control.

```mermaid
graph TD
    Service["StyleService<br/>(io.smearor.Style1)"]
    Trait{{"StyleBackend"}}
    Control["ThemeControl<br/>capabilities: ALL"]
    Engine["engine-side adapter<br/>capabilities: partial"]
    Mock["test double<br/>capabilities: minimal"]

    Service --> Trait
    Trait -.implements.- Control
    Trait -.implements.- Engine
    Trait -.implements.- Mock
```

## Getter/setter pairs

Getters and setters come in symmetric pairs per writable contract
property. **A default setter is a no-op and a default getter answers the
property's default value** - together they mark the property
unsupported:

```rust
pub trait StyleBackend: Debug {
    fn color_scheme(&self) -> ColorScheme { ColorScheme::default() }
    fn set_color_scheme(&self, _scheme: ColorScheme) {}

    fn theme_name(&self) -> String { String::new() }
    fn set_theme_name(&self, _name: Option<&str>) {}

    fn named_colors(&self) -> NamedColors { NamedColors::default() }
    fn set_named_colors(&self, _colors: NamedColors) -> bool { false }

    fn stylesheet(&self) -> String { String::new() }
    fn set_stylesheet(&self, _css: &str) {}

    fn style_mode(&self) -> StyleMode { StyleMode::default() }
    fn set_style_mode(&self, _mode: StyleMode) {}
    // …
}
```

`set_named_colors` has **set-replace semantics**: the backend applies
exactly the given map, and its `bool` answer decides whether the D-Bus
`Set` call succeeds.

## Named-color methods

Three methods serve the contract's single-entry calls rather than
property writes:

```rust
fn apply_named_color(&self, _name: &NamedColor, _color: &str) -> bool { false }
fn unset_named_color(&self, _name: &NamedColor) {}
fn clear_named_colors(&self) {}
```

`apply_named_color` answers whether the backend accepted the pair -
`false` rejects the D-Bus `SetNamedColor` call with `InvalidArgs`, so a
backend can enforce its own slot vocabulary.

## KnownColorNames

```rust
fn known_color_names(&self) -> KnownColorNames { KnownColorNames::default() }
```

Backs the read-only `KnownColorNames` property - the slot vocabulary the
backend honors in `NamedColors`/`SetNamedColor`. A GTK backend reports
the `accent_*`/`window_*`/`view_*` libadwaita names; an engine backend
reports its own accent slots. It is no capability bit: every backend
serves it, even one declaring nothing else.

## Capabilities

`capabilities()` gates the entire D-Bus surface:

```rust
fn capabilities(&self) -> StyleCapabilities { StyleCapabilities::empty() }
```

- **Filtered introspection** - `interface_xml` rewrites the interface
  XML to declare only the honored properties (plus the always-declared
  `KnownColorNames`/`SupportedProperties`).
- **`SupportedProperties`** - the meta-property reports the declared
  names.
- **Caps-checked writes** - `Properties.Set`/`SetX` on an undeclared
  property is rejected with `InvalidArgs` before the setter runs.

## watch - GObject-free change reporting

`watch` is the change source the service needs *instead* of GObject
`notify`:

```rust
fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> { None }
```

`callback` fires with the `PspecName` of every changed property; the
return value is a drop-guard disconnecting the watch, and `None` means
the backend never reports spontaneous changes. The notify rule: a
backend whose *capabilities* change fires `supported-properties`; a
backend that reloads its named-color vocabulary fires
`known-color-names` alone - the caps do not change with the vocabulary.

`ThemeControl`'s implementation arms `connect_notify_local` over all
pspecs and returns a guard that disconnects on drop - declaring
`StyleCapabilities::ALL`.
