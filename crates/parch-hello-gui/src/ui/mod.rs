// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

mod faces_page;
mod login_page;
mod soft_light_page;

use gtk4::prelude::*;
use libadwaita::prelude::*;

pub fn build_main_window(app: &libadwaita::Application) -> libadwaita::ApplicationWindow {
    let stack = libadwaita::ViewStack::new();
    stack.add_titled_with_icon(
        &faces_page::create_faces_page(),
        Some("faces"),
        "Faces",
        "avatar-default-symbolic",
    );
    stack.add_titled_with_icon(
        &login_page::create_login_page(),
        Some("login"),
        "Login Manager",
        "system-lock-screen-symbolic",
    );
    stack.add_titled_with_icon(
        &soft_light_page::create_soft_light_page(),
        Some("soft-light"),
        "Soft-Light",
        "display-brightness-symbolic",
    );

    let switcher = libadwaita::ViewSwitcher::builder()
        .stack(&stack)
        .policy(libadwaita::ViewSwitcherPolicy::Wide)
        .build();

    let header = libadwaita::HeaderBar::new();
    header.set_title_widget(Some(&switcher));

    let toolbar = libadwaita::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&stack));

    libadwaita::ApplicationWindow::builder()
        .application(app)
        .title("Parch Hello")
        .default_width(640)
        .default_height(560)
        .content(&toolbar)
        .build()
}
