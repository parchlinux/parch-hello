// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "linux" {
        println!("cargo:rustc-link-arg-bin=parch-hellod=-Wl,--exclude-libs,ALL");
    }
}
