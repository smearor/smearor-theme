use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_color::NamedColor;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;
use smearor_commons_daemon::glib_forward::Contract;
use smearor_theme::StyleBackend;
use smearor_theme::theme::property_name;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleMode;
use smearor_theme_model::env;
use smearor_theme_model::property;
use std::collections::BTreeMap;
use std::str::FromStr;

/// A property declared by `io.smearor.Style1` (see
/// `io.smearor.Style1.xml`). Reads and writes dispatch onto a
/// [`StyleBackend`] - a `ThemeControl` or an engine-side implementation;
/// the backend's [`StyleCapabilities`](smearor_theme_model::StyleCapabilities)
/// gate which properties get declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StyleProperty {
    /// `ColorScheme` (s, readwrite) - `default`, `prefer-light`,
    /// `prefer-dark`, `force-light` or `force-dark`.
    ColorScheme,
    /// `ThemeName` (s, readwrite) - the requested `gtk-theme-name`;
    /// the empty string resets to the GTK default theme.
    ThemeName,
    /// `NamedColors` (a{ss}, readwrite) - `name -> CSS color` overrides;
    /// setting replaces the whole map.
    NamedColors,
    /// `Stylesheet` (s, readwrite) - inline CSS for the backend's
    /// dedicated provider; the empty string removes it.
    Stylesheet,
    /// `StyleMode` (s, readwrite) - `none`, `fixed`, `remember` or
    /// `follow`; the declared rollout participation.
    StyleMode,
    /// `KnownColorNames` (as, read-only) - the named-color slots the
    /// backend honors; reports the vocabulary, never writable.
    KnownColorNames,
    /// `SupportedProperties` (as, read-only) - the property names the
    /// backend declares.
    SupportedProperties,
}

