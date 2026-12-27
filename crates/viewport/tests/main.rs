// SPDX-License-Identifier: GPL-2.0-only
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[allow(dead_code)]
#[path = "common/gui_fixture.rs"]
mod gui_fixture;

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod display_lifetime;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod gui_render;
#[cfg(target_os = "linux")]
mod native;
