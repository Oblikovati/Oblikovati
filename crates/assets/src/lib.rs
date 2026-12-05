// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati Assets Bounded Context: physical materials, visual appearances, color schemes,
//! embedded catalog, private `.opd` & project YAML codecs, wire service, and asset command slices.

mod assets;
mod codec;
mod color_scheme;
mod package_codec;
mod slice;
mod storage_assets;
mod wire;

pub use assets::{
    AppearanceAsset, AppearanceAssignmentTarget, AppearanceBump, AppearanceChecker,
    AppearanceHeightMap, AppearanceMetadata, AppearanceReflectivity, AppearanceTint,
    AppearanceTransparency, AssetAssignments, AssetCollection, AssetIdentity, AssignmentReference,
    BuiltinAssetCatalog, CeramicAppearance, CeramicFinish, CeramicKind, ConcreteAppearance,
    ConcreteFinish, ConcreteSealant, DocumentAssets, GenericAppearanceEffects, MaterialAsset,
    MaterialAssignmentTarget, MaterialMetadata, MaterialType, MetalAppearance, MetalFinish,
    MetalKind, ProjectAssetLibrary, RefractionPreset, ScopedAssets, TextureRepeat,
};
pub use codec::AssetCodec;
pub use color_scheme::ColorSchemeRegistry;
pub use slice::AssetCommandSlice;
pub use storage_assets::{CatalogSource, ProjectAssetFamily};
pub use wire::{AssetChange, AssetWireService};
