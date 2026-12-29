# The D-Bus Service

`smearor-theme-dbus` serves `io.smearor.Style1` at `/io/smearor/Style`
on an application's bus connection, driving a `StyleBackend`.
`StyleService` owns the registration; dropping it unregisters the object
and detaches signal forwarding.

## Registration

Three entry points, in increasing convenience:

```rust,no_run
// Any backend - the generic path:
let service = StyleService::register_backend(&connection, backend);

// The control path - ThemeControl declares every property:
let service = StyleService::register(&connection, &control);

// The GtkApplication/AdwApplication case - uses the app's own connection:
let service = StyleService::register_for_application(&application, &control);
```

`register_backend` filters the interface XML through
`backend.capabilities()` before registering, so introspection only shows
what the backend honors. The registration closures hold the backend
strongly for the service's lifetime; nothing else has to keep it alive.

## Request flow

```mermaid
sequenceDiagram
    participant Client as D-Bus client
    participant Bus as Session bus
    participant Svc as StyleService
    participant BE as StyleBackend
    participant Gtk as GTK4 / AdwStyleManager

    Client->>Bus: SetNamedColor("accent_color", "#dc0073")
    Bus->>Svc: method_call "SetNamedColor"
    Svc->>Svc: StyleMethod::from_str
    Svc->>BE: apply_named_color(name, color)
    BE->>Gtk: provider reloads, cascade re-resolves
    Svc-->>Client: return ()
    Note over BE,Svc: backend fires watch callback<br/>notify "named-colors"
    Svc->>Svc: settle window (200 ms)
    Svc->>Bus: PropertiesChanged { NamedColors: {...} }
    Bus-->>Client: PropertiesChanged
```

Reads (`Get`, `GetAll`, `Properties.Get`) and writes (`Set*`,
`Properties.Set`) dispatch through the `StyleMethod`/`StyleProperty`
enums onto the backend. Value reads run *live* through the trait -
`BackendSource` keeps a `Weak` handle, so once the service is gone the
forwarding goes silent instead of serving a stale cache.

## Error surface

| Condition | Reply |
|---|---|
| Unknown method name | `org.freedesktop.DBus.Error.UnknownMethod` |
| Wrong signature, write to read-only/undeclared property, rejected named-color pair | `org.freedesktop.DBus.Error.InvalidArgs` |
| Unknown property in a `Properties` call | gio answers on its own - only logged |

## Change forwarding

`SignalForwarding` (from `smearor-commons-daemon`) connects
`StyleBackend::watch` to `PropertiesChanged`: every notify the backend
fires is collected, and after a **200 ms settle window** - rearmed on
each change - one `PropertiesChanged` carrying the latest values is
emitted.

<figure class="diagram">
  <img src="img/dbus-debounce.svg" alt="A burst of backend notifies during a named-color storm collapses into one PropertiesChanged after the 200 ms settle window">
  <figcaption>subscribers see one settled valueset per burst, not every intermediate write</figcaption>
</figure>

The mapping from `PspecName` to contract property goes through
`pspec_name` - only names the interface declares are forwarded; foreign
pspec names are ignored.

## Object lifetime

```mermaid
graph LR
    Reg["register_object()<br/>method_call · property · set_property"]
    Svc["StyleService"]
    Fwd["SignalForwarding<br/>(BackendSource: Weak)"]
    Drop["Drop:<br/>disconnect + unregister_object"]

    Reg --> Svc --> Fwd
    Svc --> Drop
```

The service is `!Send` like the rest of the GTK side - register and drop
on the main context thread.

## Examples

```sh
DEST=<app-id>
OBJ=/io/smearor/Style
IF=io.smearor.Style1

gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetColorScheme prefer-dark

gdbus call --session --dest $DEST --object-path $OBJ \
    --method $IF.SetNamedColor accent_color "#04e762"

gdbus call --session --dest $DEST --object-path $OBJ \
    --method org.freedesktop.DBus.Properties.Set io.smearor.Style1 \
    NamedColors "<{'accent_color': '#dc0073', 'window_bg_color': '#202020'}>"

gdbus call --session --dest $DEST --object-path $OBJ \
    --method org.freedesktop.DBus.Properties.Get io.smearor.Style1 \
    KnownColorNames
```
