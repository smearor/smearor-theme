use crate::ColorScheme;
use crate::InvalidStyleProperty;
use crate::KnownColorNames;
use crate::NamedColors;
use crate::StyleMode;
use crate::Stylesheet;
use crate::SupportedProperties;
use crate::ThemeName;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
#[cfg(feature = "zbus")]
use smearor_commons_color::NamedColor;
use smearor_commons_contract::DBusProperty;
use smearor_commons_contract::DBusPropertyName;
#[cfg(feature = "zbus")]
use smearor_commons_contract::DBusVariantProperty;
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
    /// `ThemeName` (s) - the requested `gtk-theme-name`; an empty
    /// value resets to the GTK default.
    ThemeName(ThemeName),
    /// `NamedColors` (a{ss}) - `name -> CSS color` overrides.
    NamedColors(NamedColors),
    /// `Stylesheet` (s) - inline CSS for the backend's dedicated
    /// provider; an empty value removes it.
    Stylesheet(Stylesheet),
    /// `StyleMode` (s) - the declared rollout participation.
    StyleMode(StyleMode),
    /// `KnownColorNames` (as) - the named-color keys the backend
    /// honors in `NamedColors`/`SetNamedColor`; read-only.
    KnownColorNames(KnownColorNames),
    /// `SupportedProperties` (as) - the property names the backend
    /// declares. Read-only meta-information.
    SupportedProperties(SupportedProperties),
}

impl StyleProperty {
    /// Whether `Properties.Set` accepts this property - read-only
    /// report properties like `KnownColorNames` are skipped by writers
    /// (process manager forwarding) rather than rejected by each
    /// consumer.
    pub fn is_writable(&self) -> bool {
        !matches!(self, Self::KnownColorNames(_) | Self::SupportedProperties(_))
    }
}

impl DBusProperty for StyleProperty {
    type Error = InvalidStyleProperty;

    /// The property's D-Bus name on `io.smearor.Style1`.
    fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::ColorScheme(_) => property::COLOR_SCHEME,
            Self::ThemeName(_) => property::THEME_NAME,
            Self::NamedColors(_) => property::NAMED_COLORS,
            Self::Stylesheet(_) => property::STYLESHEET,
            Self::StyleMode(_) => property::STYLE_MODE,
            Self::KnownColorNames(_) => property::KNOWN_COLOR_NAMES,
            Self::SupportedProperties(_) => property::SUPPORTED_PROPERTIES,
        }
    }

    /// Parses a `property`/`value` pair into the typed property - the
    /// inverse of [`Self::dbus_name`] + [`Display`]. Returns
    /// [`InvalidStyleProperty::UnknownName`] for names outside the
    /// contract and [`InvalidStyleProperty::InvalidValue`] when the
    /// value does not parse into the property's type.
    fn from_wire(property_name: &DBusPropertyName<'_>, value: &str) -> Result<Self, Self::Error> {
        let invalid = |name: DBusPropertyName<'static>| InvalidStyleProperty::InvalidValue {
            property: name,
            value: value.to_string(),
        };
        match *property_name {
            property::COLOR_SCHEME => ColorScheme::from_str(value).map(Self::ColorScheme).map_err(|_| invalid(property::COLOR_SCHEME)),
            property::THEME_NAME => Ok(Self::ThemeName(ThemeName::from(value))),
            property::NAMED_COLORS => NamedColors::from_str(value).map(Self::NamedColors).map_err(|_| invalid(property::NAMED_COLORS)),
            property::STYLESHEET => Ok(Self::Stylesheet(Stylesheet::from(value))),
            property::STYLE_MODE => StyleMode::from_str(value).map(Self::StyleMode).map_err(|_| invalid(property::STYLE_MODE)),
            property::KNOWN_COLOR_NAMES => Ok(Self::KnownColorNames(value.parse().unwrap_or_default())),
            property::SUPPORTED_PROPERTIES => Ok(Self::SupportedProperties(value.parse().unwrap_or_default())),
            _ => Err(InvalidStyleProperty::UnknownName(property_name.as_str().to_string())),
        }
    }
}

#[cfg(feature = "zbus")]
impl DBusVariantProperty for StyleProperty {
    /// Decodes a `GetAll`/`PropertiesChanged` `(name, value)` pair
    /// into the typed variant - the `OwnedVariant` counterpart of
    /// [`Self::from_wire`]; unknown names and undecodable values yield
    /// `None`.
    fn from_variant(name: &DBusPropertyName<'_>, value: &zbus::OwnedVariant) -> Option<Self> {
        use smearor_commons_dbus::VariantExt;
        Some(match *name {
            property::COLOR_SCHEME => Self::ColorScheme(value.parsed()?),
            property::THEME_NAME => Self::ThemeName(ThemeName::from(value.text()?)),
            property::NAMED_COLORS => Self::NamedColors(NamedColors::try_from(value).ok()?),
            property::STYLESHEET => Self::Stylesheet(Stylesheet::from(value.text()?)),
            property::STYLE_MODE => Self::StyleMode(value.text()?.parse().ok()?),
            property::KNOWN_COLOR_NAMES => Self::KnownColorNames(KnownColorNames::try_from(value).ok()?),
            property::SUPPORTED_PROPERTIES => Self::SupportedProperties(SupportedProperties::try_from(value).ok()?),
            _ => return None,
        })
    }
}

