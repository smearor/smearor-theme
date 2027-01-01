use crate::StyleProperty;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_color::NamedColor;

/// The read-only live mirror of `io.smearor.Style1` - filled from
/// `GetAll`/`Report*`/`PropertiesChanged` so consumers see the
/// effective style state without a second probe.
///
/// [`StyleConfig`](crate::StyleConfig) carries the writable desired
/// state; this report carries what the live backend actually is. The
/// split keeps profiles and spawn configs free of runtime state they
/// cannot own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct StyleReport {
    /// `KnownColorNames` - the named-color slots the backend honors
    /// in `NamedColors`/`SetNamedColor`; empty until reported or when
    /// the backend declares no known names.
    pub known_color_names: Vec<NamedColor>,
    /// `SupportedProperties` - the `io.smearor.Style1` properties the
    /// backend declares; empty until reported.
    pub supported_properties: Vec<String>,
}

impl StyleReport {
    /// Applies one read-only `io.smearor.Style1` property. Writable
    /// variants are desired state and ignored here; they belong to
    /// [`StyleConfig::apply`](crate::StyleConfig::apply).
    pub fn apply(&mut self, property: StyleProperty) {
        match property {
            StyleProperty::KnownColorNames(names) => self.known_color_names = names.into_vec(),
            StyleProperty::SupportedProperties(names) => self.supported_properties = names.into_vec(),
            StyleProperty::ColorScheme(_)
            | StyleProperty::ThemeName(_)
            | StyleProperty::NamedColors(_)
            | StyleProperty::Stylesheet(_)
            | StyleProperty::StyleMode(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ColorScheme;
    use crate::KnownColorNames;

    /// `apply` fills only the mirrored live fields.
    #[test]
    fn test_apply() {
        let mut report = StyleReport::default();
        report.apply(StyleProperty::KnownColorNames(KnownColorNames::from(vec![NamedColor::new("accent_color")])));
        assert_eq!(report.known_color_names, vec![NamedColor::new("accent_color")]);
        report.apply(StyleProperty::ColorScheme(ColorScheme::PreferDark));
        assert_eq!(report.known_color_names, vec![NamedColor::new("accent_color")]);
    }
}
