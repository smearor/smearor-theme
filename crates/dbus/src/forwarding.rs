use crate::forward_state::ForwardState;
use crate::property::StyleProperty;
use glib::SignalHandlerId;
use glib::SourceId;
use glib::Variant;
use glib::WeakRef;
use glib::prelude::*;
use gtk4::gio::DBusConnection;
use smearor_theme::ThemeControl;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Debounced forwarding of `notify` on the control to the bus.
/// Properties changed inside the settle window are accumulated and
/// emitted as a single `PropertiesChanged`. Held by
/// [`crate::StyleService`]; [`SignalForwarding::disconnect`] detaches the
/// handler and cancels a pending emission.
#[derive(Debug)]
pub(crate) struct SignalForwarding {
    /// Control object carrying the properties; weak so dropping the
    /// control does not keep the service's handler alive.
    control: WeakRef<ThemeControl>,
    /// Handler of the control's `notify` connection.
    control_handler: Option<SignalHandlerId>,
    /// Pending debounced emission; removed on disconnect so a signal
    /// cannot fire after the service (and possibly its connection) is
    /// gone.
    pending: Rc<RefCell<Option<SourceId>>>,
}

impl SignalForwarding {
    /// Connects `notify` on the control. All covered properties are
    /// accumulated per settle window and emitted debounced (covers
    /// named-color bursts and D-Bus calls alike).
    pub(crate) fn new(connection: &DBusConnection, control: &ThemeControl) -> Self {
        let changed: Rc<RefCell<HashMap<&'static str, Variant>>> = Rc::new(RefCell::new(HashMap::new()));
        let pending: Rc<RefCell<Option<SourceId>>> = Rc::new(RefCell::new(None));
        let control_ref = control.downgrade();

        let forwarding = ForwardState {
            connection: connection.clone(),
            control: control_ref.clone(),
            pending: pending.clone(),
            changed,
        };
        let control_handler = control.connect_notify_local(None, move |_, pspec| {
            if let Some(property) = StyleProperty::from_pspec_name(pspec.name()) {
                forwarding.mark_changed(property);
            }
        });

        Self {
            control: control_ref,
            control_handler: Some(control_handler),
            pending,
        }
    }

    /// Detaches the notify handler and cancels a pending debounced
    /// emission.
    pub(crate) fn disconnect(&mut self) {
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
        if let (Some(control), Some(handler)) = (self.control.upgrade(), self.control_handler.take()) {
            control.disconnect(handler);
        }
    }
}
