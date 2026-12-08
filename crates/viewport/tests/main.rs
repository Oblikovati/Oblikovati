// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
#[allow(dead_code)]
use oblikovati_viewport::test_gui_fixture as gui_fixture;

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod display_lifetime;
#[cfg(target_os = "linux")]
mod gui_render;
#[cfg(target_os = "linux")]
mod native;
