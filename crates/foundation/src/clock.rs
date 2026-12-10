// SPDX-License-Identifier: GPL-2.0-only
//! Portable monotonic `Instant` and wall-clock `SystemTime` across native OSes and `wasm32`.

/// Monotonic instant backed by `std::time::Instant` on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub type Instant = std::time::Instant;

/// Monotonic instant backed by `performance.now()` (`web_time::Instant`) on `wasm32`.
#[cfg(target_arch = "wasm32")]
pub type Instant = web_time::Instant;

/// Return current wall-clock time as `std::time::SystemTime` without panicking on `wasm32`.
/// Example: `let now = oblikovati_foundation::system_time_now();`.
#[cfg(not(target_arch = "wasm32"))]
pub fn system_time_now() -> std::time::SystemTime {
    std::time::SystemTime::now()
}

/// Return current wall-clock time as `std::time::SystemTime` via `web_time` on `wasm32`.
/// Example: `let now = oblikovati_foundation::system_time_now();`.
#[cfg(target_arch = "wasm32")]
pub fn system_time_now() -> std::time::SystemTime {
    let since_epoch = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .unwrap_or_default();
    std::time::UNIX_EPOCH + since_epoch
}
