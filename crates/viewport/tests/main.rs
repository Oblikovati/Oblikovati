// SPDX-License-Identifier: GPL-2.0-only
#[cfg(target_os = "linux")]
use oblikovati_viewport::{
    GuiAtlas, GuiBatch, GuiFrame, GuiTextureKey, GuiTextureResources, GuiVertex,
};
#[cfg(target_os = "linux")]
#[allow(dead_code)]
mod gui_fixture;

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod display_lifetime;
#[cfg(target_os = "linux")]
mod gui_render;
#[cfg(target_os = "linux")]
mod native;
