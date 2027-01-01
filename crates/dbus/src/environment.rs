use crate::property::StyleProperty;
use smearor_theme::StyleBackend;
use std::env;
use tracing::warn;

/// Theme configuration the process manager injects at spawn through
/// `IO_SMEAROR_STYLE_*` environment variables.
///
/// One variable per `io.smearor.Style1` property - the property's D-Bus
/// name in `SCREAMING_SNAKE_CASE` below
/// [`ENV_PREFIX`](crate::ENV_PREFIX):
///
/// | Variable                            | Format                              |
/// |-------------------------------------|-------------------------------------|
/// | `IO_SMEAROR_STYLE_COLOR_SCHEME`     | `default`/`prefer-light`/`prefer-dark`/`force-light`/`force-dark` |
/// | `IO_SMEAROR_STYLE_THEME_NAME`       | theme name; empty resets            |
/// | `IO_SMEAROR_STYLE_NAMED_COLORS`     | `name=color;name2=color2`; empty clears |
/// | `IO_SMEAROR_STYLE_STYLESHEET`       | inline CSS text; empty removes the stylesheet |
/// | `IO_SMEAROR_STYLE_MODE`             | `none`/`fixed`/`remember`/`follow` |
pub struct EnvironmentOverrides {
    /// Collected `(property, raw value)` pairs, in `StyleProperty::ALL`
    /// order - absent variables stay absent.
    values: Vec<(StyleProperty, String)>,
}

impl EnvironmentOverrides {
    /// Collects every `IO_SMEAROR_STYLE_*` variable present in the
    /// process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Collects via `lookup`; `from_env`'s testable core.
    fn from_lookup(lookup: impl Fn(&'static str) -> Option<String>) -> Self {
        let values = StyleProperty::ALL
            .iter()
            .filter(|property| property.is_writable())
            .filter_map(|property| lookup(property.env_name()).map(|raw| (*property, raw)))
            .collect();
        Self { values }
    }

    /// Whether any `IO_SMEAROR_STYLE_*` variable was set.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Applies every collected value to `backend` through the property's
    /// setter - the same path a D-Bus `Properties.Set` takes. Unparsable
    /// values are dropped with a warning.
    pub fn apply(&self, backend: &dyn StyleBackend) {
        for (property, raw) in &self.values {
            let Some(variant) = property.parse_env(raw) else {
                warn!(
                    property = property.dbus_name().as_str(),
                    value = raw,
                    env = property.env_name(),
                    "ignoring unparsable style env override"
                );
                continue;
            };
            if !property.set(backend, &variant) {
                warn!(property = property.dbus_name().as_str(), value = raw, "ignoring rejected style env override");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EnvironmentOverrides;
    use crate::names::ENV_PREFIX;
    use crate::property::StyleProperty;
    use std::collections::HashMap;

    #[test]
    fn collects_only_present_variables() {
        let mut env = HashMap::new();
        env.insert("IO_SMEAROR_STYLE_COLOR_SCHEME", "prefer-dark".to_string());
        env.insert("IO_SMEAROR_STYLE_THEME_NAME", "Adwaita".to_string());
        let overrides = EnvironmentOverrides::from_lookup(|name| env.get(name).cloned());
        assert_eq!(overrides.values.len(), 2);
        assert_eq!(overrides.values[0].0, StyleProperty::ColorScheme);
        assert_eq!(overrides.values[1].0, StyleProperty::ThemeName);
    }

    #[test]
    fn empty_when_nothing_is_set() {
        let overrides = EnvironmentOverrides::from_lookup(|_| None);
        assert!(overrides.is_empty());
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in StyleProperty::ALL.iter().filter(|property| property.is_writable()) {
            assert!(property.env_name().starts_with(ENV_PREFIX));
        }
    }
}
