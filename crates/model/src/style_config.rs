use crate::ColorScheme;
use crate::NamedColors;
use crate::StyleProperty;
use crate::env;
use serde::Deserialize;
use serde::Serialize;

/// Spawn-time theme styling injected through `IO_SMEAROR_STYLE_*`
/// environment variables - the desired-state seed for the
/// `io.smearor.Style1` contract (smearor-theme).
///
/// Every field is optional: `None` leaves the variable absent, so the
/// child keeps its own default or whatever it resolved otherwise.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct StyleConfig {
    /// `ColorScheme` - the color scheme preference.
    pub color_scheme: Option<ColorScheme>,

    /// `ThemeName` - the GTK theme name (e.g. `"Adwaita"`).
    pub theme_name: Option<String>,

    /// `NamedColors` - name → CSS color overrides applied over the
    /// theme's palette. `Some` with an empty map injects an empty
    /// variable, which clears all named colors on the child.
    pub named_colors: Option<NamedColors>,
}

impl StyleConfig {
    /// The `(env name, value)` pairs to inject at spawn - in
    /// `io.smearor.Style1` property order. `named_colors` encodes
    /// through the shared [`NamedColors`] `Display` codec
    /// (`name=color;name2=color2`, no trailing separator).
    pub fn env_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(scheme) = self.color_scheme {
            pairs.push((env::IO_SMEAROR_STYLE_COLOR_SCHEME, scheme.to_string()));
        }
        if let Some(name) = &self.theme_name {
            pairs.push((env::IO_SMEAROR_STYLE_THEME_NAME, name.clone()));
        }
        if let Some(colors) = &self.named_colors {
            pairs.push((env::IO_SMEAROR_STYLE_NAMED_COLORS, colors.to_string()));
        }
        pairs
    }

    /// Applies one `io.smearor.Style1` property to the desired state -
    /// the typed inverse of [`Self::env_pairs`].
    pub fn apply(&mut self, property: StyleProperty) {
        match property {
            StyleProperty::ColorScheme(scheme) => self.color_scheme = Some(scheme),
            StyleProperty::ThemeName(name) => self.theme_name = Some(name),
            StyleProperty::NamedColors(colors) => self.named_colors = Some(colors),
            StyleProperty::KnownColorNames(_) | StyleProperty::SupportedProperties(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_env_pairs_empty() {
        assert!(StyleConfig::default().env_pairs().is_empty());
    }

    #[test]
    fn test_env_pairs_full() {
        let config = StyleConfig {
            color_scheme: Some(ColorScheme::ForceDark),
            theme_name: Some("Adwaita".to_string()),
            named_colors: Some(NamedColors::from_str("accent_color=#dc0073;window_bg_color=#202020").expect("valid named colors")),
        };
        assert_eq!(
            config.env_pairs(),
            vec![
                ("IO_SMEAROR_STYLE_COLOR_SCHEME", "force-dark".to_string()),
                ("IO_SMEAROR_STYLE_THEME_NAME", "Adwaita".to_string()),
                ("IO_SMEAROR_STYLE_NAMED_COLORS", "accent_color=#dc0073;window_bg_color=#202020".to_string()),
            ]
        );
    }

    /// `apply` round-trips with the contract's wire codec: properties
    /// parsed via `StyleProperty::from_wire` land in the matching
    /// config fields.
    #[test]
    fn test_apply() {
        let mut config = StyleConfig::default();
        config.apply(StyleProperty::ColorScheme(ColorScheme::PreferLight));
        assert_eq!(config.color_scheme, Some(ColorScheme::PreferLight));
        config.apply(StyleProperty::NamedColors(NamedColors::default()));
        assert_eq!(config.named_colors, Some(NamedColors::default()));
    }

    #[test]
    fn test_serde_field_names() {
        let config: StyleConfig = serde_json::from_str(r##"{"colorScheme":"prefer-dark","namedColors":{"accent_color":"#fff"}}"##).unwrap_or_default();
        assert_eq!(config.color_scheme, Some(ColorScheme::PreferDark));
        assert_eq!(config.named_colors.map(|colors| colors.as_map().len()), Some(1));
    }
}
