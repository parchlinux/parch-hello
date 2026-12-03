// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

pub mod camera;

#[cfg(feature = "detection")]
pub mod detect;
#[cfg(feature = "detection")]
pub mod face;
#[cfg(feature = "detection")]
pub mod inference;
pub mod orientation;
