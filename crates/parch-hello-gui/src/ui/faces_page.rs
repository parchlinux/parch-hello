// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

use gtk4::prelude::*;
use libadwaita::prelude::*;

pub fn create_faces_page() -> libadwaita::PreferencesPage {
    let page = libadwaita::PreferencesPage::new();

    let current_user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());

    let profile_group = libadwaita::PreferencesGroup::builder()
        .title("Face Recognition")
        .description("Fast facial unlock shortcut for Parch GNU/Linux")
        .build();

    let user_row = libadwaita::ActionRow::builder()
        .title("Active Account")
        .subtitle(&current_user)
        .build();
    profile_group.add(&user_row);

    let status_row = libadwaita::ActionRow::builder()
        .title("Daemon Status")
        .subtitle("Connects to parch-hellod over system DBus (com.parchlinux.hello)")
        .build();
    let status_badge = gtk4::Label::builder()
        .label("Ready")
        .valign(gtk4::Align::Center)
        .build();
    status_badge.add_css_class("dim-label");
    status_row.add_suffix(&status_badge);
    profile_group.add(&status_row);

    let actions_group = libadwaita::PreferencesGroup::builder()
        .title("Enrollment & Testing")
        .build();

    let enroll_row = libadwaita::ActionRow::builder()
        .title("Enroll Face")
        .subtitle("Capture facial templates using your camera")
        .build();
    let enroll_btn = gtk4::Button::builder()
        .label("Enroll")
        .valign(gtk4::Align::Center)
        .build();
    enroll_btn.add_css_class("suggested-action");
    let status_clone = status_badge.clone();
    enroll_btn.connect_clicked(move |_| {
        status_clone.set_label("Run: parch-hello enroll");
    });
    enroll_row.add_suffix(&enroll_btn);
    enroll_row.set_activatable_widget(Some(&enroll_btn));
    actions_group.add(&enroll_row);

    let test_row = libadwaita::ActionRow::builder()
        .title("Test Recognition")
        .subtitle("Verify your face against enrolled templates")
        .build();
    let test_btn = gtk4::Button::builder()
        .label("Verify")
        .valign(gtk4::Align::Center)
        .build();
    let status_clone2 = status_badge.clone();
    test_btn.connect_clicked(move |_| {
        status_clone2.set_label("Run: parch-hello test");
    });
    test_row.add_suffix(&test_btn);
    test_row.set_activatable_widget(Some(&test_btn));
    actions_group.add(&test_row);

    page.add(&profile_group);
    page.add(&actions_group);
    page
}
