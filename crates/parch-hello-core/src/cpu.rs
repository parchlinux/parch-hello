// SPDX-FileCopyrightText: 2026 Parch GNU/Linux
// SPDX-License-Identifier: AGPL-3.0-or-later

pub const EXIT_UNSUPPORTED_CPU: u8 = 78;

pub const UNSUPPORTED_CPU_MESSAGE: &str =
    "This CPU lacks AVX2 support required by parch-hellod inference.";

pub const UNSUPPORTED_CPU_FIX: &str =
    "Run parch-hellod on an x86_64 processor with AVX2 instructions enabled.";

/// Returns `true` when the host CPU supports the vector instructions
/// needed by the recognition runtime.
pub fn supports_inference() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        true
    }
}
