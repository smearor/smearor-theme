use crate::backend_source::BackendSource;
use crate::method::StyleMethod;
use crate::names::INTERFACE_NAME;
use crate::names::INTERFACE_XML;
use crate::names::OBJECT_PATH;
use crate::property::StyleProperty;
use glib::prelude::*;
use gtk4::Application;
use gtk4::gio::DBusConnection;
use gtk4::gio::DBusNodeInfo;
use gtk4::gio::RegistrationId;
use gtk4::gio::prelude::ApplicationExt;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::well_known::ERROR_UNKNOWN_METHOD;
use smearor_commons_daemon::glib_forward::SignalForwarding;
use smearor_theme::StyleBackend;
use smearor_theme::ThemeControl;
use std::rc::Rc;
use std::str::FromStr;
use tracing::error;
use tracing::info;
use tracing::warn;

/// Owns the `io.smearor.Style1` registration on an application's D-Bus
/// connection. The served object is a [`StyleBackend`] - a
/// [`ThemeControl`] or an engine-side implementation; its
/// [`StyleBackend::capabilities`] select which contract members get
/// declared. Dropping the service unregisters the object and detaches
/// signal forwarding.
#[derive(Debug)]
pub struct StyleService {
    /// Connection the object was registered on; needed to unregister.
    connection: DBusConnection,
    /// Registration of the `io.smearor.Style1` object; `Option` so
    /// `Drop` can take it without moving out of `&mut self`.
    registration_id: Option<RegistrationId>,
    /// Debounced `PropertiesChanged` forwarding.
    forwarding: SignalForwarding<BackendSource, StyleProperty>,
}

impl StyleService {
    /// Registers `io.smearor.Style1` at [`OBJECT_PATH`] on `connection`
    /// and drives `backend` from incoming method calls. `None` when the
    /// interface XML fails to parse or the registration is refused (e.g.
    /// no session bus). The registration closures keep `backend` alive
    /// for the lifetime of the service.
    ///
    /// The interface is restricted to `backend.capabilities()`; value
    /// reads (`Get`/`GetAll`/`PropertiesChanged`) and
    /// [`StyleBackend::watch`]-driven change forwarding run through the
    /// trait - no GObject is required on the far end. The registration
    /// closures hold `backend` for the registration's lifetime; the
    /// forwarding reads through a weak handle, so nothing else has to
    /// keep it alive.
    pub fn register_backend(connection: &DBusConnection, backend: Rc<dyn StyleBackend>) -> Option<Self> {
        Self::register_backend_at(connection, OBJECT_PATH, backend)
    }

    /// Like [`Self::register_backend`], but the object hangs at
    /// `object_path` instead of [`OBJECT_PATH`] - the instance
    /// variant. `PropertiesChanged` and contract signals emit from
    /// `object_path`, so watchers on `/io/smearor/Style/<id>` only
    /// see emissions coming from exactly that path.
    pub fn register_backend_at(connection: &DBusConnection, object_path: &str, backend: Rc<dyn StyleBackend>) -> Option<Self> {
        let interface = match DBusNodeInfo::for_xml(&backend.capabilities().interface_xml(INTERFACE_XML))
            .ok()
            .and_then(|node| node.lookup_interface(INTERFACE_NAME))
        {
            Some(interface) => interface,
            None => {
                error!("style service: failed to parse interface XML");
                return None;
            }
        };

        let method_backend = backend.clone();
        let get_backend = backend.clone();
        let set_backend = backend.clone();
        let registration_id = connection
            .register_object(object_path, &interface)
            .method_call(
                move |_connection, _sender, _path, _interface, method, parameters, invocation| match StyleMethod::from_str(method) {
                    Ok(method) => method.dispatch(&*method_backend, &parameters, invocation),
                    Err(_) => invocation.return_dbus_error(ERROR_UNKNOWN_METHOD, method),
                },
            )
            .property(move |_connection, _sender, _path, _interface, property| match StyleProperty::from_str(property) {
                Ok(property) => property.variant(&*get_backend),
                // gio only calls this for declared properties; a
                // default-variant fallback cannot leave the handler.
                Err(_) => ().to_variant(),
            })
            .set_property(move |_connection, _sender, _path, _interface, property, value| match StyleProperty::from_str(property) {
                Ok(property) => property.set(&*set_backend, &value),
                Err(_) => false,
            })
            .build();

        match registration_id {
            Ok(registration_id) => {
                info!(%object_path, %INTERFACE_NAME, "style service: D-Bus interface registered");
                let mut forwarding = SignalForwarding::new_at(connection, BackendSource::new(&backend), object_path);
                forwarding.watch_fn(|notify| backend.watch(notify), |_| true);
                Some(Self {
                    connection: connection.clone(),
                    registration_id: Some(registration_id),
                    forwarding,
                })
            }
            Err(error) => {
                warn!(%error, "style service: failed to register D-Bus object");
                None
            }
        }
    }

