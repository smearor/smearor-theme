use crate::unknown_style_mode::UnknownStyleMode;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// How the application participates in theme rollouts - the payload
/// of `io.smearor.Style1`'s `StyleMode` property.
///
/// The property is meta-state: the backend holds and reports the
/// value, the application never branches on it - the theme daemon
/// writes the participation it configured for the app's label.
///
/// The `Display`/`FromStr` pair carries the wire name used by
/// `io.smearor.Style1`'s `StyleMode` and by the
/// `IO_SMEAROR_STYLE_MODE` environment variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "glib", derive(glib::Enum), enum_type(name = "SmearorThemeStyleMode"))]
pub enum StyleMode {
    /// Never styled - the app's own declarations always win.
    None,
    /// Theme applies; manual `Style1` writes stay until the next
    /// apply.
    #[default]
    Fixed,
    /// Like `fixed`; the daemon persists the last rollout per target
    /// and re-applies it after restart/respawn.
    Remember,
    /// Like `remember`; additionally wallpaper palette hints derive
    /// styles onto the target.
    Follow,
}

impl StyleMode {
    /// Every declared mode - `FromStr`'s lookup table.
    pub const ALL: &'static [Self] = &[Self::None, Self::Fixed, Self::Remember, Self::Follow];
}

impl fmt::Display for StyleMode {
    /// Canonical string form: `"none"`, `"fixed"`, `"remember"` or
    /// `"follow"`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            StyleMode::None => "none",
            StyleMode::Fixed => "fixed",
            StyleMode::Remember => "remember",
            StyleMode::Follow => "follow",
        };
        formatter.write_str(name)
    }
}

impl FromStr for StyleMode {
    type Err = UnknownStyleMode;

    /// Parses [`StyleMode`]'s `Display` form.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|mode| mode.to_string() == value)
            .ok_or_else(|| UnknownStyleMode { input: value.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::StyleMode;
    use std::str::FromStr;

    #[test]
    fn mode_round_trips_through_strings() {
        for mode in StyleMode::ALL {
            assert_eq!(StyleMode::from_str(&mode.to_string()), Ok(*mode));
        }
    }

    #[test]
    fn rejects_unknown_modes() {
        assert!(StyleMode::from_str("auto").is_err());
        assert!(StyleMode::from_str("").is_err());
    }

    #[test]
    fn serde_uses_lowercase() {
        assert_eq!(serde_json::to_string(&StyleMode::Remember).unwrap(), "\"remember\"");
    }
}
