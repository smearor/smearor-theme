use serde::Deserialize;
use serde::Serialize;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The inline CSS text carried by `io.smearor.Style1`'s `Stylesheet`
/// property - the content of the backend's dedicated `CssProvider`
/// (installed at `USER + 1`, below named-color overrides).
///
/// The empty string is the contract's removal spelling:
/// `SetStylesheet("")` and `IO_SMEAROR_STYLE_STYLESHEET=""` remove the
/// provider - absent vs. empty are distinct states, so the wrapper is
/// infallible. The payload is passed through unparsed: validating CSS
/// is the renderer's job, not the contract's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Stylesheet(String);

impl Stylesheet {
    /// The CSS text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `true` for the removal spelling - the empty string that drops
    /// the provider.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Consumes the wrapper into the CSS text.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl From<String> for Stylesheet {
    fn from(css: String) -> Self {
        Self(css)
    }
}

impl From<&str> for Stylesheet {
    fn from(css: &str) -> Self {
        Self(css.to_string())
    }
}

impl From<Stylesheet> for String {
    fn from(stylesheet: Stylesheet) -> Self {
        stylesheet.0
    }
}

impl fmt::Display for Stylesheet {
    /// The wire spelling - the CSS text as-is, `""` for removal.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for Stylesheet {
    type Err = Infallible;

    /// Every string is a valid `Stylesheet` payload - the empty
    /// string is the removal spelling, not an error.
    fn from_str(css: &str) -> Result<Self, Self::Err> {
        Ok(Self(css.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::Stylesheet;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let stylesheet = Stylesheet::from("window { background: black; }");
        assert_eq!(stylesheet.to_string(), "window { background: black; }");
        assert_eq!(Stylesheet::from_str("window { background: black; }"), Ok(stylesheet));
    }

    #[test]
    fn empty_string_is_the_removal_spelling() {
        let stylesheet = Stylesheet::default();
        assert!(stylesheet.is_empty());
        assert_eq!(stylesheet.to_string(), "");
    }

    #[test]
    fn string_conversions_round_trip() {
        let stylesheet = Stylesheet::from("window {}".to_string());
        assert_eq!(stylesheet.as_str(), "window {}");
        assert_eq!(String::from(stylesheet), "window {}");
    }
}