    /// The control path of [`StyleService::register_backend`] - the
    /// control's own `StyleBackend` impl declares every contract
    /// property and forwards `notify` from its pspecs.
    pub fn register(connection: &DBusConnection, control: &ThemeControl) -> Option<Self> {
        Self::register_backend(connection, Rc::new(control.clone()))
    }

    /// Registers the service on the application's D-Bus connection, when it
    /// has one. Convenience over [`StyleService::register`] for the common
    /// `GtkApplication`/`AdwApplication` case; `None` when the
    /// application is not registered on a bus.
    pub fn register_for_application(application: &impl IsA<Application>, control: &ThemeControl) -> Option<Self> {
        application
            .upcast_ref::<Application>()
            .dbus_connection()
            .and_then(|connection| Self::register(&connection, control))
    }
}

impl Drop for StyleService {
    fn drop(&mut self) {
        self.forwarding.disconnect();
        if let Some(registration_id) = self.registration_id.take()
            && let Err(error) = self.connection.unregister_object(registration_id)
        {
            warn!(%error, "style service: failed to unregister D-Bus object");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::backend_source::BackendSource;
    use crate::names::INTERFACE_NAME;
    use crate::names::INTERFACE_XML;
    use crate::names::OBJECT_PATH;
    use crate::property::StyleProperty;
    use glib::MainContext;
    use glib::Variant;
    use glib::prelude::*;
    use gtk4::gio;
    use gtk4::gio::DBusNodeInfo;
    use smearor_commons_color::NamedColor;
    use smearor_commons_contract::ContractCapabilities;
    use smearor_commons_contract::PspecName;
    use smearor_commons_contract::well_known::PROPERTIES_INTERFACE;
    use smearor_commons_contract::well_known::SIGNAL_PROPERTIES_CHANGED;
    use smearor_commons_daemon::glib_forward::ContractSource;
    use smearor_commons_daemon::glib_forward::SignalForwarding;
    use smearor_theme::StyleBackend;
    use smearor_theme::WatchCallback;
    use smearor_theme::theme::property_name;
    use smearor_theme_model::KnownColorNames;
    use smearor_theme_model::NamedColors;
    use smearor_theme_model::StyleCapabilities;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Duration;
    use std::time::Instant;

    /// A minimal `StyleBackend`: a `NamedColors` map in a cell,
    /// `caps = NAMED_COLORS`, its own slot vocabulary (`ghost`,
    /// `board` - deliberately not libadwaita's) and a captured
    /// `watch` callback the test fires manually.
    struct MockBackend {
        /// Current override map - `named_colors`/`set_named_colors`
        /// round-trips it.
        named_colors: RefCell<NamedColors>,
        /// The slot names `apply_named_color` honors -
        /// `known_color_names` mirrors it.
        vocab: KnownColorNames,
        /// The callback `watch` was armed with, if any.
        watch_cb: RefCell<Option<WatchCallback>>,
    }

    impl std::fmt::Debug for MockBackend {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("MockBackend").field("named_colors", &self.named_colors).finish()
        }
    }

    impl Default for MockBackend {
        fn default() -> Self {
            Self {
                named_colors: RefCell::new(NamedColors::default()),
                vocab: KnownColorNames::from(vec![NamedColor::new("ghost"), NamedColor::new("board")]),
                watch_cb: RefCell::new(None),
            }
        }
    }

    impl MockBackend {
        /// Invokes the armed `watch` callback, as a backend would on a
        /// property change.
        fn fire(&self, name: PspecName<'static>) {
            if let Some(callback) = self.watch_cb.borrow().as_ref() {
                callback(name);
            }
        }
    }

    impl StyleBackend for MockBackend {
        fn named_colors(&self) -> NamedColors {
            self.named_colors.borrow().clone()
        }

        fn set_named_colors(&self, colors: NamedColors) -> bool {
            self.named_colors.replace(colors);
            true
        }

        fn apply_named_color(&self, name: &NamedColor, color: &str) -> bool {
            if !self.vocab.as_slice().contains(name) {
                return false;
            }
            let mut map = self.named_colors.borrow().clone().into_map();
            map.insert(name.clone(), color.to_string());
            self.named_colors.replace(NamedColors::from(map));
            true
        }

        fn unset_named_color(&self, name: &NamedColor) {
            let mut map = self.named_colors.borrow().clone().into_map();
            if map.remove(name).is_some() {
                self.named_colors.replace(NamedColors::from(map));
            }
        }

        fn clear_named_colors(&self) {
            self.named_colors.replace(NamedColors::default());
        }

        fn known_color_names(&self) -> KnownColorNames {
            self.vocab.clone()
        }

        fn capabilities(&self) -> StyleCapabilities {
            StyleCapabilities::NAMED_COLORS
        }

        fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
            self.watch_cb.replace(Some(callback));
            None
        }
    }

