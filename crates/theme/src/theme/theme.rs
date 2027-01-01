use crate::theme::imp::theme_control::ThemeControlImpl;
use glib::Object;
use glib::Variant;
use gtk4::STYLE_PROVIDER_PRIORITY_USER;
use gtk4::Settings;
use gtk4::gdk::Display;
use gtk4::style_context_add_provider_for_display;
use gtk4::style_context_remove_provider_for_display;
use gtk4::subclass::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_color::NamedColor;
use smearor_theme_model::ColorScheme;
use std::collections::BTreeMap;
use std::str::FromStr;
use thiserror::Error;
use tracing::warn;

/// The stylesheet provider's priority: above `USER` so pushed theme
/// CSS outranks the application's own user stylesheets, but below the
/// named-color overrides.
const STYLESHEET_PROVIDER_PRIORITY: u32 = STYLE_PROVIDER_PRIORITY_USER + 1;

/// The named-color overrides' provider priority: above the
/// stylesheet, so daemon-pushed `@define-color`/`:root` rules beat
/// the stylesheet's custom properties.
const OVERRIDES_PROVIDER_PRIORITY: u32 = STYLE_PROVIDER_PRIORITY_USER + 2;

/// Errors reported by [`ThemeControl`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ThemeError {
    /// The color string is not a CSS color GTK understands.
    #[error("invalid CSS color: {0}")]
    InvalidColor(String),

    /// The named-color identifier contains characters GTK forbids.
    #[error("invalid named color: {0}")]
    InvalidName(String),

    /// The color scheme string is none of the known schemes.
    #[error("invalid color scheme: {0}")]
    InvalidScheme(String),
}

glib::wrapper! {
    /// Live theme control: named-color overrides, color scheme, theme
    /// name and a pushed stylesheet applied through two `Gtk.CssProvider`s -
    /// the stylesheet at `USER + 1`, the named-color overrides at
    /// `USER + 2`.
    ///
    /// Named colors are kept in a map; every change rebuilds one
    /// `@define-color` block and reloads the provider, so re-definitions
    /// re-resolve all declarations referencing the variables across the
    /// whole application. The provider is installed lazily on the first
    /// override (or explicitly via [`Self::install`]) and stays for the
    /// control's lifetime.
    ///
    /// State lives in GObject properties - `color-scheme`, `theme-name`,
    /// `named-colors`, `stylesheet` and `style-mode` - so `notify`
    /// consumers (the `io.smearor.Style1` D-Bus service) observe every
    /// change.
    pub struct ThemeControl(ObjectSubclass<ThemeControlImpl>);
}

impl ThemeControl {
    /// A control without display attachment; named-color changes install
    /// the provider on the default display when first needed.
    pub fn new() -> Self {
        Object::new()
    }

    /// Installs the providers on `display` eagerly: the named-color
    /// overrides at `USER + 2` always, the stylesheet provider at
    /// `USER + 1` when a stylesheet is loaded. Otherwise the first
    /// named-color/stylesheet change installs on the default display.
    pub fn install(&self, display: &Display) {
        if self.imp().installed.replace(true) {
            return;
        }
        style_context_add_provider_for_display(display, &self.imp().ensure_provider(), OVERRIDES_PROVIDER_PRIORITY);
        self.install_stylesheet_provider(display);
    }

    /// Adds the stylesheet provider to `display` at
    /// `USER + 1` - a no-op while `stylesheet` is empty or already
    /// installed.
    fn install_stylesheet_provider(&self, display: &Display) {
        let imp = self.imp();
        if imp.stylesheet.borrow().is_empty() || imp.stylesheet_installed.replace(true) {
            return;
        }
        style_context_add_provider_for_display(display, &imp.ensure_stylesheet_provider(), STYLESHEET_PROVIDER_PRIORITY);
    }

    /// Pushes `scheme` to the style manager or settings; the property's
    /// application side effect, split out for the pspec setter.
    pub(crate) fn apply_color_scheme(&self, scheme: ColorScheme) {
        #[cfg(feature = "adwaita")]
        if let Some(display) = Display::default() {
            libadwaita::StyleManager::for_display(&display).set_color_scheme(scheme.into());
        }
        #[cfg(not(feature = "adwaita"))]
        if let Some(settings) = Settings::default() {
            settings.set_gtk_interface_color_scheme(scheme.into());
        }
    }

    /// Pushes `name` to `gtk-theme-name`; the property's application
    /// side effect, split out for the pspec setter.
    pub(crate) fn apply_theme_name(&self, name: Option<&str>) {
        if let Some(settings) = Settings::default() {
            settings.set_gtk_theme_name(name);
        }
    }

