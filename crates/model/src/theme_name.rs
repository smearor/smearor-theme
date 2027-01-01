use serde::Deserialize;
use serde::Serialize;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The requested `gtk-theme-name` carried by `io.smearor.Style1`'s
/// `ThemeName` property (e.g. `"Adwaita"`).
///
/// The empty string is the contract's reset spelling:
/// `SetThemeName("")` and `IO_SMEAROR_STYLE_THEME_NAME=""` clear the
/// override so the application falls back to the GTK default theme -
/// absent vs. empty are distinct states, so the wrapper is infallible.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ThemeName(String);

impl ThemeName {
    /// The name text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `true` for the reset spelling - the empty string that clears
    /// the override.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Consumes the wrapper into the name text.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl From<String> for ThemeName {
    fn from(name: String) -> Self {
        Self(name)
    }
}

impl From<&str> for ThemeName {
    fn from(name: &str) -> Self {
        Self(name.to_string())
    }
}

impl From<ThemeName> for String {
    fn from(name: ThemeName) -> Self {
        name.0
    }
}

impl fmt::Display for ThemeName {
    /// The wire spelling - the name as-is, `""` for the reset.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for ThemeName {
    type Err = Infallible;

    /// Every string is a valid `ThemeName` - the empty string is the
    /// reset spelling, not an error.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(Self(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeName;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let name = ThemeName::from("Adwaita-dark");
        assert_eq!(name.to_string(), "Adwaita-dark");
        assert_eq!(ThemeName::from_str("Adwaita-dark"), Ok(name));
    }

    #[test]
    fn empty_string_is_the_reset_spelling() {
        let name = ThemeName::from("");
        assert!(name.is_empty());
        assert_eq!(name.to_string(), "");
    }

    #[test]
    fn string_conversions_round_trip() {
        let name = ThemeName::from("Adwaita".to_string());
        assert_eq!(name.as_str(), "Adwaita");
        assert_eq!(String::from(name), "Adwaita");
    }
}