    #[test]
    fn minimal_backend_filters_interface_xml() {
        let xml = StyleCapabilities::NAMED_COLORS.interface_xml(INTERFACE_XML);
        let node = DBusNodeInfo::for_xml(&xml).expect("filtered XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Style1 must exist");
        assert!(interface.lookup_property("NamedColors").is_some());
        assert!(interface.lookup_method("SetNamedColors").is_some());
        assert!(interface.lookup_method("GetNamedColors").is_some());
        assert!(interface.lookup_method("SetNamedColor").is_some());
        assert!(interface.lookup_method("UnsetNamedColor").is_some());
        assert!(interface.lookup_method("ClearNamedColors").is_some());
        // Always-declared, independent of the flags.
        assert!(interface.lookup_property("KnownColorNames").is_some());
        for dropped in ["ColorScheme", "ThemeName", "Stylesheet", "StyleMode"] {
            assert!(interface.lookup_property(dropped).is_none(), "{dropped} should be filtered");
            assert!(interface.lookup_method(&format!("Set{dropped}")).is_none());
            assert!(interface.lookup_method(&format!("Get{dropped}")).is_none());
        }
    }

    #[test]
    fn unsupported_and_readonly_property_set_is_rejected() {
        let backend = MockBackend::default();
        // `ColorScheme` is not declared by a NAMED_COLORS backend.
        assert!(!StyleProperty::ColorScheme.set(&backend, &"prefer-dark".to_variant()));
        // `KnownColorNames` is declared but read-only.
        assert!(!StyleProperty::KnownColorNames.set(&backend, &vec!["accent_color".to_string()].to_variant()));
        // A declared, writable property round-trips.
        let map = std::collections::BTreeMap::from([(smearor_commons_color::NamedColor::new("accent_color"), "#ff0000".to_string())]);
        assert!(StyleProperty::NamedColors.set(&backend, &map.to_variant()));
        assert_eq!(backend.named_colors().as_map().get("accent_color").map(String::as_str), Some("#ff0000"));
    }

    /// `interface_xml(ALL)` returns the canonical document unchanged -
    /// the fast path every full-capability backend takes.
    #[test]
    fn all_capabilities_return_the_canonical_xml() {
        let xml = StyleCapabilities::ALL.interface_xml(INTERFACE_XML);
        assert!(matches!(xml, std::borrow::Cow::Borrowed(_)));
        assert_eq!(xml.as_ref(), INTERFACE_XML);
    }

