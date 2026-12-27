use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_daemon::glib_forward::GlibContract;
use smearor_theme::ThemeControl;
use smearor_theme::theme::property_name;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::env;
use smearor_theme_model::property;
use std::collections::BTreeMap;
use std::str::FromStr;

/// A property declared by `io.smearor.Style1` (see
/// `io.smearor.Style1.xml`). All of them mirror GObject properties on the
/// `ThemeControl`, so `notify` forwarding picks up every change path.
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
}

impl StyleProperty {
    /// Every declared property - the lookup table `FromStr`,
    /// `from_pspec_name` and the XML-parity test share.
    pub(crate) const ALL: &'static [Self] = &[Self::ColorScheme, Self::ThemeName, Self::NamedColors];

    /// The D-Bus property name declared in the interface XML.
    pub(crate) fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::ColorScheme => property::COLOR_SCHEME,
            Self::ThemeName => property::THEME_NAME,
            Self::NamedColors => property::NAMED_COLORS,
        }
    }

    /// The GObject property name emitted by `notify` -
    /// `smearor_theme::theme::property_name`, kebab-case on the
    /// `ThemeControl`.
    fn pspec_name(&self) -> &'static str {
        match self {
            Self::ColorScheme => property_name::COLOR_SCHEME,
            Self::ThemeName => property_name::THEME_NAME,
            Self::NamedColors => property_name::NAMED_COLORS,
        }
    }

    /// Environment variable the process manager injects for this
    /// property at spawn - the shared `smearor_theme_model::env` names
    /// (`IO_SMEAROR_STYLE_COLOR_SCHEME`, `IO_SMEAROR_STYLE_THEME_NAME`,
    /// `IO_SMEAROR_STYLE_NAMED_COLORS`).
    pub(crate) fn env_name(&self) -> &'static str {
        match self {
            Self::ColorScheme => env::IO_SMEAROR_STYLE_COLOR_SCHEME,
            Self::ThemeName => env::IO_SMEAROR_STYLE_THEME_NAME,
            Self::NamedColors => env::IO_SMEAROR_STYLE_NAMED_COLORS,
        }
    }

    /// Parses a `IO_SMEAROR_STYLE_*` environment value into the variant
    /// `Self::set` consumes; `None` for unparsable input. `ThemeName`
    /// accepts anything (empty string resets), `ColorScheme` uses the
    /// scheme names, `NamedColors` takes `name=color;name2=color2` -
    /// an empty value clears all overrides.
    pub(crate) fn parse_env(&self, raw: &str) -> Option<Variant> {
        Some(match self {
            Self::ColorScheme => ColorScheme::from_str(raw).ok()?.to_string().to_variant(),
            Self::ThemeName => raw.to_variant(),
            Self::NamedColors => parse_env_named_colors(raw)?.to_variant(),
        })
    }

    /// Maps a `notify` pspec name to the D-Bus property, if the pspec is
    /// covered by the interface.
    pub(crate) fn from_pspec_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|property| property.pspec_name() == name)
    }

    /// Current value as a D-Bus variant, read from `control`.
    pub(crate) fn variant(&self, control: &ThemeControl) -> Variant {
        match self {
            Self::ColorScheme => control.color_scheme().to_string().to_variant(),
            Self::ThemeName => control.theme_name().unwrap_or_default().to_variant(),
            Self::NamedColors => control.named_colors().to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to `control`;
    /// `false` when the variant does not match the declared type or
    /// carries an unknown scheme name (gio reports `InvalidArgs` to the
    /// caller).
    pub(crate) fn set(&self, control: &ThemeControl, value: &Variant) -> bool {
        match self {
            Self::ColorScheme => value.get::<String>().is_some_and(|v| {
                let Ok(scheme) = v.parse::<ColorScheme>() else {
                    return false;
                };
                control.set_color_scheme(scheme);
                true
            }),
            Self::ThemeName => value.get::<String>().is_some_and(|v| {
                control.set_theme_name(if v.is_empty() { None } else { Some(v) });
                true
            }),
            Self::NamedColors => value.get::<BTreeMap<String, String>>().is_some_and(|map| control.set_named_colors(map).is_ok()),
        }
    }
}

/// `name=color;name2=color2` - the shared [`NamedColors`] env codec; an
/// empty string parses to the empty map (clears all overrides).
fn parse_env_named_colors(raw: &str) -> Option<BTreeMap<String, String>> {
    NamedColors::from_str(raw).ok().map(NamedColors::into_map)
}

impl GlibContract<ThemeControl> for StyleProperty {
    const INTERFACE_NAME: &'static str = INTERFACE_NAME;
    const OBJECT_PATH: &'static str = OBJECT_PATH;

    fn dbus_name(&self) -> DBusPropertyName<'static> {
        self.dbus_name()
    }

    fn variant(&self, source: &ThemeControl) -> Variant {
        self.variant(source)
    }

    fn from_pspec_name(name: &str) -> Option<Self> {
        Self::from_pspec_name(name)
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
    }

    #[test]
    fn rejects_unknown_property_names() {
        assert!(StyleProperty::from_str("color_scheme").is_err());
        assert!(StyleProperty::from_str("Style").is_err());
        assert!(StyleProperty::from_str("").is_err());
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in StyleProperty::ALL {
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
    }
}
