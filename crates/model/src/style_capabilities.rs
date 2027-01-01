use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;

/// Bitflags over the five writable `io.smearor.Style1` properties -
/// which of them a `StyleBackend` honors.
///
/// `StyleCapabilities::ALL` is the `ThemeControl` path. The flag
/// algebra, the `SupportedProperties` listing and the introspection
/// filter ride on [`ContractCapabilities`] - this type contributes the
/// flag constants and the member tables. `KnownColorNames` is no
/// capability bit: it is the backend's own answer about which
/// `NamedColors` keys it honors, so it lives in `ALWAYS_DECLARED` and
/// every backend serves it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct StyleCapabilities(u8);

impl StyleCapabilities {
    /// `ColorScheme` (s) - the requested color scheme.
    pub const COLOR_SCHEME: Self = Self(1 << 0);
    /// `ThemeName` (s) - the requested `gtk-theme-name`.
    pub const THEME_NAME: Self = Self(1 << 1);
    /// `NamedColors` (a{ss}) - `name -> CSS color` overrides.
    pub const NAMED_COLORS: Self = Self(1 << 2);
    /// `Stylesheet` (s) - the backend's dedicated CSS provider.
    pub const STYLESHEET: Self = Self(1 << 3);
    /// `StyleMode` (s) - the declared rollout participation.
    pub const STYLE_MODE: Self = Self(1 << 4);

    /// Every writable contract property - the `ThemeControl` path.
    pub const ALL: Self = Self((1 << 5) - 1);

    /// `(flag, D-Bus name)` pairs in `io.smearor.Style1` declaration
    /// order - `supported_properties`' lookup table.
    const PROPERTY_FLAGS: [(Self, DBusPropertyName<'static>); 5] = [
        (Self::COLOR_SCHEME, property::COLOR_SCHEME),
        (Self::THEME_NAME, property::THEME_NAME),
        (Self::NAMED_COLORS, property::NAMED_COLORS),
        (Self::STYLESHEET, property::STYLESHEET),
        (Self::STYLE_MODE, property::STYLE_MODE),
    ];

    /// `SetNamedColor`/`UnsetNamedColor`/`ClearNamedColors` follow
    /// `NAMED_COLORS` - the methods outside the per-property
    /// `Set`/`Get` convention.
    const METHOD_FLAGS: [(Self, &'static str); 3] = [
        (Self::NAMED_COLORS, "SetNamedColor"),
        (Self::NAMED_COLORS, "UnsetNamedColor"),
        (Self::NAMED_COLORS, "ClearNamedColors"),
    ];

    /// `self | other` as a `const fn` - for `const` flag compositions
    /// where the `BitOr` impl is not callable.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl ContractCapabilities for StyleCapabilities {
    const ALL: Self = StyleCapabilities::ALL;
    const PROPERTY_FLAGS: &'static [(Self, DBusPropertyName<'static>)] = &StyleCapabilities::PROPERTY_FLAGS;
    const ALWAYS_DECLARED: &'static [DBusPropertyName<'static>] = &[property::KNOWN_COLOR_NAMES, property::SUPPORTED_PROPERTIES];
    const METHOD_FLAGS: &'static [(Self, &'static str)] = &StyleCapabilities::METHOD_FLAGS;

    fn from_bits(bits: u64) -> Self {
        Self(bits as u8)
    }

    fn to_bits(self) -> u64 {
        self.0 as u64
    }
}