    /// A backend with its own vocabulary: declared names are applied,
    /// unknown ones rejected - the `SetNamedColor` dispatch maps the
    /// `false` to `InvalidArgs`.
    #[test]
    fn vocabulary_gates_apply_named_color() {
        let backend = MockBackend::default();
        assert!(backend.apply_named_color(&NamedColor::new("ghost"), "#ffffff"));
        assert_eq!(backend.named_colors().as_map().get("ghost").map(String::as_str), Some("#ffffff"));
        assert!(!backend.apply_named_color(&NamedColor::new("accent_color"), "#ffffff"));
        assert!(!backend.named_colors().as_map().contains_key("accent_color"));
    }

    /// `UnsetNamedColor`/`ClearNamedColors` update the map the same
    /// way their dispatch arms report success.
    #[test]
    fn unset_and_clear_update_the_map() {
        let backend = MockBackend::default();
        backend.apply_named_color(&NamedColor::new("ghost"), "#ffffff");
        backend.unset_named_color(&NamedColor::new("ghost"));
        assert!(backend.named_colors().is_empty());
        backend.apply_named_color(&NamedColor::new("board"), "#000000");
        backend.clear_named_colors();
        assert!(backend.named_colors().is_empty());
    }

    /// `GetAll` serves the declared vocabulary: `KnownColorNames`
    /// reads back as an `as` of the backend's slots - and stays
    /// read-only through the `Set` path.
    #[test]
    fn known_color_names_reads_back_and_stays_read_only() {
        let backend = MockBackend::default();
        let variant = StyleProperty::KnownColorNames.variant(&backend);
        assert_eq!(variant.get::<Vec<String>>(), Some(vec!["ghost".to_string(), "board".to_string()]));
        assert!(!StyleProperty::KnownColorNames.set(&backend, &variant));
    }

    /// `GetAll`/`Get` on `SupportedProperties` answers exactly the
    /// names the backend declares - capability bits plus the
    /// always-declared meta-info.
    #[test]
    fn supported_properties_reports_the_declared_names() {
        let backend = MockBackend::default();
        let variant = StyleProperty::SupportedProperties.variant(&backend);
        assert_eq!(
            variant.get::<Vec<String>>(),
            Some(vec!["NamedColors".to_string(), "KnownColorNames".to_string(), "SupportedProperties".to_string()])
        );
        // And stays read-only.
        assert!(!StyleProperty::SupportedProperties.set(&backend, &variant));
    }

    /// `watch`-driven `PropertiesChanged` on a real session bus; skipped
    /// when no bus is reachable (CI, sandboxes).
    #[test]
    fn backend_watch_emits_properties_changed() {
        let Ok(connection) = gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>) else {
            return;
        };
        let mock = Rc::new(MockBackend::default());
        let backend: Rc<dyn StyleBackend> = mock.clone();
        mock.set_named_colors(NamedColors::from(std::collections::BTreeMap::from([(
            smearor_commons_color::NamedColor::new("accent_color"),
            "#ff0000".to_string(),
        )])));

        let mut forwarding = SignalForwarding::new(&connection, BackendSource::new(&backend));
        forwarding.watch_fn(|notify| backend.watch(notify), |_| true);

        let seen = std::rc::Rc::new(std::cell::Cell::new(false));
        let check = seen.clone();
        let _subscription = connection.subscribe_to_signal(
            None::<&str>,
            Some(PROPERTIES_INTERFACE),
            Some(SIGNAL_PROPERTIES_CHANGED),
            Some(OBJECT_PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |signal| {
                let Some((_interface, changed, _invalidated)) = signal.parameters.get::<(String, HashMap<String, Variant>, Vec<String>)>() else {
                    return;
                };
                check.set(changed.contains_key("NamedColors"));
            },
        );

        mock.fire(property_name::NAMED_COLORS);

        // The 200 ms settle window plus the bus round-trip: poll the
        // default main context until the signal lands.
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && !seen.get() {
            MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(seen.get(), "PropertiesChanged with NamedColors was not emitted");
        assert_eq!(
            BackendSource::new(&backend)
                .variant_of(&StyleProperty::NamedColors)
                .and_then(|v| v.get::<std::collections::BTreeMap<String, String>>())
                .and_then(|map| map.get("accent_color").cloned()),
            Some("#ff0000".to_string())
        );
    }
}
