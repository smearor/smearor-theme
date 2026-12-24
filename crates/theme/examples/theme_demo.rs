//! smearor-theme interactive demo
//!
//! An adwaita window driven by a `ThemeControl`: the dropdown exercises
//! `color-scheme`, the brand palette swatches `set_named_color`/`unset_named_color`
//! on the accent colors - the overrides re-resolve every `var(--accent-*)`
//! consumer (the colored button, the switches) live, without restarting
//! the app.
//!
//! `accent_bg_color` is the override target: it paints `suggested-action`
//! backgrounds and checked switches, and libadwaita computes it in C from
//! the accent preset - overriding only `accent_color` would leave it alone.
//!
//! Build with the `adwaita` feature to route `color-scheme` through
//! `AdwStyleManager`:
//!
//! ```sh
//! cargo run -p smearor-theme --features adwaita --example theme_demo
//! ```

use gtk4::Align;
use gtk4::Box;
use gtk4::Button;
use gtk4::DropDown;
use gtk4::Expression;
use gtk4::FlowBox;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::SelectionMode;
use gtk4::StringList;
use gtk4::Switch;
use gtk4::ToggleButton;
use gtk4::gdk::Display;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_color::PaletteDefinition;
use smearor_commons_color::SMEAROR;
use smearor_theme::ThemeControl;
use smearor_theme_model::ColorScheme;
use std::str::FromStr;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.theme.demo").build();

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
        .title("smearor-theme - Theme Demo")
        .default_width(420)
        .default_height(280)
        .build();

    let control = ThemeControl::new();
    if let Some(display) = Display::default() {
        control.install(&display);
    }

    let column = Box::new(Orientation::Vertical, 12);
    column.set_margin_top(24);
    column.set_margin_bottom(24);
    column.set_margin_start(24);
    column.set_margin_end(24);

    // Color scheme: the control's `color-scheme` property, pushed to
    // AdwStyleManager (adwaita feature) or gtk-interface-color-scheme.
    // `prefer-*` yields to the system preference - on a dark system only
    // `force-light` visibly flips the window; `prefer-light` stays dark.
    let scheme_label = Label::builder().label("Color scheme").halign(Align::Start).build();
    column.append(&scheme_label);
    let schemes: Vec<ColorScheme> = [
        ColorScheme::Default,
        ColorScheme::PreferLight,
        ColorScheme::PreferDark,
        ColorScheme::ForceLight,
        ColorScheme::ForceDark,
    ]
    .to_vec();
    let scheme_names: Vec<String> = schemes.iter().map(ToString::to_string).collect();
    let model = StringList::new(&scheme_names.iter().map(String::as_str).collect::<Vec<_>>());
    let dropdown = DropDown::new(Some(model), Expression::NONE);
    {
        let control = control.clone();
        dropdown.connect_selected_notify(move |dropdown| {
            if let Some(scheme) = schemes.get(dropdown.selected() as usize) {
                control.set_color_scheme(*scheme);
            }
        });
    }
    column.append(&dropdown);
    let scheme_hint = Label::builder()
        .label("'prefer-*' follows a set system preference - only 'force-*' overrides it")
        .halign(Align::Start)
        .build();
    scheme_hint.add_css_class("dim-label");
    column.append(&scheme_hint);

    // Named-color override: grouped toggles act like radio buttons over
    // the Smearor brand palette. "Theme" drops the overrides again.
    let accent_label = Label::builder().label("Accent color (named-color overrides)").halign(Align::Start).build();
    column.append(&accent_label);
    let swatches = FlowBox::new();
    swatches.set_row_spacing(6);
    swatches.set_column_spacing(6);
    swatches.set_max_children_per_line(3);
    swatches.set_selection_mode(SelectionMode::None);
    let names: Vec<(String, Option<String>)> = std::iter::once(("Theme".to_string(), None))
        .chain(
            SMEAROR
                .iter()
                .map(|(slot, color)| (brand_label(slot.name()), Some(Color::<f64>::from(*color).to_string()))),
        )
        .collect();
    let mut group_leader: Option<ToggleButton> = None;
    for (name, color) in names {
        let button = ToggleButton::with_label(&name);
        match &group_leader {
            Some(leader) => button.set_group(Some(leader)),
            None => {
                button.set_active(true);
                group_leader = Some(button.clone());
            }
        }
        let control = control.clone();
        button.connect_toggled(move |button| {
            if !button.is_active() {
                return;
            }
            match &color {
                Some(color) => apply_accent(&control, color),
                None => {
                    for name in ["accent_color", "accent_bg_color", "accent_fg_color"] {
                        control.unset_named_color(name);
                    }
                }
            }
        });
        swatches.insert(&button, -1);
    }
    column.append(&swatches);

    // Widgets referencing @accent_color re-resolve live once an override
    // lands - the suggest-action button shows it immediately.
    let hint = Button::builder().label("Accent-colored consumer").margin_top(12).build();
    hint.add_css_class("suggested-action");
    column.append(&hint);

    let row = Box::new(Orientation::Horizontal, 12);
    row.append(&Label::new(Some("Switches ride along:")));
    row.append(&Switch::builder().active(true).build());
    column.append(&row);

    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());
    toolbar_view.set_content(Some(&column));
    window.set_content(Some(&toolbar_view));
    window.present();
}

/// Applies `color` as the accent overrides: `accent_color` for the
/// `var(--accent-color)` consumers, `accent_bg_color` for
/// `suggested-action`/checked-switch backgrounds and a contrast-aware
/// `accent_fg_color` for the text drawn on top.
fn apply_accent(control: &ThemeControl, color: &str) {
    let parsed = Color::<f64>::from_str(color);
    let foreground = parsed
        .map(|color| if color.luminance_709().as_f64() > 0.5 { "black" } else { "white" })
        .unwrap_or("white");
    for (name, value) in [("accent_color", color), ("accent_bg_color", color), ("accent_fg_color", foreground)] {
        if let Err(error) = control.set_named_color(name, value) {
            eprintln!("warning: rejected {name} override: {error}");
        }
    }
}

/// `"selective-yellow"` -> `"Selective Yellow"` for the toggle labels.
fn brand_label(name: &str) -> String {
    name.split('-')
        .map(|word| match word.chars().next() {
            Some(first) => first.to_uppercase().chain(word.chars().skip(1)).collect(),
            None => String::new(),
        })
        .collect::<Vec<String>>()
        .join(" ")
}
