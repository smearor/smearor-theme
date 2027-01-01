use crate::property::StyleProperty;
use crate::unknown_method::UnknownMethod;
use glib::Variant;
use gtk4::gio::DBusMethodInvocation;
use smearor_commons_color::NamedColor;
use smearor_commons_contract::well_known::ERROR_INVALID_ARGS;
use smearor_theme::StyleBackend;
use std::str::FromStr;

/// A method declared by `io.smearor.Style1` (see
/// `io.smearor.Style1.xml`). Beyond the named-color convenience calls,
/// every writable property `X` of the interface is reachable through a
/// `SetX`/`GetX` method pair - `SetColorScheme`/`GetColorScheme` are
/// simply the `ColorScheme`-property instances of that scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StyleMethod {
    /// `SetNamedColor(s name, s color)` - adds or replaces a single
    /// named-color override.
    SetNamedColor,
    /// `UnsetNamedColor(s name)` - drops a single override; unknown
    /// names are ignored.
    UnsetNamedColor,
    /// `ClearNamedColors()` - drops all overrides.
    ClearNamedColors,
    /// `SetX(v value)` - applies `value` to property `X`, e.g.
    /// `SetColorScheme`, `SetThemeName`, `SetNamedColors`.
    Set(StyleProperty),
    /// `GetX() -> (v value)` - returns property `X`'s current value, e.g.
    /// `GetColorScheme`, `GetThemeName`, `GetNamedColors`.
    Get(StyleProperty),
}

impl StyleMethod {
    /// Dispatches the call against `backend` and replies on `invocation`.
    /// Parameter mismatches and rejected writes are answered with
    /// `org.freedesktop.DBus.Error.InvalidArgs`.
    pub(crate) fn dispatch(&self, backend: &dyn StyleBackend, parameters: &Variant, invocation: DBusMethodInvocation) {
        match self {
            Self::SetNamedColor => match parameters.get::<(String, String)>() {
                Some((name, color)) => {
                    if backend.apply_named_color(&NamedColor::from(name), &color) {
                        invocation.return_value(None);
                    } else {
                        self.invalid_args(invocation);
                    }
                }
                None => self.invalid_args(invocation),
            },
            Self::UnsetNamedColor => match parameters.get::<(String,)>() {
                Some((name,)) => {
                    backend.unset_named_color(&NamedColor::from(name));
                    invocation.return_value(None);
                }
                None => self.invalid_args(invocation),
            },
            Self::ClearNamedColors => {
                backend.clear_named_colors();
                invocation.return_value(None);
            }
            Self::Set(property) => {
                let valid = parameters.n_children() == 1 && property.set(backend, &parameters.child_value(0));
                if valid {
                    invocation.return_value(None);
                } else {
                    self.invalid_args(invocation);
                }
            }
            Self::Get(property) => {
                let result = Variant::tuple_from_iter([property.variant(backend)]);
                invocation.return_value(Some(&result));
            }
        }
    }

    /// Replies `InvalidArgs` with this method's expected signature.
    fn invalid_args(&self, invocation: DBusMethodInvocation) {
        let hint = match self {
            Self::SetNamedColor => "expected (name: s, color: s)",
            Self::UnsetNamedColor => "expected (name: s)",
            Self::ClearNamedColors => "expected ()",
            Self::Set(property) => match property {
                StyleProperty::ColorScheme => "expected (scheme: s)",
                StyleProperty::ThemeName => "expected (name: s)",
                StyleProperty::NamedColors => "expected (colors: a{ss})",
                StyleProperty::Stylesheet => "expected (css: s)",
                StyleProperty::StyleMode => "expected (mode: s)",
                StyleProperty::KnownColorNames | StyleProperty::SupportedProperties => "property is read-only",
            },
            Self::Get(_) => "expected ()",
        };
        invocation.return_dbus_error(ERROR_INVALID_ARGS, hint);
    }
}

impl FromStr for StyleMethod {
    type Err = UnknownMethod;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "SetNamedColor" => Ok(Self::SetNamedColor),
            "UnsetNamedColor" => Ok(Self::UnsetNamedColor),
            "ClearNamedColors" => Ok(Self::ClearNamedColors),
            _ => name
                .strip_prefix("Set")
                .and_then(|property| StyleProperty::from_str(property).ok().filter(StyleProperty::is_writable).map(Self::Set))
                .or_else(|| {
                    name.strip_prefix("Get")
                        .and_then(|property| StyleProperty::from_str(property).ok().map(Self::Get))
                })
                .ok_or_else(|| UnknownMethod(name.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StyleMethod;
    use crate::property::StyleProperty;
    use std::str::FromStr;

    #[test]
    fn parses_declared_method_names() {
        assert_eq!(StyleMethod::from_str("SetNamedColor"), Ok(StyleMethod::SetNamedColor));
        assert_eq!(StyleMethod::from_str("UnsetNamedColor"), Ok(StyleMethod::UnsetNamedColor));
        assert_eq!(StyleMethod::from_str("ClearNamedColors"), Ok(StyleMethod::ClearNamedColors));
        assert_eq!(StyleMethod::from_str("SetColorScheme"), Ok(StyleMethod::Set(StyleProperty::ColorScheme)));
        assert_eq!(StyleMethod::from_str("GetNamedColors"), Ok(StyleMethod::Get(StyleProperty::NamedColors)));
        assert_eq!(StyleMethod::from_str("SetThemeName"), Ok(StyleMethod::Set(StyleProperty::ThemeName)));
    }

    #[test]
    fn rejects_unknown_method_names() {
        assert!(StyleMethod::from_str("set_color_scheme").is_err());
        assert!(StyleMethod::from_str("SetNamed").is_err());
        assert!(StyleMethod::from_str("SetFoo").is_err());
        assert!(StyleMethod::from_str("").is_err());
    }
}
