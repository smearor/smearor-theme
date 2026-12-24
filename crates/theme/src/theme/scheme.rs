use gtk4::InterfaceColorScheme;
use std::fmt;
use std::str::FromStr;

/// The color scheme the application should render with.
///
/// Under the `adwaita` feature it maps one-to-one onto `AdwColorScheme`;
/// without libadwaita only the dark distinction reaches the
/// `gtk-interface-color-scheme` setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, glib::Enum)]
#[enum_type(name = "SmearorThemeScheme")]
pub enum ThemeScheme {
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

impl From<ThemeScheme> for InterfaceColorScheme {
    /// `gtk-interface-color-scheme` knows only `default`/`dark`/`light` -
    /// the prefer/force distinction collapses onto the resolved variant.
    fn from(scheme: ThemeScheme) -> Self {
        match scheme {
            ThemeScheme::Default => InterfaceColorScheme::Default,
            ThemeScheme::PreferDark | ThemeScheme::ForceDark => InterfaceColorScheme::Dark,
            ThemeScheme::PreferLight | ThemeScheme::ForceLight => InterfaceColorScheme::Light,
        }
    }
}

#[cfg(feature = "adwaita")]
impl From<ThemeScheme> for libadwaita::ColorScheme {
    fn from(scheme: ThemeScheme) -> Self {
        match scheme {
            ThemeScheme::Default => libadwaita::ColorScheme::Default,
            ThemeScheme::PreferLight => libadwaita::ColorScheme::PreferLight,
            ThemeScheme::PreferDark => libadwaita::ColorScheme::PreferDark,
            ThemeScheme::ForceLight => libadwaita::ColorScheme::ForceLight,
            ThemeScheme::ForceDark => libadwaita::ColorScheme::ForceDark,
        }
    }
}

#[cfg(feature = "adwaita")]
impl From<libadwaita::ColorScheme> for ThemeScheme {
    fn from(scheme: libadwaita::ColorScheme) -> Self {
        match scheme {
            libadwaita::ColorScheme::Default => ThemeScheme::Default,
            libadwaita::ColorScheme::PreferLight => ThemeScheme::PreferLight,
            libadwaita::ColorScheme::PreferDark => ThemeScheme::PreferDark,
            libadwaita::ColorScheme::ForceLight => ThemeScheme::ForceLight,
            libadwaita::ColorScheme::ForceDark => ThemeScheme::ForceDark,
            _ => ThemeScheme::Default,
        }
    }
}

impl fmt::Display for ThemeScheme {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            ThemeScheme::Default => "default",
            ThemeScheme::PreferLight => "prefer-light",
            ThemeScheme::PreferDark => "prefer-dark",
            ThemeScheme::ForceLight => "force-light",
            ThemeScheme::ForceDark => "force-dark",
        };
        formatter.write_str(name)
    }
}

impl FromStr for ThemeScheme {
    type Err = crate::theme::theme::ThemeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "default" => Ok(ThemeScheme::Default),
            "prefer-light" => Ok(ThemeScheme::PreferLight),
            "prefer-dark" => Ok(ThemeScheme::PreferDark),
            "force-light" => Ok(ThemeScheme::ForceLight),
            "force-dark" => Ok(ThemeScheme::ForceDark),
            _ => Err(crate::theme::theme::ThemeError::InvalidScheme(value.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_round_trips_through_strings() {
        for scheme in [
            ThemeScheme::Default,
            ThemeScheme::PreferLight,
            ThemeScheme::PreferDark,
            ThemeScheme::ForceLight,
            ThemeScheme::ForceDark,
        ] {
            assert_eq!(scheme.to_string().parse::<ThemeScheme>(), Ok(scheme));
        }
    }

    #[test]
    fn unknown_scheme_is_an_error() {
        assert!("dark".parse::<ThemeScheme>().is_err());
    }
}
