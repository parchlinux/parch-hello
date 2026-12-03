// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

use gtk4::prelude::*;
use libadwaita::prelude::*;
use parch_hello_core::soft_light::SoftLightConfig;

pub fn create_soft_light_page() -> libadwaita::PreferencesPage {
    let page = libadwaita::PreferencesPage::new();
    let defaults = SoftLightConfig::default();

    let group = libadwaita::PreferencesGroup::builder()
        .title("Soft-Light Screen Illumination")
        .description("White screen border and temporary backlight boost for dark environments")
        .build();

    let enable_row = libadwaita::SwitchRow::builder()
        .title("Enable Soft-Light")
        .subtitle("Allow screen-border illumination during face unlock")
        .active(defaults.enabled)
        .build();
    group.add(&enable_row);

    let auto_row = libadwaita::SwitchRow::builder()
        .title("Auto-trigger in Low Light")
        .subtitle("Off by default so you are not flashbanged in the dark")
        .active(defaults.auto_on_low_light)
        .build();
    group.add(&auto_row);

    let manual_row = libadwaita::SwitchRow::builder()
        .title("Show Manual Soft-Light Button")
        .subtitle("Display an on-demand Soft-Light toggle on the lock/login screen")
        .active(defaults.manual_trigger_button)
        .build();
    group.add(&manual_row);

    let brightness_adj = gtk4::Adjustment::new(
        defaults.brightness_boost_percent as f64,
        20.0,
        100.0,
        5.0,
        10.0,
        0.0,
    );
    let brightness_row = libadwaita::SpinRow::builder()
        .title("Backlight Boost (%)")
        .subtitle("Temporary brightness level while Soft-Light is active")
        .adjustment(&brightness_adj)
        .build();
    group.add(&brightness_row);

    let border_adj = gtk4::Adjustment::new(
        defaults.border_width_px as f64,
        16.0,
        160.0,
        8.0,
        16.0,
        0.0,
    );
    let border_row = libadwaita::SpinRow::builder()
        .title("White Border Width (px)")
        .subtitle("Thickness of the soft-light ring around the screen edges")
        .adjustment(&border_adj)
        .build();
    group.add(&border_row);

    let preview_row = libadwaita::ActionRow::builder()
        .title("Preview Soft-Light Overlay")
        .subtitle("Displays the white border for 3 seconds")
        .build();
    let preview_btn = gtk4::Button::builder()
        .label("Preview")
        .valign(gtk4::Align::Center)
        .build();
    preview_btn.add_css_class("suggested-action");

    let border_clone = border_row.clone();
    preview_btn.connect_clicked(move |_| {
        launch_preview_overlay(border_clone.value() as i32);
    });
    preview_row.add_suffix(&preview_btn);
    preview_row.set_activatable_widget(Some(&preview_btn));
    group.add(&preview_row);

    page.add(&group);
    page
}

fn launch_preview_overlay(border_px: i32) {
    let win = gtk4::Window::builder()
        .title("Parch Hello Soft-Light")
        .decorated(false)
        .fullscreened(true)
        .build();

    let css = format!(
        "window.parch-soft-light {{ background-color: transparent; border: {}px solid #ffffff; }}",
        border_px.max(8)
    );
    let provider = gtk4::CssProvider::new();
    provider.load_from_data(&css);
    gtk4::style_context_add_provider_for_display(
        &gtk4::prelude::WidgetExt::display(&win),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    win.add_css_class("parch-soft-light");

    let label = gtk4::Label::builder()
        .label("Soft-Light Active (auto-closes in 3s)")
        .halign(gtk4::Align::Center)
        .valign(gtk4::Align::Center)
        .build();
    win.set_child(Some(&label));
    win.present();

    let weak = win.downgrade();
    gtk4::glib::timeout_add_seconds_local_once(3, move || {
        if let Some(w) = weak.upgrade() {
            w.close();
        }
    });
}
