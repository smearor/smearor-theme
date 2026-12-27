use crate::method::StyleMethod;
use crate::names::INTERFACE_NAME;
use crate::names::INTERFACE_XML;
use crate::names::OBJECT_PATH;
use crate::property::StyleProperty;
use glib::WeakRef;
use glib::prelude::*;
use gtk4::Application;
use gtk4::gio::DBusConnection;
use gtk4::gio::DBusNodeInfo;
use gtk4::gio::RegistrationId;
use gtk4::gio::prelude::ApplicationExt;
use smearor_commons_contract::well_known::ERROR_UNKNOWN_METHOD;
use smearor_commons_daemon::glib_forward::SignalForwarding;
use smearor_theme::ThemeControl;
use std::str::FromStr;
use tracing::error;
use tracing::info;
use tracing::warn;

/// Owns the `io.smearor.Style1` registration of a [`ThemeControl`] on an
/// application's D-Bus connection. Dropping the service unregisters the
/// object and detaches signal forwarding.
#[derive(Debug)]
pub struct StyleService {
    /// Connection the object was registered on; needed to unregister.
    connection: DBusConnection,
    /// Registration of the `io.smearor.Style1` object; `Option` so
    /// `Drop` can take it without moving out of `&mut self`.
    registration_id: Option<RegistrationId>,
    /// Debounced `PropertiesChanged` forwarding.
    forwarding: SignalForwarding<WeakRef<ThemeControl>, StyleProperty>,
}

impl StyleService {
    /// Registers `io.smearor.Style1` at [`OBJECT_PATH`] on `connection`
    /// and drives `control` from incoming method calls. `None` when the
    /// interface XML fails to parse or the registration is refused (e.g.
    /// no session bus). The registration closures keep `control` alive
    /// for the lifetime of the service.
    pub fn register(connection: &DBusConnection, control: &ThemeControl) -> Option<Self> {
        let interface = match DBusNodeInfo::for_xml(INTERFACE_XML).ok().and_then(|node| node.lookup_interface(INTERFACE_NAME)) {
            Some(interface) => interface,
            None => {
                error!("style service: failed to parse interface XML");
                return None;
            }
        };

        let method_control = control.clone();
        let property_control = control.clone();
        let set_control = control.clone();
        let registration_id = connection
            .register_object(OBJECT_PATH, &interface)
            .method_call(
                move |_connection, _sender, _path, _interface, method, parameters, invocation| match StyleMethod::from_str(method) {
                    Ok(method) => method.dispatch(&method_control, &parameters, invocation),
                    Err(_) => invocation.return_dbus_error(ERROR_UNKNOWN_METHOD, method),
                },
            )
            .property(move |_connection, _sender, _path, _interface, property| match StyleProperty::from_str(property) {
                Ok(property) => property.variant(&property_control),
                // gio only calls this for declared properties; a
                // default-variant fallback cannot leave the handler.
                Err(_) => ().to_variant(),
            })
            .set_property(move |_connection, _sender, _path, _interface, property, value| match StyleProperty::from_str(property) {
                Ok(property) => property.set(&set_control, &value),
                Err(_) => false,
            })
            .build();

        match registration_id {
            Ok(registration_id) => {
                info!(%OBJECT_PATH, %INTERFACE_NAME, "style service: D-Bus interface registered");
                let forwarding = SignalForwarding::watching(connection, control);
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

    /// Registers the service on the application's D-Bus connection, when it
    /// has one. Convenience over [`StyleService::register`] for the common
    /// `GtkApplication`/`AdwApplication` case; `None` when the application
    /// is not registered on a bus.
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
