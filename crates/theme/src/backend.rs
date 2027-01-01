use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::PspecName;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::KnownColorNames;
use smearor_theme_model::NamedColor;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleCapabilities;
use smearor_theme_model::StyleMode;
use std::fmt::Debug;

/// Semantics behind `io.smearor.Style1` - which object holds the theme
/// state and which of the contract properties are honored.
///
/// [`Self::capabilities`] gates the D-Bus surface; [`Self::watch`] is
/// the change source the service needs instead of GObject `notify`, so
/// GObject-free backends (engines) can serve the contract directly.
///
/// Getters and setters come in symmetric pairs per contract property.
/// A default setter is a no-op and a default getter answers the
/// property's default value - together they mark the property
/// unsupported. `apply_named_color`/`unset_named_color`/
/// `clear_named_colors` serve the three named-color methods rather than
/// property writes, and `known_color_names` backs the read-only
/// `KnownColorNames` property.
pub trait StyleBackend: Debug {
    /// `ColorScheme` - the dark/light preference.
    fn color_scheme(&self) -> ColorScheme {
        ColorScheme::default()
    }

    /// Writes `ColorScheme` - no-op when unsupported.
    fn set_color_scheme(&self, _scheme: ColorScheme) {}

    /// `ThemeName` - the `gtk-theme-name`; `""` reports the GTK default.
    fn theme_name(&self) -> String {
        String::new()
    }

    /// Writes `ThemeName` - `None` resets to the GTK default; no-op when
    /// unsupported.
    fn set_theme_name(&self, _name: Option<&str>) {}

    /// `NamedColors` - the current override map (`name -> CSS color`).
    fn named_colors(&self) -> NamedColors {
        NamedColors::default()
    }

    /// Writes `NamedColors` atomically. Returns whether the backend
    /// accepted the map - `false` rejects the D-Bus `Set` call.
    fn set_named_colors(&self, _colors: NamedColors) -> bool {
        false
    }

    /// `SetNamedColor` - adds or replaces one override. Returns whether
    /// the backend accepted the pair - `false` rejects the D-Bus call.
    fn apply_named_color(&self, _name: &NamedColor, _color: &str) -> bool {
        false
    }

    /// `UnsetNamedColor` - drops one override.
    fn unset_named_color(&self, _name: &NamedColor) {}

    /// `ClearNamedColors` - drops all overrides.
    fn clear_named_colors(&self) {}

    /// `Stylesheet` - the current CSS text (`""` when none).
    fn stylesheet(&self) -> String {
        String::new()
    }

    /// Writes `Stylesheet` - the empty string removes the stylesheet;
    /// no-op when unsupported.
    fn set_stylesheet(&self, _css: &str) {}

    /// `StyleMode` - the declared rollout participation.
    fn style_mode(&self) -> StyleMode {
        StyleMode::default()
    }

    /// Writes `StyleMode` - meta-state; no-op when unsupported.
    fn set_style_mode(&self, _mode: StyleMode) {}

    /// `KnownColorNames` - the slot vocabulary the backend honors;
    /// read-only, so there is no setter.
    fn known_color_names(&self) -> KnownColorNames {
        KnownColorNames::default()
    }

    /// The contract properties this backend honors; gates the D-Bus
    /// surface (filtered `interface_xml`, `SupportedProperties`,
    /// caps-checked `Set`). `KnownColorNames` is always declared and
    /// not part of the flags.
    fn capabilities(&self) -> StyleCapabilities {
        StyleCapabilities::empty()
    }

    /// Change source replacing GObject `notify`: `callback` fires with
    /// the typed `PspecName` of every changed property. The return value
    /// is a drop-guard disconnecting the watch; `None` means the backend
    /// never reports spontaneous changes.
    ///
    /// Notify rule: a backend whose *capabilities* change fires
    /// `supported-properties`; a backend that reloads its named-color
    /// vocabulary fires `known-color-names` alone - the caps do not
    /// change with the vocabulary.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let _ = callback;
        None
    }

    /// Periodic-diff hook for signal-free sources: a host with a
    /// frame/tick loop calls `poll` once per tick; the backend
    /// re-reads its source, diffs against the last seen value and
    /// fires the armed `watch` callback on a moved property. The
    /// default does nothing - sources with a real change signal (and
    /// control-path backends that fire directly) do not need it.
    fn poll(&self) {}
}

/// The change-report callback [`StyleBackend::watch`] receives: fired
/// with the `PspecName` of every property the backend changed.
pub type WatchCallback = Box<dyn Fn(PspecName<'static>)>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::theme::ThemeControl;
    use smearor_theme_model::property;

    #[test]
    fn control_is_full_capabilities() {
        let control = ThemeControl::new();
        assert_eq!(control.capabilities(), StyleCapabilities::ALL);
        assert!(control.capabilities().supports_property(property::KNOWN_COLOR_NAMES));
    }

    #[test]
    fn known_color_names_emit_define_color() {
        let control = ThemeControl::new();
        let names = control.known_color_names();
        assert!(!names.is_empty());
        for name in names.as_slice() {
            control
                .set_named_color(name.as_str(), "#ff0000")
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }
        let css = control.css();
        for name in names.as_slice() {
            assert!(css.contains(&format!("@define-color {} #ff0000;", name.as_str())), "{name} missing in {css}");
        }
    }
}
