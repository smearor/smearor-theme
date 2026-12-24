# Quick Start

Create a `ThemeControl`, apply app defaults, let environment overrides
win, and register the D-Bus service:

```rust,no_run
# use gtk4::prelude::*;
use smearor_theme::ThemeControl;
use smearor_theme::ThemeScheme;
use smearor_theme_dbus::EnvironmentOverrides;
use smearor_theme_dbus::StyleService;

fn build_ui(application: &libadwaita::Application) {
    let control = ThemeControl::new();
    // Install the provider eagerly; otherwise the first named-color
    // change installs it on the default display.
    if let Some(display) = gtk4::gdk::Display::default() {
        control.install(&display);
    }

    // App defaults first, environment overrides win.
    control.set_color_scheme(ThemeScheme::Default);
    EnvironmentOverrides::from_env().apply(&control);

    if let Some(service) = StyleService::register_for_application(application, &control) {
        // Keep the service alive for the application's lifetime.
        std::mem::forget(service);
    }
}
```

Then drive it at runtime - see [D-Bus Control](dbus.md):

```sh
gdbus call --session --dest <app-id> --object-path /io/smearor/Style \
    --method io.smearor.Style1.SetColorScheme prefer-dark

gdbus call --session --dest <app-id> --object-path /io/smearor/Style \
    --method io.smearor.Style1.SetNamedColor accent_color "#dc0073"
```

## Properties

`ThemeControl` is a `glib::Object`; every setting is a property that
emits `notify`:

```rust,no_run
control.set_color_scheme(ThemeScheme::PreferDark);
control.set_theme_name(Some("Adwaita-dark".to_string()));
control.set_named_color("window_bg_color", "#202020")?;
control.connect_notify_local(Some("named-colors"), |control, _| {
    println!("overrides: {:?}", control.named_colors());
});
```
