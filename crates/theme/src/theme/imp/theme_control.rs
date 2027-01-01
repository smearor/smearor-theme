use crate::theme::property_name;
use crate::theme::theme::ThemeControl;
use glib::ParamSpec;
use glib::ParamSpecVariant;
use glib::Properties;
use glib::Value;
use glib::Variant;
use glib::VariantTy;
use gtk4::CssProvider;
use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_color::NamedColor;
use smearor_commons_contract::PspecExt;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::StyleMode;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use tracing::warn;

/// The `a{ss}` variant type of the `named-colors` property.
const NAMED_COLORS_TY: &str = "a{ss}";

/// Implementation details of [`ThemeControl`].
///
/// `color-scheme` and `theme-name` hold the *requested* values; the
/// setters additionally push them to the display's style manager
/// (adwaita) or `Gtk.Settings`. `named-colors` carries the `name -> CSS
/// color` overrides serialized through the `a{ss}` Variant pspec - that
/// pspec is registered manually because `ParamSpecVariant` needs an
/// explicit variant type the `#[property]` derive cannot express.
#[derive(Debug, Default, Properties)]
#[properties(wrapper_type = ThemeControl)]
pub struct ThemeControlImpl {
    /// The requested color scheme - `ColorScheme::Default` until the
    /// control is told otherwise.
    #[property(get, set = Self::set_color_scheme, explicit_notify, builder(ColorScheme::Default))]
    pub color_scheme: Cell<ColorScheme>,

    /// The requested theme name; `None` keeps the GTK default theme.
    #[property(get, set = Self::set_theme_name, nullable, explicit_notify)]
    pub theme_name: RefCell<Option<String>>,

    /// `name -> normalized CSS color` overrides; serialized through the
    /// manually registered `named-colors` property.
    pub named_colors: RefCell<BTreeMap<NamedColor, String>>,

    /// The pushed stylesheet's CSS text; `""` carries no stylesheet.
    #[property(get, set = Self::set_stylesheet, explicit_notify)]
    pub stylesheet: RefCell<String>,

    /// The declared rollout participation - meta-state: the daemon
    /// writes it, the app never branches on it.
    #[property(get, set = Self::set_style_mode, explicit_notify, builder(StyleMode::Fixed))]
    pub style_mode: Cell<StyleMode>,

    /// Lazily created `CssProvider` holding all `@define-color` and
    /// `:root` custom-property rules - created on first use so the
    /// control is usable before `gtk4::init()`.
    pub provider: RefCell<Option<CssProvider>>,

    /// `true` once the provider is installed on a display.
    pub installed: Cell<bool>,

    /// Lazily created `CssProvider` for `stylesheet` - one priority
    /// level below the named-color overrides so daemon-pushed colors
    /// win the cascade.
    pub stylesheet_provider: RefCell<Option<CssProvider>>,

    /// `true` once the stylesheet provider is installed on a display.
    pub stylesheet_installed: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for ThemeControlImpl {
    const NAME: &'static str = "SmearorThemeControl";
    type Type = ThemeControl;
}

impl ObjectImpl for ThemeControlImpl {
    fn properties() -> &'static [ParamSpec] {
        static PROPERTIES: OnceLock<Vec<ParamSpec>> = OnceLock::new();
        PROPERTIES.get_or_init(|| {
            let mut properties = Self::derived_properties().to_vec();
            properties.push(
                ParamSpecVariant::builder(
                    property_name::NAMED_COLORS.as_str(),
                    VariantTy::new(NAMED_COLORS_TY).expect("`a{ss}` is a valid variant type"),
                )
                .explicit_notify()
                .build(),
            );
            properties
        })
    }

    fn set_property(&self, id: usize, value: &Value, pspec: &ParamSpec) {
        if pspec.name() == property_name::NAMED_COLORS.as_str() {
            match value.get::<Variant>() {
                Ok(variant) => self.obj().apply_named_colors_variant(&variant),
                Err(_) => warn!("named-colors: set_property received a non-variant value"),
            }
        } else {
            self.derived_set_property(id, value, pspec);
        }
    }

    fn property(&self, id: usize, pspec: &ParamSpec) -> Value {
        if pspec.name() == property_name::NAMED_COLORS.as_str() {
            self.named_colors.borrow().to_variant().to_value()
        } else {
            self.derived_property(id, pspec)
        }
    }
}

impl ThemeControlImpl {
    /// Stores `scheme` and pushes it to the display's `AdwStyleManager`
    /// (adwaita feature) or `gtk-interface-color-scheme`.
    fn set_color_scheme(&self, scheme: ColorScheme) {
        if self.color_scheme.replace(scheme) == scheme {
            return;
        }
        self.obj().apply_color_scheme(scheme);
        self.obj().notify_color_scheme();
    }

    /// Stores `name` and pushes it to `gtk-theme-name`; `None` resets to
    /// the GTK default theme.
    fn set_theme_name(&self, name: Option<String>) {
        if *self.theme_name.borrow() == name {
            return;
        }
        self.obj().apply_theme_name(name.as_deref());
        self.theme_name.replace(name);
        self.obj().notify_theme_name();
    }

    /// Stores `css` and pushes it into the stylesheet provider - the
    /// empty string removes the provider from the display.
    fn set_stylesheet(&self, css: String) {
        if *self.stylesheet.borrow() == css {
            return;
        }
        self.stylesheet.replace(css.clone());
        self.obj().apply_stylesheet(&css);
        self.obj().notify_stylesheet();
    }

    /// Stores `mode` - meta-state only: no rendering side effect,
    /// just the held value and its `notify`.
    fn set_style_mode(&self, mode: StyleMode) {
        if self.style_mode.replace(mode) == mode {
            return;
        }
        self.obj().notify_style_mode();
    }

    /// Replaces the whole override map (already normalized and
    /// validated), emitting `notify::named-colors` and reloading the
    /// provider on a real change.
    pub fn replace_named_colors(&self, named_colors: BTreeMap<NamedColor, String>) {
        if *self.named_colors.borrow() == named_colors {
            return;
        }
        self.named_colors.replace(named_colors);
        self.obj().notify_pspec(property_name::NAMED_COLORS);
        self.reload();
    }

    /// Pushes the rebuilt stylesheet into the provider, installing it on
    /// the default display first if necessary.
    pub fn reload(&self) {
        if !self.installed.get()
            && let Some(display) = Display::default()
        {
            self.obj().install(&display);
        }
        if self.installed.get() {
            self.ensure_provider().load_from_string(&self.obj().css());
        }
    }

    /// Returns the provider, creating it on first use (needs GTK).
    pub fn ensure_provider(&self) -> CssProvider {
        self.provider.borrow_mut().get_or_insert_with(CssProvider::new).clone()
    }

    /// Returns the stylesheet provider, creating it on first use
    /// (needs GTK).
    pub fn ensure_stylesheet_provider(&self) -> CssProvider {
        self.stylesheet_provider.borrow_mut().get_or_insert_with(CssProvider::new).clone()
    }
}