impl StyleProperty {
    /// Every declared property - the lookup table `FromStr`,
    /// `from_pspec_name` and the XML-parity test share.
    pub(crate) const ALL: &'static [Self] = &[
        Self::ColorScheme,
        Self::ThemeName,
        Self::NamedColors,
        Self::Stylesheet,
        Self::StyleMode,
        Self::KnownColorNames,
        Self::SupportedProperties,
    ];

    /// The D-Bus property name declared in the interface XML.
    pub(crate) fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::ColorScheme => property::COLOR_SCHEME,
            Self::ThemeName => property::THEME_NAME,
            Self::NamedColors => property::NAMED_COLORS,
            Self::Stylesheet => property::STYLESHEET,
            Self::StyleMode => property::STYLE_MODE,
            Self::KnownColorNames => property::KNOWN_COLOR_NAMES,
            Self::SupportedProperties => property::SUPPORTED_PROPERTIES,
        }
    }

    /// Whether `Properties.Set`/`SetX`/`IO_SMEAROR_STYLE_*` injection
    /// may write the property - `false` for `KnownColorNames` and
    /// `SupportedProperties`.
    pub(crate) fn is_writable(&self) -> bool {
        !matches!(self, Self::KnownColorNames | Self::SupportedProperties)
    }

    /// The GObject property name emitted by `notify` -
    /// `smearor_theme::theme::property_name`, kebab-case on the
    /// `ThemeControl`. `KnownColorNames` has no real pspec - the
    /// vocabulary is static, `watch` never sees it.
    fn pspec_name(&self) -> PspecName<'static> {
        match self {
            Self::ColorScheme => property_name::COLOR_SCHEME,
            Self::ThemeName => property_name::THEME_NAME,
            Self::NamedColors => property_name::NAMED_COLORS,
            Self::Stylesheet => property_name::STYLESHEET,
            Self::StyleMode => property_name::STYLE_MODE,
            Self::KnownColorNames => property_name::KNOWN_COLOR_NAMES,
            Self::SupportedProperties => property_name::SUPPORTED_PROPERTIES,
        }
    }

    /// Environment variable the process manager injects for this
    /// property at spawn - the shared `smearor_theme_model::env` names
    /// (`IO_SMEAROR_STYLE_COLOR_SCHEME`, `IO_SMEAROR_STYLE_THEME_NAME`,
    /// `IO_SMEAROR_STYLE_NAMED_COLORS`). `KnownColorNames` is read-only
    /// and has no variable.
    pub(crate) fn env_name(&self) -> &'static str {
        match self {
            Self::ColorScheme => env::IO_SMEAROR_STYLE_COLOR_SCHEME,
            Self::ThemeName => env::IO_SMEAROR_STYLE_THEME_NAME,
            Self::NamedColors => env::IO_SMEAROR_STYLE_NAMED_COLORS,
            Self::Stylesheet => env::IO_SMEAROR_STYLE_STYLESHEET,
            Self::StyleMode => env::IO_SMEAROR_STYLE_MODE,
            Self::KnownColorNames => "",
            Self::SupportedProperties => "",
        }
    }

    /// Parses a `IO_SMEAROR_STYLE_*` environment value into the variant
    /// `Self::set` consumes; `None` for unparsable input and for the
    /// read-only `KnownColorNames`. `ThemeName` accepts anything (empty
    /// string resets), `ColorScheme` uses the scheme names,
    /// `NamedColors` takes `name=color;name2=color2` - an empty value
    /// clears all overrides.
    pub(crate) fn parse_env(&self, raw: &str) -> Option<Variant> {
        Some(match self {
            Self::ColorScheme => ColorScheme::from_str(raw).ok()?.to_string().to_variant(),
            Self::ThemeName => raw.to_variant(),
            Self::NamedColors => parse_env_named_colors(raw)?.to_variant(),
            Self::Stylesheet => raw.to_variant(),
            Self::StyleMode => StyleMode::from_str(raw).ok()?.to_string().to_variant(),
            Self::KnownColorNames | Self::SupportedProperties => return None,
        })
    }

    /// Current value as a D-Bus variant, read live from `backend` -
    /// the shared dispatch for `Get`, `GetAll` and `PropertiesChanged`
    /// (as [`BackendSource`](crate::backend_source::BackendSource)'s
    /// `ContractSource` impl).
    pub(crate) fn variant(&self, backend: &dyn StyleBackend) -> Variant {
        match self {
            Self::ColorScheme => backend.color_scheme().to_string().to_variant(),
            Self::ThemeName => backend.theme_name().to_variant(),
            Self::NamedColors => backend.named_colors().as_map().to_variant(),
            Self::Stylesheet => backend.stylesheet().to_variant(),
            Self::StyleMode => backend.style_mode().to_string().to_variant(),
            Self::KnownColorNames => backend.known_color_names().as_slice().to_vec().to_variant(),
            Self::SupportedProperties => backend
                .capabilities()
                .supported_properties()
                .map(|name| name.as_str().to_string())
                .collect::<Vec<_>>()
                .to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to `backend`;
    /// `false` when the property is read-only (`KnownColorNames`), the
    /// backend does not declare it, or the variant does not match the
    /// declared type (gio reports `InvalidArgs` to the caller).
    pub(crate) fn set(&self, backend: &dyn StyleBackend, value: &Variant) -> bool {
        if !backend.capabilities().supports_property(self.dbus_name()) {
            return false;
        }
        match self {
            Self::KnownColorNames | Self::SupportedProperties => false,
            Self::ColorScheme => value.get::<String>().is_some_and(|v| {
                let Ok(scheme) = v.parse::<ColorScheme>() else {
                    return false;
                };
                backend.set_color_scheme(scheme);
                true
            }),
            Self::ThemeName => value.get::<String>().is_some_and(|v| {
                backend.set_theme_name(if v.is_empty() { None } else { Some(v.as_str()) });
                true
            }),
            Self::NamedColors => value
                .get::<BTreeMap<NamedColor, String>>()
                .is_some_and(|map| backend.set_named_colors(NamedColors::from(map))),
            Self::Stylesheet => value.get::<String>().is_some_and(|css| {
                backend.set_stylesheet(&css);
                true
            }),
            Self::StyleMode => value.get::<String>().is_some_and(|v| {
                let Ok(mode) = v.parse::<StyleMode>() else {
                    return false;
                };
                backend.set_style_mode(mode);
                true
            }),
        }
    }
}

/// `name=color;name2=color2` - the shared [`NamedColors`] env codec; an
/// empty string parses to the empty map (clears all overrides).
fn parse_env_named_colors(raw: &str) -> Option<BTreeMap<NamedColor, String>> {
    NamedColors::from_str(raw).ok().map(NamedColors::into_map)
}

impl Contract for StyleProperty {
    const INTERFACE_NAME: &'static str = INTERFACE_NAME;
    const OBJECT_PATH: &'static str = OBJECT_PATH;
    const ALL: &'static [Self] = Self::ALL;

    fn dbus_name(&self) -> DBusPropertyName<'static> {
        self.dbus_name()
    }

    fn pspec_name(&self) -> PspecName<'static> {
        self.pspec_name()
    }
}

