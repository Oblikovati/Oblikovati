// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler re-export; canonical home is `oblikovati-assets`.
pub use oblikovati_assets::{
    AppearanceAsset, AppearanceAssignmentTarget, AppearanceBump, AppearanceChecker,
    AppearanceHeightMap, AppearanceMetadata, AppearanceReflectivity, AppearanceTint,
    AppearanceTransparency, AssetAssignments, AssetCollection, AssetIdentity, AssignmentReference,
    BuiltinAssetCatalog, CeramicAppearance, CeramicFinish, CeramicKind, ConcreteAppearance,
    ConcreteFinish, ConcreteSealant, DocumentAssets, GenericAppearanceEffects, MaterialAsset,
    MaterialAssignmentTarget, MaterialMetadata, MaterialType, MetalAppearance, MetalFinish,
    MetalKind, ProjectAssetLibrary, RefractionPreset, ScopedAssets, TextureRepeat,
};
pub const DEFAULT_APPEARANCE_ID: &str = BuiltinAssetCatalog::DEFAULT_APPEARANCE_ID;
