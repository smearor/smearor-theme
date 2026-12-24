use crate::unknown_color_scheme::UnknownColorScheme;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The color scheme the application should render with.
///
/// Under the `adwaita` feature it maps one-to-one onto `AdwColorScheme`;
/// with `gtk4` the prefer/force distinction collapses onto the resolved
/// `InterfaceColorScheme` variant.
///
/// The `Display`/`FromStr` pair carries the wire name used by
/// `io.smearor.Style1`'s `ColorScheme` and by the
/// `IO_SMEAROR_STYLE_COLOR_SCHEME` environment variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "glib", derive(glib::Enum), enum_type(name = "SmearorThemeScheme"))]
pub enum ColorScheme {
    /// Follow the system's preference.
    #[default]
    Default,
    /// Prefer the light variant if the theme offers one.
    PreferLight,
    /// Prefer the dark variant if the theme offers one.
    PreferDark,
    /// Force the light variant.
    ForceLight,
    /// Force the dark variant.
    ForceDark,
}

impl ColorScheme {
    /// Every declared scheme - `FromStr`'s lookup table.
    pub const ALL: &'static [Self] = &[Self::Default, Self::PreferLight, Self::PreferDark, Self::ForceLight, Self::ForceDark];
}

#[cfg(feature = "gtk4")]
impl From<ColorScheme> for gtk4::InterfaceColorScheme {
    /// `gtk-interface-color-scheme` knows only `default`/`dark`/`light` -
    /// the prefer/force distinction collapses onto the resolved variant.
    fn from(scheme: ColorScheme) -> Self {
        match scheme {
            ColorScheme::Default => gtk4::InterfaceColorScheme::Default,
            ColorScheme::PreferDark | ColorScheme::ForceDark => gtk4::InterfaceColorScheme::Dark,
            ColorScheme::PreferLight | ColorScheme::ForceLight => gtk4::InterfaceColorScheme::Light,
        }
    }
}

#[cfg(feature = "adwaita")]
impl From<ColorScheme> for libadwaita::ColorScheme {
    fn from(scheme: ColorScheme) -> Self {
        match scheme {
            ColorScheme::Default => libadwaita::ColorScheme::Default,
            ColorScheme::PreferLight => libadwaita::ColorScheme::PreferLight,
            ColorScheme::PreferDark => libadwaita::ColorScheme::PreferDark,
            ColorScheme::ForceLight => libadwaita::ColorScheme::ForceLight,
            ColorScheme::ForceDark => libadwaita::ColorScheme::ForceDark,
        }
    }
}

#[cfg(feature = "adwaita")]
impl From<libadwaita::ColorScheme> for ColorScheme {
    fn from(scheme: libadwaita::ColorScheme) -> Self {
        match scheme {
            libadwaita::ColorScheme::Default => ColorScheme::Default,
            libadwaita::ColorScheme::PreferLight => ColorScheme::PreferLight,
            libadwaita::ColorScheme::PreferDark => ColorScheme::PreferDark,
            libadwaita::ColorScheme::ForceLight => ColorScheme::ForceLight,
            libadwaita::ColorScheme::ForceDark => ColorScheme::ForceDark,
            _ => ColorScheme::Default,
        }
    }
}

impl fmt::Display for ColorScheme {
    /// Canonical string form: `"default"`, `"prefer-light"`,
    /// `"prefer-dark"`, `"force-light"` or `"force-dark"`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            ColorScheme::Default => "default",
            ColorScheme::PreferLight => "prefer-light",
            ColorScheme::PreferDark => "prefer-dark",
            ColorScheme::ForceLight => "force-light",
            ColorScheme::ForceDark => "force-dark",
        };
        formatter.write_str(name)
    }
}

impl FromStr for ColorScheme {
    type Err = UnknownColorScheme;

    /// Parses [`ColorScheme`]'s `Display` form.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|scheme| scheme.to_string() == value)
            .ok_or_else(|| UnknownColorScheme { input: value.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::ColorScheme;
    use std::str::FromStr;

    #[test]
    fn scheme_round_trips_through_strings() {
        for scheme in ColorScheme::ALL {
            assert_eq!(ColorScheme::from_str(&scheme.to_string()), Ok(*scheme));
        }
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(ColorScheme::from_str("blue").is_err());
        assert!(ColorScheme::from_str("").is_err());
    }

    #[test]
    fn serde_uses_kebab_case() {
        assert_eq!(serde_json::to_string(&ColorScheme::ForceDark).unwrap(), "\"force-dark\"");
    }
}
