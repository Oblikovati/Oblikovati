// SPDX-License-Identifier: GPL-2.0-only
mod identity_paints;
pub(crate) mod identity_sources;
pub(crate) mod raster;
mod svg_roles;
pub(crate) use raster::{IconRoleMasks, rasterize_roles};

mod compose;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod design_catalog_tests;

pub(crate) mod catalog;

mod cache;
pub(crate) mod disk_cache;
pub(crate) use cache::{
    GuiIconCache, GuiRibbonIcons, IconPreparation, IconSize, PreparationKey, shared_composed,
    shared_identity, shared_masks,
};
pub(crate) use catalog::{IconGlyph, document_glyph};

pub(crate) mod action_glyphs;
mod buttons;
pub(crate) use action_glyphs::action_glyph;
pub(crate) use buttons::{FLYOUT_ROW_HEIGHT, show_help_of};
