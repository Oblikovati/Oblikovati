// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler re-export; canonical home is `oblikovati-assets`.
pub use oblikovati_assets::{
    AppearanceAsset, AppearanceAssignmentTarget, AppearanceChecker, AppearanceHeightMap,
    AppearanceMetadata, AssignmentReference, BuiltinAssetCatalog, CeramicAppearance, CeramicFinish,
    CeramicKind, ConcreteAppearance, ConcreteFinish, ConcreteSealant, DocumentAssets,
    GenericAppearanceEffects, MaterialAsset, MaterialAssignmentTarget, MaterialMetadata,
    MaterialType, MetalAppearance, MetalFinish, MetalKind, ProjectAssetLibrary, RefractionPreset,
    TextureRepeat,
};

pub const DEFAULT_APPEARANCE_ID: &str = BuiltinAssetCatalog::DEFAULT_APPEARANCE_ID;
