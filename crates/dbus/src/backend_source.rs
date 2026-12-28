use crate::property::StyleProperty;
use glib::Variant;
use smearor_commons_daemon::glib_forward::ContractSource;
use smearor_theme::StyleBackend;
use std::rc::Rc;
use std::rc::Weak;

/// The `ContractSource` a `SignalForwarding` reads
/// `io.smearor.Style1` values from when the service is driven by a
/// [`StyleBackend`] - live reads through the trait, no cache.
///
/// Holds the backend weakly: once the owning `StyleService` (or the
/// registration closures, which keep their own strong reference) is
/// gone, `variant_of` reports `None` and the forwarding goes silent,
/// like a `WeakRef` whose object dropped.
#[derive(Debug)]
pub(crate) struct BackendSource(Weak<dyn StyleBackend>);

impl BackendSource {
    /// The weak read-end of `backend`.
    pub(crate) fn new(backend: &Rc<dyn StyleBackend>) -> Self {
        Self(Rc::downgrade(backend))
    }
}

impl Clone for BackendSource {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl ContractSource<StyleProperty> for BackendSource {
    fn variant_of(&self, property: &StyleProperty) -> Option<Variant> {
        self.0.upgrade().map(|backend| property.variant(&*backend))
    }
}
