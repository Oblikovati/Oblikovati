// SPDX-License-Identifier: GPL-2.0-only
mod identity_paints;
mod identity_sources;
mod raster;
mod svg_roles;
pub(crate) use raster::{IconRoleMasks, rasterize_roles};

mod compose;

#[cfg(test)]
#[path = "../../tests/icons/roles.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/icons/design_catalog.rs"]
mod design_catalog;

mod catalog;

mod cache;
mod disk_cache;
pub(crate) use cache::{GuiIconCache, GuiRibbonIcons, IconSize};
pub(crate) use catalog::{IconGlyph, document_glyph};

mod action_glyphs;
mod buttons;
pub(crate) use action_glyphs::action_glyph;
pub(crate) use buttons::FLYOUT_ROW_HEIGHT;