impl FromStr for StyleProperty {
    type Err = UnknownProperty;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|property| property.dbus_name() == name)
            .ok_or_else(|| UnknownProperty(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::StyleProperty;
    use crate::names::ENV_PREFIX;
    use std::str::FromStr;

    #[test]
    fn parses_declared_property_names() {
        assert_eq!(StyleProperty::from_str("ColorScheme"), Ok(StyleProperty::ColorScheme));
        assert_eq!(StyleProperty::from_str("ThemeName"), Ok(StyleProperty::ThemeName));
        assert_eq!(StyleProperty::from_str("NamedColors"), Ok(StyleProperty::NamedColors));
        assert_eq!(StyleProperty::from_str("Stylesheet"), Ok(StyleProperty::Stylesheet));
        assert_eq!(StyleProperty::from_str("StyleMode"), Ok(StyleProperty::StyleMode));
        assert_eq!(StyleProperty::from_str("KnownColorNames"), Ok(StyleProperty::KnownColorNames));
    }

    #[test]
    fn rejects_unknown_property_names() {
        assert!(StyleProperty::from_str("color_scheme").is_err());
        assert!(StyleProperty::from_str("Style").is_err());
        assert!(StyleProperty::from_str("").is_err());
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in StyleProperty::ALL.iter().filter(|property| property.is_writable()) {
            assert!(property.env_name().starts_with(ENV_PREFIX));
        }
    }

    #[test]
    fn parses_all_property_formats() {
        let samples: &[(&str, &str)] = &[
            ("IO_SMEAROR_STYLE_COLOR_SCHEME", "prefer-dark"),
            ("IO_SMEAROR_STYLE_THEME_NAME", "Adwaita-dark"),
            ("IO_SMEAROR_STYLE_NAMED_COLORS", "window_bg_color=#202020;accent_color=#dc0073"),
            ("IO_SMEAROR_STYLE_NAMED_COLORS", ""),
            ("IO_SMEAROR_STYLE_STYLESHEET", "window { background: black; }"),
            ("IO_SMEAROR_STYLE_STYLESHEET", ""),
            ("IO_SMEAROR_STYLE_MODE", "remember"),
        ];
        for (env_name, raw) in samples {
            let property = StyleProperty::ALL
                .iter()
                .find(|property| property.env_name() == *env_name)
                .unwrap_or_else(|| panic!("no property for {env_name}"));
            assert!(property.parse_env(raw).is_some(), "{env_name}={raw} failed to parse");
        }
        for bad in ["dark", "x", ""] {
            assert!(StyleProperty::ColorScheme.parse_env(bad).is_none());
        }
        assert!(StyleProperty::NamedColors.parse_env("no-separator").is_none());
        assert!(StyleProperty::StyleMode.parse_env("auto").is_none());
        assert!(StyleProperty::KnownColorNames.parse_env("accent_color").is_none());
    }
}
