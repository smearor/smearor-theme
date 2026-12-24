use crate::invalid_named_colors::InvalidNamedColors;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// The `NamedColors` map of `io.smearor.Style1`: GTK named-color
/// overrides (`accent_color`, `window_bg_color`, ...) mapped to CSS
/// color strings.
///
/// `Display`/`FromStr` carry the environment-variable codec used by
/// `IO_SMEAROR_STYLE_NAMED_COLORS`: `name=color;name2=color2`, no
/// trailing `;`; an empty string is the empty map (clears all
/// overrides).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct NamedColors(BTreeMap<String, String>);

impl NamedColors {
    /// The underlying name → color map.
    pub fn as_map(&self) -> &BTreeMap<String, String> {
        &self.0
    }

    /// Consumes the wrapper into the name → color map.
    pub fn into_map(self) -> BTreeMap<String, String> {
        self.0
    }

    /// `true` when no overrides are set.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<BTreeMap<String, String>> for NamedColors {
    fn from(map: BTreeMap<String, String>) -> Self {
        Self(map)
    }
}

impl From<NamedColors> for BTreeMap<String, String> {
    fn from(named_colors: NamedColors) -> Self {
        named_colors.0
    }
}

impl fmt::Display for NamedColors {
    /// `name=color;name2=color2` - no trailing `;`; the empty map
    /// formats to the empty string.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = self.0.iter().map(|(name, color)| format!("{name}={color}")).collect::<Vec<_>>().join(";");
        formatter.write_str(&joined)
    }
}

impl FromStr for NamedColors {
    type Err = InvalidNamedColors;

    /// Parses the `Display` form; each pair needs a `=` separator,
    /// empty pairs are skipped, an empty string parses to the empty
    /// map.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let mut map = BTreeMap::new();
        for pair in raw.split(';') {
            if pair.is_empty() {
                continue;
            }
            let (name, color) = pair.split_once('=').ok_or_else(|| InvalidNamedColors { pair: pair.to_string() })?;
            map.insert(name.to_string(), color.to_string());
        }
        Ok(Self(map))
    }
}

#[cfg(test)]
mod tests {
    use super::NamedColors;
    use std::collections::BTreeMap;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let named_colors = NamedColors::from(BTreeMap::from([
            ("accent_color".to_string(), "#8839ef".to_string()),
            ("window_bg_color".to_string(), "#24273a".to_string()),
        ]));
        assert_eq!(named_colors.to_string(), "accent_color=#8839ef;window_bg_color=#24273a");
        assert_eq!(NamedColors::from_str(&named_colors.to_string()), Ok(named_colors));
    }

    #[test]
    fn empty_string_parses_to_empty_map() {
        assert_eq!(NamedColors::from_str(""), Ok(NamedColors::default()));
    }

    #[test]
    fn rejects_pairs_without_separator() {
        assert!(NamedColors::from_str("accent_color").is_err());
    }
}
