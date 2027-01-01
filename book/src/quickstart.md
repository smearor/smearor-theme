# Quick Start

This page wires `smearor-theme` into a GTK4 application: one control
object with two stacked CSS providers above `USER` (stylesheet at
`USER + 1`, named-color overrides at `USER + 2`), one service serving
the D-Bus contract.

## Add the crates

```toml
[dependencies]
smearor-theme       = "0.2"
smearor-theme-dbus  = "0.2"
smearor-theme-model = "0.2"
```

## Create the control

Create a `ThemeControl`, apply app defaults, let environment overrides
win, and register the D-Bus service:

```rust,no_run
# use gtk4::prelude::*;
use smearor_theme::ThemeControl;
use smearor_theme_dbus::EnvironmentOverrides;
use smearor_theme_dbus::StyleService;
use smearor_theme_model::ColorScheme;

fn build_ui(application: &libadwaita::Application) {
    let control = ThemeControl::new();
    // Install the provider eagerly; otherwise the first named-color
    // change installs it on the default display.
    if let Some(display) = gtk4::gdk::Display::default() {
        control.install(&display);
    }

    // App defaults first, environment overrides win.
    control.set_color_scheme(ColorScheme::Default);
    EnvironmentOverrides::from_env().apply(&control);

    if let Some(service) = StyleService::register_for_application(application, &control) {
        // Keep the service alive for the application's lifetime.
        std::mem::forget(service);
    }
}
```

Then drive it at runtime - see [The D-Bus Service](service.md):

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
control.set_color_scheme(ColorScheme::PreferDark);
control.set_theme_name(Some("Adwaita-dark".to_string()));
control.set_named_color("window_bg_color", "#202020")?;
control.connect_notify_local(Some("named-colors"), |control, _| {
    println!("overrides: {:?}", control.named_colors());
});
```
