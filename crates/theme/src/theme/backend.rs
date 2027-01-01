use crate::StyleBackend;
use crate::WatchCallback;
use crate::theme::gtk_color_names;
use crate::theme::theme::ThemeControl;
use glib::prelude::*;
use smearor_commons_contract::PspecName;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::KnownColorNames;
use smearor_theme_model::NamedColor;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleCapabilities;
use smearor_theme_model::StyleMode;
use std::rc::Rc;

/// The control is the full contract surface: every getter/setter pair
/// maps to the GObject properties (`set_color_scheme`/`set_theme_name`
/// are the generated pspec setters pushing to the style manager), the
/// named-color methods validate through [`ThemeControl`]'s public API,
/// and `watch` arms `notify` for all pspecs.
impl StyleBackend for ThemeControl {
    fn color_scheme(&self) -> ColorScheme {
        self.color_scheme()
    }

    fn set_color_scheme(&self, scheme: ColorScheme) {
        self.set_color_scheme(scheme);
    }

    fn theme_name(&self) -> String {
        self.theme_name().unwrap_or_default()
    }

    fn set_theme_name(&self, name: Option<&str>) {
        self.set_theme_name(name.map(String::from));
    }

    fn named_colors(&self) -> NamedColors {
        NamedColors::from(self.named_colors())
    }

    fn set_named_colors(&self, colors: NamedColors) -> bool {
        self.set_named_colors(colors.into()).is_ok()
    }

    fn apply_named_color(&self, name: &NamedColor, color: &str) -> bool {
        self.set_named_color(name.as_str(), color).is_ok()
    }

    fn unset_named_color(&self, name: &NamedColor) {
        self.unset_named_color(name.as_str());
    }

    fn clear_named_colors(&self) {
        self.clear_named_colors();
    }

    fn stylesheet(&self) -> String {
        self.stylesheet()
    }

    fn set_stylesheet(&self, css: &str) {
        self.set_stylesheet(css.to_string());
    }

    fn style_mode(&self) -> StyleMode {
        self.style_mode()
    }

    fn set_style_mode(&self, mode: StyleMode) {
        self.set_style_mode(mode);
    }

    fn known_color_names(&self) -> KnownColorNames {
        KnownColorNames::from(gtk_color_names::COLOR_NAMES.to_vec())
    }

    fn capabilities(&self) -> StyleCapabilities {
        StyleCapabilities::ALL
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let callback = Rc::new(callback);
        let handler = self.connect_notify_local(None, move |_, pspec| {
            if let Ok(name) = PspecName::try_new(pspec.name()) {
                callback(name);
            }
        });
        let control = self.downgrade();
        Some(Box::new(move || {
            if let Some(control) = control.upgrade() {
                control.disconnect(handler);
            }
        }))
    }
}
