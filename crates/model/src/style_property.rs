use crate::ColorScheme;
use crate::InvalidStyleProperty;
use crate::NamedColors;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// One `io.smearor.Style1` property together with its value - the
/// typed counterpart of the `(property-name, value)` pairs carried by
/// `Properties.GetAll`/`Set` and `a{sv}` reports.
///
/// [`StyleProperty::dbus_name`] maps to the interface's D-Bus name,
/// [`Display`] renders the value's wire-string form (the same spelling
/// `IO_SMEAROR_STYLE_*` consumers accept); [`StyleProperty::from_wire`]
/// is the fallible inverse. Adding a contract property is a compile
/// error in every `match` over this enum - there is no stringly-typed
/// fallback path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum StyleProperty {
    /// `ColorScheme` (s) - the requested color scheme.
    ColorScheme(ColorScheme),
    /// `ThemeName` (s) - the requested `gtk-theme-name`.
    ThemeName(String),
    /// `NamedColors` (a{ss}) - `name -> CSS color` overrides.
    NamedColors(NamedColors),
}

impl StyleProperty {
    /// The property's D-Bus name on `io.smearor.Style1`.
    pub fn dbus_name(&self) -> &'static str {
        match self {
            Self::ColorScheme(_) => property::COLOR_SCHEME,
            Self::ThemeName(_) => property::THEME_NAME,
            Self::NamedColors(_) => property::NAMED_COLORS,
        }
    }

    /// Parses a `property`/`value` pair into the typed property - the
    /// inverse of [`Self::dbus_name`] + [`Display`]. Returns
    /// [`InvalidStyleProperty::UnknownName`] for names outside the
    /// contract and [`InvalidStyleProperty::InvalidValue`] when the
    /// value does not parse into the property's type.
    pub fn from_wire(property_name: &str, value: &str) -> Result<Self, InvalidStyleProperty> {
        let invalid = |name: &'static str| InvalidStyleProperty::InvalidValue {
            property: name,
            value: value.to_string(),
        };
        match property_name {
            property::COLOR_SCHEME => ColorScheme::from_str(value).map(Self::ColorScheme).map_err(|_| invalid(property::COLOR_SCHEME)),
            property::THEME_NAME => Ok(Self::ThemeName(value.to_string())),
            property::NAMED_COLORS => NamedColors::from_str(value).map(Self::NamedColors).map_err(|_| invalid(property::NAMED_COLORS)),
            _ => Err(InvalidStyleProperty::UnknownName(property_name.to_string())),
        }
    }
}

impl Display for StyleProperty {
    /// The value's wire-string form - the same spelling
    /// `IO_SMEAROR_STYLE_*` consumers accept.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ColorScheme(scheme) => scheme.fmt(f),
            Self::ThemeName(name) => name.fmt(f),
            Self::NamedColors(colors) => colors.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `dbus_name`/`Display` round-trip through `from_wire`.
    #[test]
    fn test_from_wire_round_trip() {
        for property in [
            StyleProperty::ColorScheme(ColorScheme::PreferDark),
            StyleProperty::ThemeName("Adwaita".to_string()),
            StyleProperty::NamedColors(NamedColors::from(std::collections::BTreeMap::from([("accent".to_string(), "#fff".to_string())]))),
        ] {
            let parsed = StyleProperty::from_wire(property.dbus_name(), &property.to_string()).expect("parses");
            assert_eq!(parsed, property);
        }
    }

    /// Unknown names and malformed values are rejected distinctly.
    #[test]
    fn test_from_wire_rejects() {
        assert_eq!(
            StyleProperty::from_wire("NoSuchProperty", "x"),
            Err(InvalidStyleProperty::UnknownName("NoSuchProperty".to_string()))
        );
        assert_eq!(
            StyleProperty::from_wire("ColorScheme", "midnight"),
            Err(InvalidStyleProperty::InvalidValue {
                property: "ColorScheme",
                value: "midnight".to_string()
            })
        );
    }
}
