//! Well-known names of the `io.smearor.Style1` D-Bus contract.

/// D-Bus interface every smearor-integrated application implements.
pub const INTERFACE_NAME: &str = "io.smearor.Style1";

/// Object path the interface is served at, below the application's own
/// well-known bus name.
pub const OBJECT_PATH: &str = "/io/smearor/Style";

/// Prefix shared by all `io.smearor.Style1` environment variables -
/// the interface name uppercased. One variable per property; see
/// `io.smearor.Style1.xml` for the property names.
pub const ENV_PREFIX: &str = "IO_SMEAROR_STYLE";

/// The introspection XML of `io.smearor.Style1`.
pub(crate) const INTERFACE_XML: &str = include_str!("io.smearor.Style1.xml");

#[cfg(test)]
mod tests {
    use super::INTERFACE_NAME;
    use super::INTERFACE_XML;
    use crate::method::StyleMethod;
    use crate::property::StyleProperty;
    use gtk4::gio::DBusNodeInfo;
    use std::str::FromStr;

    #[test]
    fn interface_xml_parses() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Style1 must exist");
        for method in [
            "SetColorScheme",
            "GetColorScheme",
            "SetThemeName",
            "GetThemeName",
            "SetNamedColors",
            "GetNamedColors",
            "SetStylesheet",
            "GetStylesheet",
            "SetStyleMode",
            "GetStyleMode",
            "SetNamedColor",
            "UnsetNamedColor",
            "ClearNamedColors",
        ] {
            assert!(interface.lookup_method(method).is_some(), "missing method {method}");
        }
        assert!(interface.lookup_property("ColorScheme").is_some());
        // `KnownColorNames` is read-only - no `Set`/`Get` pair.
        assert!(interface.lookup_property("KnownColorNames").is_some());
    }

    /// Guards the XML <-> enum contract: every property must be declared
    /// together with its `Set`/`Get` method pair (the `Set`/`Get` names
    /// parse by construction once the property parses). gio exposes only
    /// `lookup_*`, so the check walks the enum side.
    #[test]
    fn declared_names_match_the_dispatch_enums() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Style1 must exist");
        for property in StyleProperty::ALL {
            let name = property.dbus_name();
            assert!(interface.lookup_property(name.as_str()).is_some(), "missing property {name}");
            // The read-only `KnownColorNames` declares no `Set`/`Get` pair.
            if property.is_writable() {
                for method in [format!("Set{name}"), format!("Get{name}")] {
                    assert!(interface.lookup_method(&method).is_some(), "missing method {method}");
                }
            }
        }
        // And the other direction: the declared names the service will
        // actually see must parse.
        for method in ["SetColorScheme", "GetThemeName", "SetNamedColors", "GetNamedColors"] {
            assert!(StyleMethod::from_str(method).is_ok(), "declared method {method} does not parse");
        }
    }
}