/// An `a{ss}` variant - [`NamedColors`]' map shape.
#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for NamedColors {
    type Error = zbus::Error;

    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        use smearor_commons_dbus::VariantExt;
        value.string_map().map(NamedColors::from).ok_or(zbus::Error::IncorrectType)
    }
}

/// An `as` variant - [`KnownColorNames`]' list shape.
#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for KnownColorNames {
    type Error = zbus::Error;

    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        use smearor_commons_dbus::VariantExt;
        value
            .strings()
            .map(|names| KnownColorNames::from(names.into_iter().map(NamedColor::from).collect::<Vec<_>>()))
            .ok_or(zbus::Error::IncorrectType)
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
            Self::Stylesheet(css) => css.fmt(f),
            Self::StyleMode(mode) => mode.fmt(f),
            Self::KnownColorNames(names) => names.fmt(f),
            Self::SupportedProperties(names) => names.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::property::COLOR_SCHEME;
    use smearor_commons_color::NamedColor;

    /// `dbus_name`/`Display` round-trip through `from_wire`.
    #[test]
    fn test_from_wire_round_trip() {
        for property in [
            StyleProperty::ColorScheme(ColorScheme::PreferDark),
            StyleProperty::ThemeName(ThemeName::from("Adwaita")),
            StyleProperty::NamedColors(NamedColors::from(std::collections::BTreeMap::from([("accent".to_string(), "#fff".to_string())]))),
            StyleProperty::Stylesheet(Stylesheet::from("window { background: black; }")),
            StyleProperty::StyleMode(StyleMode::Follow),
            StyleProperty::KnownColorNames(KnownColorNames::from(vec![NamedColor::new("accent_color")])),
        ] {
            let parsed = StyleProperty::from_wire(&property.dbus_name(), &property.to_string()).expect("parses");
            assert_eq!(parsed, property);
        }
    }

    /// Unknown names and malformed values are rejected distinctly.
    #[test]
    fn test_from_wire_rejects() {
        assert_eq!(
            StyleProperty::from_wire(&DBusPropertyName::new("NoSuchProperty"), "x"),
            Err(InvalidStyleProperty::UnknownName("NoSuchProperty".to_string()))
        );
        assert_eq!(
            StyleProperty::from_wire(&COLOR_SCHEME, "midnight"),
            Err(InvalidStyleProperty::InvalidValue {
                property: COLOR_SCHEME,
                value: "midnight".to_string()
            })
        );
    }

    /// Only `KnownColorNames` and `SupportedProperties` are read-only
    /// report properties.
    #[test]
    fn test_is_writable() {
        assert!(StyleProperty::ColorScheme(ColorScheme::PreferDark).is_writable());
        assert!(StyleProperty::ThemeName(ThemeName::from("Adwaita")).is_writable());
        assert!(StyleProperty::NamedColors(NamedColors::default()).is_writable());
        assert!(StyleProperty::Stylesheet(Stylesheet::default()).is_writable());
        assert!(StyleProperty::StyleMode(StyleMode::default()).is_writable());
        assert!(!StyleProperty::KnownColorNames(KnownColorNames::default()).is_writable());
        assert!(!StyleProperty::SupportedProperties(SupportedProperties::default()).is_writable());
    }

    /// The `a{ss}`/`as` wire forms decode through `TryFrom`.
    #[cfg(feature = "zbus")]
    #[test]
    fn try_from_decodes_the_wire_forms() {
        let map = zbus::Variant::from(std::collections::HashMap::from([("accent".to_string(), "#ff0000".to_string())]));
        let owned = zbus::OwnedVariant::try_from(map).expect("owned variant");
        let colors = NamedColors::try_from(&owned).expect("a{ss} decodes");
        assert_eq!(colors.as_map().get(&NamedColor::new("accent")).map(String::as_str), Some("#ff0000"));

        let names = zbus::Variant::from(vec!["accent_color", "board"]);
        let owned = zbus::OwnedVariant::try_from(names).expect("owned variant");
        let known = KnownColorNames::try_from(&owned).expect("as decodes");
        assert_eq!(known.as_slice(), &[NamedColor::new("accent_color"), NamedColor::new("board")]);
    }
}
