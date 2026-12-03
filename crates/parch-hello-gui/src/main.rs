// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

mod ui;

use libadwaita::prelude::*;
use tracing_subscriber::EnvFilter;

const APP_ID: &str = "com.parchlinux.hello";

fn main() -> gtk4::glib::ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let app = libadwaita::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(|application| {
        let window = ui::build_main_window(application);
        window.present();
    });

    app.run()
}
