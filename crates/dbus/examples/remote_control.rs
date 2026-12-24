//! smearor-theme-dbus remote control demo
//!
//! Minimal libadwaita application serving `io.smearor.Style1` on its D-Bus
//! connection, so the window's theme can be controlled externally the
//! same way the smearor process manager does it:
//!
//! ```sh
//! gdbus call --session --dest io.smearor.theme.dbus_demo \
//!     --object-path /io/smearor/Style \
//!     --method io.smearor.Style1.SetColorScheme prefer-dark
//!
//! gdbus call --session --dest io.smearor.theme.dbus_demo \
//!     --object-path /io/smearor/Style \
//!     --method io.smearor.Style1.SetNamedColor accent_color "#dc0073"
//!
//! gdbus call --session --dest io.smearor.theme.dbus_demo \
//!     --object-path /io/smearor/Style \
//!     --method io.smearor.Style1.ClearNamedColors
//!
//! # Spawn-time configuration injected by the process manager:
//! IO_SMEAROR_STYLE_COLOR_SCHEME=prefer-dark IO_SMEAROR_STYLE_NAMED_COLORS="accent_color=#dc0073;window_bg_color=#202020" \
//!   cargo run -p smearor-theme-dbus --features smearor-theme/adwaita --example remote_control
//! ```

use glib::Propagation;
use gtk4::Button;
use gtk4::Justification;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::gdk::Display;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use smearor_theme::ThemeControl;
use smearor_theme_dbus::EnvironmentOverrides;
use smearor_theme_dbus::StyleService;
use std::cell::RefCell;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.theme.dbus_demo").build();

    application.connect_startup(|_| {
        if let Err(error) = adw::init() {
            eprintln!("warning: failed to initialize libadwaita: {error}");
        }
    });
    application.connect_activate(build_ui);
    application.run()
}

fn build_ui(application: &Application) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title("smearor-theme-dbus - Remote Control Demo")
        .default_width(480)
        .default_height(360)
        .build();

    // The process manager may have injected spawn-time configuration
    // through IO_SMEAROR_STYLE_* variables; absent them, the control
    // starts at the theme's defaults.
    let control = ThemeControl::new();
    if let Some(display) = Display::default() {
        control.install(&display);
    }
    EnvironmentOverrides::from_env().apply(&control);

    let hint_label = Label::builder()
        .label("Recolor me via D-Bus:\ngdbus call --session --dest io.smearor.theme.dbus_demo --object-path /io/smearor/Style --method io.smearor.Style1.SetNamedColor accent_color \"#dc0073\"")
        .justify(Justification::Center)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(24)
        .margin_end(24)
        .build();

    let accent_consumer = Button::builder().label("suggested-action shows @accent_color").build();
    accent_consumer.add_css_class("suggested-action");
    accent_consumer.set_margin_top(24);
    accent_consumer.set_margin_bottom(24);
    accent_consumer.set_margin_start(24);
    accent_consumer.set_margin_end(24);

    let column = gtk4::Box::new(Orientation::Vertical, 12);
    column.append(&hint_label);
    column.append(&accent_consumer);

    // Serve io.smearor.Style1 at /io/smearor/Style; the close-request
    // handler drops the service, which unregisters the D-Bus object.
    let service = StyleService::register_for_application(application, &control);
    if service.is_none() {
        eprintln!("warning: no session bus, running without D-Bus control");
    }
    let service = RefCell::new(service);
    window.connect_close_request(move |_| {
        drop(service.borrow_mut().take());
        Propagation::Proceed
    });

    // Adwaita window layout: header bar on top, demo content below
    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());
    toolbar_view.set_content(Some(&column));
    window.set_content(Some(&toolbar_view));
    window.present();
}
