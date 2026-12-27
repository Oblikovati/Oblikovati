// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati Assets Bounded Context: physical materials, visual appearances, color schemes,
//! embedded catalog, private `.opd` & project YAML codecs, wire service, and asset command slices.

mod assets;
mod codec;
mod package_codec;
mod slice;
mod storage_assets;
mod surface;
mod wire;

pub use assets::{
    AppearanceAsset, AppearanceAssignmentTarget, AppearanceMetadata, AssignmentReference,
    BuiltinAssetCatalog, DocumentAssets, MaterialAsset, MaterialAssignmentTarget, MaterialMetadata,
    MaterialType, ProjectAssetLibrary,
};
pub use codec::AssetCodec;
pub use oblikovati_command_core::ColorSchemeRegistry;
pub use slice::AssetCommandSlice;
pub use surface::{AppearanceDraft, SurfaceDefinition};
pub use wire::{AssetChange, AssetWireService};