    /// Loads `css` into the stylesheet provider - the `stylesheet`
    /// property's application side effect, split out for the pspec
    /// setter. The provider installs lazily on the default display;
    /// `""` removes it entirely.
    pub(crate) fn apply_stylesheet(&self, css: &str) {
        let imp = self.imp();
        if css.is_empty() {
            if imp.stylesheet_installed.replace(false)
                && let Some(display) = Display::default()
                && let Some(provider) = imp.stylesheet_provider.borrow().as_ref()
            {
                style_context_remove_provider_for_display(&display, provider);
            }
            return;
        }
        if let Some(display) = Display::default() {
            self.install_stylesheet_provider(&display);
        }
        if imp.stylesheet_installed.get() {
            imp.ensure_stylesheet_provider().load_from_string(css);
        }
    }

    /// Adds or replaces a named-color override. `color` must parse as a
    /// CSS color (`rgba(...)`, `#rrggbb`, named web colors); it is stored
    /// in canonical `#rrggbb(aa)` form, so `NamedColors` reads back the
    /// same normalized spelling `io.smearor.Surface1` uses.
    pub fn set_named_color(&self, name: &str, color: &str) -> Result<(), ThemeError> {
        let color = Self::validated_color(color)?;
        let mut map = self.named_colors();
        if !Self::valid_name(name) {
            return Err(ThemeError::InvalidName(name.to_string()));
        }
        map.insert(NamedColor::from(name.to_string()), color);
        self.imp().replace_named_colors(map);
        Ok(())
    }

    /// Replaces the whole override map atomically - the `NamedColors`
    /// properties-set path. All entries are validated first; a single
    /// invalid name or color rejects the whole map.
    pub fn set_named_colors(&self, named_colors: BTreeMap<NamedColor, String>) -> Result<(), ThemeError> {
        let mut normalized = BTreeMap::new();
        for (name, color) in named_colors {
            if !Self::valid_name(name.as_str()) {
                return Err(ThemeError::InvalidName(name.as_str().to_string()));
            }
            normalized.insert(name, Self::validated_color(&color)?);
        }
        self.imp().replace_named_colors(normalized);
        Ok(())
    }

    /// `Properties.Set` entry point: unpacks the `a{ss}` variant and
    /// applies it; malformed payloads are logged and ignored because a
    /// pspec setter cannot return an error.
    pub(crate) fn apply_named_colors_variant(&self, variant: &Variant) {
        match variant.get::<BTreeMap<NamedColor, String>>() {
            Some(map) => {
                if let Err(error) = self.set_named_colors(map) {
                    warn!(%error, "named-colors: ignoring invalid override map");
                }
            }
            None => warn!("named-colors: ignoring payload that is not `a{{ss}}`"),
        }
    }

    /// Drops a single override; unknown names are ignored.
    pub fn unset_named_color(&self, name: &str) {
        let mut map = self.named_colors();
        if map.remove(name).is_some() {
            self.imp().replace_named_colors(map);
        }
    }

    /// Drops all overrides, reverting every named color to the theme's.
    pub fn clear_named_colors(&self) {
        self.imp().replace_named_colors(BTreeMap::new());
    }

    /// The current overrides (name → normalized CSS color value).
    pub fn named_colors(&self) -> BTreeMap<NamedColor, String> {
        self.imp().named_colors.borrow().clone()
    }

