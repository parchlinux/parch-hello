// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

use gtk4::prelude::*;
use libadwaita::prelude::*;
use parch_hello_core::soft_light::LoginManager;

pub fn create_login_page() -> libadwaita::PreferencesPage {
    let page = libadwaita::PreferencesPage::new();

    let dm_group = libadwaita::PreferencesGroup::builder()
        .title("Display & Lock Screen Integration")
        .description("Select which login manager Parch Hello should integrate with")
        .build();

    let options = gtk4::StringList::new(&[
        LoginManager::Auto.display_name(),
        LoginManager::PlasmaLoginManager.display_name(),
        LoginManager::Sddm.display_name(),
        LoginManager::Gdm.display_name(),
    ]);

    let dm_selector = libadwaita::ComboRow::builder()
        .title("Active Login Manager")
        .subtitle("Plasma Login Manager, SDDM, or GNOME Display Manager")
        .model(&options)
        .selected(0)
        .build();
    dm_group.add(&dm_selector);

    let targets_group = libadwaita::PreferencesGroup::builder()
        .title("Supported Targets")
        .build();

    for (title, subtitle) in [
        (
            "Plasma Login Manager",
            "PAM profile + QML Soft-Light overlay (integrations/plasma-login-manager)",
        ),
        (
            "SDDM",
            "PAM profile + QML Soft-Light overlay (integrations/sddm)",
        ),
        (
            "GNOME Display Manager (GDM)",
            "GNOME Shell lock screen extension (integrations/gnome-shell)",
        ),
    ] {
        let row = libadwaita::ActionRow::builder()
            .title(title)
            .subtitle(subtitle)
            .build();
        targets_group.add(&row);
    }

    page.add(&dm_group);
    page.add(&targets_group);
    page
}
