// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-assets` Bounded Context: `AssetCatalog`, `DocumentAssets`,
//! physical `Material`, visual `Appearance`, hierarchical overrides, color schemes, and `.opd` codec.

mod catalog;
mod slice;

pub use catalog::{
    Appearance, AppearanceFamily, AssetCatalog, AssignmentTarget, ColorScheme, DocumentAssets,
    Material,
};
pub use slice::{handle_assets_wire, register_assets_slices};