    /// The emitted block: `@define-color` for themes referencing named
    /// colors, plus a `:root` custom property (`name` with `_` as `-`) for
    /// modern libadwaita, which consumes `var(--window-fg-color)` style
    /// variables - its own `:root` declaration does not re-resolve a
    /// `@define-color` redefinition from another provider.
    pub fn css(&self) -> String {
        self.imp()
            .named_colors
            .borrow()
            .iter()
            .flat_map(|(name, color)| {
                [
                    format!("@define-color {name} {color};"),
                    format!(":root {{ --{}: {color}; }}", name.as_str().replace('_', "-")),
                ]
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Validates `color` through the `io.smearor.*` color vocabulary
    /// (hex, `rgb()`/`rgba()`, `hsl()`/`hsla()`, named colors) and
    /// returns its canonical hex form.
    fn validated_color(color: &str) -> Result<String, ThemeError> {
        Color::<f64>::from_str(color)
            .map(|color| color.to_string())
            .map_err(|_| ThemeError::InvalidColor(color.to_string()))
    }

    /// Named colors accept the identifier shape GTK uses: letters, digits,
    /// `-` and `_`, not starting with a digit.
    fn valid_name(name: &str) -> bool {
        !name.is_empty()
            && name
                .chars()
                .enumerate()
                .all(|(index, c)| c.is_ascii_alphabetic() || c == '-' || c == '_' || (index > 0 && c.is_ascii_digit()))
    }
}

impl Default for ThemeControl {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk4::CssProvider;
    use gtk4::gdk::RGBA;
    // `libadwaita::prelude` re-exports the gtk4 prelude, so this import is
    // redundant under the `adwaita` feature but required without it.
    #[allow(unused_imports)]
    use gtk4::prelude::*;
    #[cfg(feature = "adwaita")]
    use libadwaita::prelude::*;
    use std::str::FromStr;

    #[test]
    fn named_colors_emit_define_color_block() {
        let control = ThemeControl::new();
        control.set_named_color("window_bg_color", "#202020").unwrap();
        control.set_named_color("accent_color", "rgb(60,120,255)").unwrap();
        let css = control.css();
        assert!(css.contains("@define-color accent_color #3c78ff;"), "{css}");
        assert!(css.contains("@define-color window_bg_color #202020;"), "{css}");
        assert!(css.contains(":root { --accent-color: #3c78ff; }"), "{css}");
        assert!(css.contains(":root { --window-bg-color: #202020; }"), "{css}");
    }

    #[test]
    fn invalid_values_are_rejected() {
        let control = ThemeControl::new();
        assert!(matches!(control.set_named_color("bad name", "#fff"), Err(ThemeError::InvalidName(_))));
        assert!(matches!(control.set_named_color("1st", "#fff"), Err(ThemeError::InvalidName(_))));
        assert!(matches!(control.set_named_color("ok_color", "not-a-color"), Err(ThemeError::InvalidColor(_))));
        assert!(control.named_colors().is_empty());
    }

    #[test]
    fn set_named_colors_replaces_the_whole_map() {
        let control = ThemeControl::new();
        control.set_named_color("window_bg_color", "#202020").unwrap();
        control
            .set_named_colors(BTreeMap::from([(NamedColor::new("accent_color"), "#ff0000".to_string())]))
            .unwrap();
        assert_eq!(control.named_colors(), BTreeMap::from([(NamedColor::new("accent_color"), "#ff0000".to_string())]));
        control.set_named_colors(BTreeMap::new()).unwrap();
        assert!(control.named_colors().is_empty());
    }

    #[test]
    fn unset_and_clear_drop_overrides() {
        let control = ThemeControl::new();
        control.set_named_color("window_bg_color", "#202020").unwrap();
        control.set_named_color("accent_color", "#ffffff").unwrap();
        control.unset_named_color("accent_color");
        assert_eq!(control.named_colors().len(), 1);
        control.clear_named_colors();
        assert!(control.named_colors().is_empty());
        assert_eq!(control.css(), "");
    }

    #[test]
    fn scheme_parse_via_trait() {
        assert_eq!(ColorScheme::from_str("prefer-dark"), Ok(ColorScheme::PreferDark));
    }

    /// All checks needing a GTK display - consolidated because GTK pins
    /// the initializing thread and every `#[test]` runs on its own
    /// thread.
    #[test]
    fn gtk_behaviors() {
        if gtk4::init().is_err() {
            return;
        }
        generated_css_parses_without_errors();
        user_provider_redefines_theme_named_color();
        stylesheet_loses_to_overrides_and_clear_removes_it();
        #[cfg(feature = "adwaita")]
        user_provider_recolors_real_adwaita();
    }

    fn generated_css_parses_without_errors() {
        let control = ThemeControl::new();
        control.set_named_color("window_bg_color", "rgba(32,32,32,0.5)").unwrap();
        let provider = CssProvider::new();
        let errors = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let count = errors.clone();
        provider.connect_parsing_error(move |_, _, _| count.set(count.get() + 1));
        provider.load_from_string(&control.css());
        assert_eq!(errors.get(), 0, "{}", control.css());
    }

    /// The core assumption behind `SetNamedColor`: a `@define-color` in a
    /// `USER`-priority provider must win the named-color lookup for
    /// declarations living in another (lower-priority) provider's
    /// stylesheet. `StyleContext::lookup_color` resolves through the same
    /// cascade - if it still returns the theme color after the override,
    /// the whole mechanism does nothing.
    #[allow(deprecated)] // lookup_color/style_context are the ground truth here
    fn user_provider_redefines_theme_named_color() {
        let Some(display) = Display::default() else {
            return;
        };
        let theme = CssProvider::new();
        // Mirrors NewsFlash's recoloring provider: chained definitions
        // (`card -> window`) and a `mix()` expression like the theme uses.
        theme.load_from_string(
            "@define-color probe_color #0000ff; \
             @define-color probe_chained @probe_color; \
             box.probe { color: @probe_color; background-color: @probe_chained; }",
        );
        gtk4::style_context_add_provider_for_display(&display, &theme, gtk4::STYLE_PROVIDER_PRIORITY_THEME + 2);

        let probe = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        probe.add_css_class("probe");
        let window = gtk4::Window::new();
        window.set_child(Some(&probe));
        window.present();
        let context = gtk4::glib::MainContext::default();
        while context.pending() {
            context.iteration(false);
        }

        assert_eq!(probe.style_context().lookup_color("probe_color"), Some(RGBA::new(0.0, 0.0, 1.0, 1.0)));
        assert_eq!(probe.style_context().color(), RGBA::new(0.0, 0.0, 1.0, 1.0), "declaration baseline");

        let control = ThemeControl::new();
        control.install(&display);
        control.set_named_color("probe_color", "#ff0000").unwrap();
        while context.pending() {
            context.iteration(false);
        }
        let lookup_after = probe.style_context().lookup_color("probe_color");
        let chained_after = probe.style_context().lookup_color("probe_chained");
        let declared_after = probe.style_context().color();

        window.close();
        gtk4::style_context_remove_provider_for_display(&display, &theme);
        assert_eq!(lookup_after, Some(RGBA::new(1.0, 0.0, 0.0, 1.0)), "USER @define-color did not win the cascade");
        assert_eq!(chained_after, Some(RGBA::new(1.0, 0.0, 0.0, 1.0)), "chained @define-color did not re-resolve");
        assert_eq!(declared_after, RGBA::new(1.0, 0.0, 0.0, 1.0), "theme declaration did not re-resolve the override");
    }

    /// Same as [`user_provider_redefines_theme_named_color`] but against the
    /// real libadwaita stylesheet: Adwaita defines `window_fg_color` and
    /// references it in its own declarations - a USER override must recolor
    /// a label's computed `color`.
    #[cfg(feature = "adwaita")]
    #[allow(deprecated)] // lookup_color/style_context are the ground truth here
    fn user_provider_recolors_real_adwaita() {
        let Some(display) = Display::default() else {
            return;
        };
        // Instantiating the style manager registers the adwaita stylesheet.
        let _style_manager = libadwaita::StyleManager::for_display(&display);
        let label = gtk4::Label::new(Some("probe"));
        let window = libadwaita::Window::new();
        window.set_content(Some(&label));
        window.present();
        let context = gtk4::glib::MainContext::default();
        while context.pending() {
            context.iteration(false);
        }

        let before = label.style_context().color();
        assert_ne!(before, RGBA::new(1.0, 0.0, 0.0, 1.0), "test precondition: text must not already be red");

        let control = ThemeControl::new();
        control.install(&display);
        control.set_named_color("window_fg_color", "#ff0000").unwrap();
        while context.pending() {
            context.iteration(false);
        }
        let after = label.style_context().color();
        let lookup = label.style_context().lookup_color("window_fg_color");
        window.close();
        assert_eq!(lookup, Some(RGBA::new(1.0, 0.0, 0.0, 1.0)), "USER @define-color did not win the cascade");
        assert_eq!(after, RGBA::new(1.0, 0.0, 0.0, 1.0), "var(--window-fg-color) consumers did not see the override");
    }

    /// The provider priorities hold: the pushed stylesheet (USER + 1)
    /// loses its `@define-color` against the named-color override
    /// (USER + 2), and a `''` stylesheet removes the provider while
    /// the override survives.
    #[allow(deprecated)] // lookup_color/style_context are the ground truth here
    fn stylesheet_loses_to_overrides_and_clear_removes_it() {
        let Some(display) = Display::default() else {
            return;
        };
        let control = ThemeControl::new();
        control.install(&display);
        control.set_stylesheet(
            "@define-color sheet_probe_color #0000ff; \
             @define-color sheet_only_color #00ff00; \
             box.probe { color: @sheet_probe_color; }",
        );

        let probe = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        probe.add_css_class("probe");
        let window = gtk4::Window::new();
        window.set_child(Some(&probe));
        window.present();
        let context = gtk4::glib::MainContext::default();
        while context.pending() {
            context.iteration(false);
        }

        assert_eq!(probe.style_context().color(), RGBA::new(0.0, 0.0, 1.0, 1.0), "stylesheet baseline");
        assert_eq!(probe.style_context().lookup_color("sheet_only_color"), Some(RGBA::new(0.0, 1.0, 0.0, 1.0)), "stylesheet installed");

        control.set_named_color("sheet_probe_color", "#ff0000").unwrap();
        while context.pending() {
            context.iteration(false);
        }
        assert_eq!(probe.style_context().color(), RGBA::new(1.0, 0.0, 0.0, 1.0), "override must beat the stylesheet's @define-color");

        control.set_stylesheet("");
        while context.pending() {
            context.iteration(false);
        }
        let sheet_only_after = probe.style_context().lookup_color("sheet_only_color");
        let probe_after = probe.style_context().lookup_color("sheet_probe_color");
        window.close();
        assert_eq!(sheet_only_after, None, "empty stylesheet must remove the provider");
        assert_eq!(probe_after, Some(RGBA::new(1.0, 0.0, 0.0, 1.0)), "the override survives the stylesheet clear");
    }
}
