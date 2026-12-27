use serde::Deserialize;
use serde::Serialize;
use smearor_commons_color::NamedColor;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The `KnownColorNames` list of `io.smearor.Style1`: the named-color
/// slots a backend honors in [`NamedColors`](crate::NamedColors)/
/// `SetNamedColor` - GTK backends report the `accent_*`/`window_*`/
/// `view_*` adwaita vocabulary, engine backends their own accent
/// slots. Entries are [`NamedColor`]s - the same type as the
/// `NamedColors` map keys.
///
/// Read-only on the bus: there is no `IO_SMEAROR_STYLE_*` consumer,
/// so `Display`/`FromStr` exist only as the wire codec of
/// `GetAll`/`PropertiesChanged` payloads - `name;name2`, no trailing
/// `;`, empty segments skipped (the same separators as
/// [`NamedColors`](crate::NamedColors), without `=value`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct KnownColorNames(Vec<NamedColor>);

impl KnownColorNames {
    /// The name list as a slice.
    pub fn as_slice(&self) -> &[NamedColor] {
        &self.0
    }

    /// Consumes the wrapper into the name list.
    pub fn into_vec(self) -> Vec<NamedColor> {
        self.0
    }

    /// `true` when the backend declares no known names.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<Vec<NamedColor>> for KnownColorNames {
    fn from(names: Vec<NamedColor>) -> Self {
        Self(names)
    }
}

impl From<KnownColorNames> for Vec<NamedColor> {
    fn from(names: KnownColorNames) -> Self {
        names.0
    }
}

impl fmt::Display for KnownColorNames {
    /// `name;name2` - no trailing `;`; the empty list formats to the
    /// empty string.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = self.0.iter().map(NamedColor::as_str).collect::<Vec<_>>().join(";");
        formatter.write_str(&joined)
    }
}

impl FromStr for KnownColorNames {
    type Err = Infallible;

    /// Parses the `Display` form; empty segments are skipped, an empty
    /// string parses to the empty list. Every input is a valid name
    /// list - the parse cannot fail.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            raw.split(';')
                .filter(|name| !name.is_empty())
                .map(|name| NamedColor::from(name.to_string()))
                .collect(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::KnownColorNames;
    use super::NamedColor;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let names = KnownColorNames::from(vec![NamedColor::new("accent_color"), NamedColor::new("window_bg_color")]);
        assert_eq!(names.to_string(), "accent_color;window_bg_color");
        assert_eq!(KnownColorNames::from_str(&names.to_string()), Ok(names));
    }

    #[test]
    fn empty_string_parses_to_empty_list() {
        assert_eq!(KnownColorNames::from_str(""), Ok(KnownColorNames::default()));
        assert_eq!(KnownColorNames::from_str(";;"), Ok(KnownColorNames::default()));
    }
}
