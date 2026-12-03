// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LoginManager {
    #[default]
    Auto,
    PlasmaLoginManager,
    Sddm,
    Gdm,
}

impl LoginManager {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::PlasmaLoginManager => "plasma-login-manager",
            Self::Sddm => "sddm",
            Self::Gdm => "gdm",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Auto => "Auto-detect",
            Self::PlasmaLoginManager => "Plasma Login Manager",
            Self::Sddm => "SDDM",
            Self::Gdm => "GNOME Display Manager (GDM)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct SoftLightConfig {
    /// Master switch for the screen-border soft-light feature.
    pub enabled: bool,
    /// Automatically trigger soft-light when ambient light is too low.
    /// Disabled by default to avoid flashbanging the user in dark rooms.
    pub auto_on_low_light: bool,
    /// Target screen brightness percentage during soft-light (20..=100).
    pub brightness_boost_percent: u8,
    /// Width of the white screen border in pixels.
    pub border_width_px: u16,
    /// Show a manual "Soft Light" button on the lock/login screen.
    pub manual_trigger_button: bool,
}

impl Default for SoftLightConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_on_low_light: false,
            brightness_boost_percent: 85,
            border_width_px: 48,
            manual_trigger_button: true,
        }
    }
}

/// Temporarily boosts sysfs backlight brightness and restores it on drop.
pub struct BacklightGuard {
    brightness_path: PathBuf,
    original_brightness: u64,
}

impl BacklightGuard {
    /// Attempts to boost the first available `/sys/class/backlight/*` device
    /// to `target_percent` (clamped 20..=100). Returns `None` if no writable
    /// backlight device is found.
    pub fn boost(target_percent: u8) -> Option<Self> {
        let base = Path::new("/sys/class/backlight");
        let entries = fs::read_dir(base).ok()?;
        let pct = target_percent.clamp(20, 100) as u64;

        for entry in entries.flatten() {
            let dir = entry.path();
            let brightness_path = dir.join("brightness");
            let max_path = dir.join("max_brightness");

            let Ok(orig_str) = fs::read_to_string(&brightness_path) else {
                continue;
            };
            let Ok(max_str) = fs::read_to_string(&max_path) else {
                continue;
            };
            let Ok(original_brightness) = orig_str.trim().parse::<u64>() else {
                continue;
            };
            let Ok(max_brightness) = max_str.trim().parse::<u64>() else {
                continue;
            };
            if max_brightness == 0 {
                continue;
            }

            let target = (max_brightness * pct) / 100;
            if target <= original_brightness {
                return Some(Self {
                    brightness_path,
                    original_brightness,
                });
            }

            if fs::write(&brightness_path, target.to_string()).is_ok() {
                return Some(Self {
                    brightness_path,
                    original_brightness,
                });
            }
        }
        None
    }

    pub fn restore(self) {
        drop(self);
    }
}

impl Drop for BacklightGuard {
    fn drop(&mut self) {
        let _ = fs::write(&self.brightness_path, self.original_brightness.to_string());
    }
}