smearor_commons_contract::impl_contract_capability_ops!(StyleCapabilities);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_properties_of_all_lists_every_contract_name() {
        let names: Vec<_> = StyleCapabilities::ALL.supported_properties().collect();
        assert_eq!(
            names,
            vec![
                property::COLOR_SCHEME,
                property::THEME_NAME,
                property::NAMED_COLORS,
                property::STYLESHEET,
                property::STYLE_MODE,
                property::KNOWN_COLOR_NAMES,
                property::SUPPORTED_PROPERTIES
            ]
        );
    }

    #[test]
    fn empty_backend_still_reports_known_color_names() {
        let names: Vec<_> = StyleCapabilities::empty().supported_properties().collect();
        assert_eq!(names, vec![property::KNOWN_COLOR_NAMES, property::SUPPORTED_PROPERTIES]);
        assert!(StyleCapabilities::empty().supports_property(property::KNOWN_COLOR_NAMES));
        assert!(!StyleCapabilities::empty().supports_property(property::COLOR_SCHEME));
    }

    #[test]
    fn union_selects_exactly_the_flagged_names() {
        let caps = StyleCapabilities::COLOR_SCHEME | StyleCapabilities::NAMED_COLORS;
        let names: Vec<_> = caps.supported_properties().collect();
        assert_eq!(
            names,
            vec![
                property::COLOR_SCHEME,
                property::NAMED_COLORS,
                property::KNOWN_COLOR_NAMES,
                property::SUPPORTED_PROPERTIES
            ]
        );
    }

    #[test]
    fn flag_operations() {
        let mut caps = StyleCapabilities::COLOR_SCHEME | StyleCapabilities::NAMED_COLORS;
        assert!(caps.contains(StyleCapabilities::COLOR_SCHEME));
        assert!(!caps.contains(StyleCapabilities::THEME_NAME));
        assert!(!caps.is_empty());

        caps &= StyleCapabilities::NAMED_COLORS;
        assert_eq!(caps, StyleCapabilities::NAMED_COLORS);

        caps.remove(StyleCapabilities::NAMED_COLORS);
        assert!(caps.is_empty());
        assert_eq!(caps, StyleCapabilities::empty());
    }

    /// A minimal document shaped like `io.smearor.Style1.xml`:
    /// method blocks of three-plus lines, properties with a trailing
    /// annotation each.
    const DOC: &str = concat!(
        "<node>\n",
        "  <interface name=\"io.smearor.Style1\">\n",
        "    <method name=\"SetColorScheme\">\n",
        "      <arg name=\"value\" type=\"s\" direction=\"in\"/>\n",
        "    </method>\n",
        "    <method name=\"GetThemeName\">\n",
        "      <arg name=\"value\" type=\"s\" direction=\"out\"/>\n",
        "    </method>\n",
        "    <method name=\"SetNamedColor\">\n",
        "      <arg name=\"name\" type=\"s\" direction=\"in\"/>\n",
        "      <arg name=\"color\" type=\"s\" direction=\"in\"/>\n",
        "    </method>\n",
        "    <method name=\"ClearNamedColors\"/>\n",
        "    <property name=\"ColorScheme\" type=\"s\" access=\"readwrite\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "    <property name=\"ThemeName\" type=\"s\" access=\"readwrite\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "    <property name=\"KnownColorNames\" type=\"as\" access=\"read\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "  </interface>\n",
        "</node>\n",
    );

    #[test]
    fn interface_xml_is_canonical_for_all() {
        assert_eq!(&*StyleCapabilities::ALL.interface_xml(DOC), DOC);
    }

    #[test]
    fn interface_xml_drops_unsupported_members() {
        let xml = StyleCapabilities::COLOR_SCHEME.interface_xml(DOC);
        assert!(xml.contains("SetColorScheme"));
        assert!(xml.contains("<property name=\"ColorScheme\""));
        assert!(!xml.contains("GetThemeName"));
        assert!(!xml.contains("SetNamedColor"));
        assert!(!xml.contains("ClearNamedColors"));
        assert!(!xml.contains("<property name=\"ThemeName\""));
        // `KnownColorNames` is not capability-gated - it stays.
        assert!(xml.contains("<property name=\"KnownColorNames\""));
        assert_eq!(xml.matches("<annotation").count(), 2);
    }

    #[test]
    fn interface_xml_gates_named_color_ops_on_named_colors() {
        let xml = StyleCapabilities::NAMED_COLORS.interface_xml(DOC);
        assert!(xml.contains("SetNamedColor"));
        assert!(xml.contains("ClearNamedColors"));
        assert!(!xml.contains("SetColorScheme"));
    }

    #[test]
    fn supports_property_inverts_supported_properties() {
        let caps = StyleCapabilities::COLOR_SCHEME | StyleCapabilities::NAMED_COLORS;
        for (flag, name) in StyleCapabilities::PROPERTY_FLAGS {
            assert_eq!(caps.supports_property(name), caps.contains(flag), "{name}");
        }
    }
}
