<!-- SPDX-FileCopyrightText: 2026 Parch GNU/Linux -->
<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

# Parch Hello

Facial authentication for **Parch GNU/Linux** — a fast, lightweight shortcut for unlocking your session without typing long passwords, with optional **Soft-Light** screen illumination for low-light environments.

## Features

- **Daemon & PAM integration** (`parch-hellod`, `pam_parch_hello.so`) over system DBus (`com.parchlinux.hello`).
- **Soft-Light Illumination**: Optional white-border screen ring and temporary backlight boost (`BacklightGuard`) for low-light environments, with a manual lock-screen toggle so you are never flashbanged in the dark unless you choose to use it.
- **Display Manager Support**:
  - **Plasma Login Manager** (`integrations/plasma-login-manager`)
  - **SDDM** (`integrations/sddm`)
  - **GNOME Display Manager (GDM)** (`integrations/gnome-shell`)
  - **KScreenLocker** (`integrations/kde`)
- **GTK4 + Libadwaita Settings GUI** (`parch-hello-gui`): Manage enrolled faces, choose your display manager integration, and configure/preview Soft-Light settings.

## Building

```bash
cargo build --release --workspace
```

## License

Licensed under **AGPL-3.0-or-later**. See `LICENSES/` for details.
