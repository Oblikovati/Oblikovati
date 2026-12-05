// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for appearance/material editor metadata, multi-target
//! assignment persistence, and asset command preparation.

use oblikovati_api::{
    contract::{Appearance, Material},
    types::{ASSET_DOCUMENT, ASSET_PROJECT},
    wire::{
        AppearanceInfo, METHOD_APPEARANCES_CREATE, METHOD_APPEARANCES_UPDATE,
        METHOD_MATERIALS_CREATE, METHOD_MATERIALS_UPDATE, MaterialInfo,
    },
};
use oblikovati_assets::{
    AppearanceAsset, AppearanceAssignmentTarget, AppearanceBump, AppearanceChecker,
    AppearanceHeightMap, AppearanceMetadata, AppearanceReflectivity, AppearanceTransparency,
    AssetCodec, AssetWireService, AssignmentReference, CeramicAppearance, CeramicFinish,
    CeramicKind, ConcreteAppearance, ConcreteFinish, ConcreteSealant, DocumentAssets,
    GenericAppearanceEffects, MaterialAsset, MaterialMetadata, MaterialType, MetalAppearance,
    MetalFinish, MetalKind, ProjectAssetLibrary, RefractionPreset, ScopedAssets, TextureRepeat,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_storage::RawDocumentPackage;

fn doc_appearance(id: &str, name: &str) -> AppearanceAsset {
    AppearanceAsset::from_info(AppearanceInfo {
        id: id.into(),
        display_name: name.into(),
        source: ASSET_DOCUMENT.0.into_owned(),
        ..Default::default()
    })
    .unwrap()
}

fn doc_material(id: &str, name: &str) -> MaterialAsset {
    MaterialAsset::from_info(MaterialInfo {
        id: id.into(),
        display_name: name.into(),
        source: ASSET_DOCUMENT.0.into_owned(),
        ..Default::default()
    })
    .unwrap()
}

fn sample_height_map(name: &str) -> AppearanceHeightMap {
    AppearanceHeightMap::new(
        name.into(),
        vec![128; AppearanceHeightMap::SIDE * AppearanceHeightMap::SIDE],
    )
    .unwrap()
}

#[test]
fn appearance_and_material_editor_metadata_validate_convert_and_round_trip() {
    let mut doc = DocumentAssets::default();
    doc.embed_appearance(&doc_appearance("ceramic-1", "Tile"))
        .unwrap();
    doc.embed_appearance(&doc_appearance("concrete-1", "Slab"))
        .unwrap();
    doc.embed_appearance(&doc_appearance("metal-1", "Alloy"))
        .unwrap();
    doc.embed_material(&doc_material("mat-1", "Steel 4140"))
        .unwrap();

    // Exercise height-map validation & getters.
    let map = sample_height_map("bump.png");
    assert_eq!(map.name(), "bump.png");
    assert_eq!(map.samples().len(), 1024);
    assert!(AppearanceHeightMap::new("bad/path.png".into(), vec![0; 1024]).is_err());
    assert!(AppearanceHeightMap::new("short.png".into(), vec![0; 8]).is_err());

    // Exercise refraction presets & surface tables.
    for preset in [
        RefractionPreset::Air,
        RefractionPreset::Water,
        RefractionPreset::Alcohol,
        RefractionPreset::Quartz,
        RefractionPreset::Glass,
        RefractionPreset::Diamond,
        RefractionPreset::Custom,
    ] {
        let t = AppearanceTransparency {
            enabled: true,
            refraction: preset,
            custom_index_milli: 1650,
            ..Default::default()
        };
        assert!(t.index_of_refraction() >= 1.0);
    }
    for f in [
        CeramicFinish::Glazed,
        CeramicFinish::Satin,
        CeramicFinish::Matte,
    ] {
        assert!(f.surface()[0] > 0);
    }
    for kind in [
        MetalKind::Aluminum,
        MetalKind::AnodizedAluminum,
        MetalKind::Chrome,
        MetalKind::Copper,
        MetalKind::Brass,
        MetalKind::Bronze,
        MetalKind::StainlessSteel,
        MetalKind::Zinc,
    ] {
        assert!(kind.color()[0] > 0);
    }
    for f in [
        MetalFinish::Polished,
        MetalFinish::SemiPolished,
        MetalFinish::Satin,
        MetalFinish::Brushed,
    ] {
        assert!(f.surface()[0] > 0);
        let _ = f.anisotropy();
    }
    for finish in [
        ConcreteFinish::BroomStraight,
        ConcreteFinish::BroomCurved,
        ConcreteFinish::Smooth,
        ConcreteFinish::Polished,
        ConcreteFinish::Stamped,
    ] {
        for sealant in [
            ConcreteSealant::None,
            ConcreteSealant::Epoxy,
            ConcreteSealant::Acrylic,
        ] {
            let c = ConcreteAppearance {
                finish,
                sealant,
                ..Default::default()
            };
            assert!(c.surface()[1] > 0);
        }
    }

    // Build full Ceramic, Concrete, and Metal metadata + Generic conversion.
    let ceramic_meta = AppearanceMetadata {
        description: "Glazed tile".into(),
        keywords: "ceramic,tile".into(),
        reflectivity: Some(AppearanceReflectivity {
            enabled: true,
            direct: 60,
            oblique: 80,
        }),
        transparency: Some(AppearanceTransparency {
            enabled: false,
            amount: 10,
            translucency: 5,
            refraction: RefractionPreset::Glass,
            custom_index_milli: 1520,
        }),
        checker: Some(AppearanceChecker {
            repeat: [TextureRepeat::Tile, TextureRepeat::Mirror],
            ..Default::default()
        }),
        ceramic: Some(CeramicAppearance {
            kind: CeramicKind::Ceramic,
            finish: CeramicFinish::Satin,
            finish_bumps: AppearanceBump {
                enabled: true,
                amount: 35,
            },
            relief: AppearanceBump {
                enabled: true,
                amount: 20,
            },
            custom_bump: Some(sample_height_map("tile.png")),
            relief_image: Some(sample_height_map("relief.png")),
            ..Default::default()
        }),
        ..Default::default()
    };
    let concrete_meta = AppearanceMetadata {
        concrete: Some(ConcreteAppearance {
            sealant: ConcreteSealant::Epoxy,
            finish: ConcreteFinish::Polished,
            weathering: false,
            stamped_image: Some(sample_height_map("stamp.png")),
            weathering_image: Some(sample_height_map("weather.png")),
            ..Default::default()
        }),
        ..Default::default()
    };
    let metal_meta = AppearanceMetadata {
        metal: Some(MetalAppearance {
            kind: MetalKind::Brass,
            finish: MetalFinish::Brushed,
            relief: AppearanceBump {
                enabled: true,
                amount: 40,
            },
            cutouts: true,
            relief_image: Some(sample_height_map("metal.png")),
            cutout_image: Some(sample_height_map("cutout.png")),
            ..Default::default()
        }),
        ..Default::default()
    };

    // Exercise `into_generic()` conversion for all three surface types.
    let g_ceramic = ceramic_meta.clone().into_generic();
    assert!(
        g_ceramic
            .generic_effects
            .as_ref()
            .unwrap()
            .rough_surface
            .is_some()
    );
    let g_concrete = concrete_meta.clone().into_generic();
    assert!(
        g_concrete
            .generic_effects
            .as_ref()
            .unwrap()
            .concrete_surface
            .is_some()
    );
    let g_metal = metal_meta.clone().into_generic();
    assert!(
        g_metal
            .generic_effects
            .as_ref()
            .unwrap()
            .metal_surface
            .is_some()
    );

    // Store metadata on document + test validation rejections.
    doc.set_appearance_metadata("ceramic-1", ceramic_meta.clone())
        .unwrap();
    doc.set_appearance_metadata("concrete-1", concrete_meta.clone())
        .unwrap();
    doc.set_appearance_metadata("metal-1", metal_meta.clone())
        .unwrap();
    assert!(
        doc.set_appearance_metadata("missing", AppearanceMetadata::default())
            .is_err()
    );
    assert!(
        doc.set_appearance_metadata(
            "ceramic-1",
            AppearanceMetadata {
                reflectivity: Some(AppearanceReflectivity {
                    enabled: true,
                    direct: 101,
                    oblique: 0,
                }),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        doc.set_appearance_metadata(
            "ceramic-1",
            AppearanceMetadata {
                transparency: Some(AppearanceTransparency {
                    enabled: true,
                    amount: 120,
                    ..Default::default()
                }),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        doc.set_appearance_metadata(
            "ceramic-1",
            AppearanceMetadata {
                checker: Some(AppearanceChecker {
                    size_mm: [0, 25],
                    ..Default::default()
                }),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        doc.set_appearance_metadata(
            "ceramic-1",
            AppearanceMetadata {
                ceramic: Some(CeramicAppearance {
                    finish_bumps: AppearanceBump {
                        enabled: true,
                        amount: 150,
                    },
                    ..Default::default()
                }),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        doc.set_appearance_metadata(
            "metal-1",
            AppearanceMetadata {
                metal: Some(MetalAppearance {
                    relief: AppearanceBump {
                        enabled: true,
                        amount: 150,
                    },
                    ..Default::default()
                }),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        doc.set_appearance_metadata(
            "ceramic-1",
            AppearanceMetadata {
                generic_effects: Some(GenericAppearanceEffects {
                    bump: AppearanceBump {
                        enabled: true,
                        amount: 101,
                    },
                    ..Default::default()
                }),
                ..Default::default()
            }
        )
        .is_err()
    );

    let mat_meta = MaterialMetadata {
        material_type: MaterialType::Metal,
        description: "Alloy steel".into(),
        ..Default::default()
    };
    doc.set_material_metadata("mat-1", mat_meta.clone())
        .unwrap();
    assert_eq!(doc.material_metadata("mat-1"), Some(&mat_meta));
    assert_eq!(doc.appearance_metadata("ceramic-1"), Some(&ceramic_meta));
    assert_eq!(doc.appearance_metadata_entries().count(), 3);
    assert_eq!(doc.material_metadata_entries().count(), 1);

    // Round-trip all metadata and multi-target assignments through AssetCodec.
    let builtin = AssetCodec::load_builtin_catalog().unwrap();
    let project = ProjectAssetLibrary::default();
    let body_ref = AssignmentReference::new("body-1", vec![]).unwrap();
    let face_ref = AssignmentReference::new("face-1", vec![]).unwrap();
    let doc = doc
        .with_appearance_assignment(
            &project,
            &builtin,
            &AppearanceAssignmentTarget::Body(body_ref.clone()),
            "ceramic-1",
        )
        .unwrap()
        .with_appearance_assignment(
            &project,
            &builtin,
            &AppearanceAssignmentTarget::Face(face_ref.clone()),
            "concrete-1",
        )
        .unwrap();

    let pkg = RawDocumentPackage::empty(DocumentKind::Part, "PartMeta");
    let saved = AssetCodec::with_assets(&pkg, &doc).unwrap();
    let encoded = saved.encode().unwrap();
    let decoded = RawDocumentPackage::decode(&encoded).unwrap();
    let restored = AssetCodec::restore_assets(&decoded).unwrap();
    assert_eq!(
        restored.appearance_metadata("ceramic-1"),
        Some(&ceramic_meta)
    );
    assert_eq!(
        restored.appearance_metadata("concrete-1"),
        Some(&concrete_meta)
    );
    assert_eq!(restored.appearance_metadata("metal-1"), Some(&metal_meta));
    assert_eq!(restored.material_metadata("mat-1"), Some(&mat_meta));
    assert!(
        restored
            .assignments
            .body_appearances()
            .any(|(r, id)| r == &body_ref && id == "ceramic-1")
    );
    assert!(
        restored
            .assignments
            .face_appearances()
            .any(|(r, id)| r == &face_ref && id == "concrete-1")
    );
}

#[test]
fn asset_wire_prepare_command_covers_create_and_update() {
    let builtin = AssetCodec::load_builtin_catalog().unwrap();
    let doc = DocumentAssets::default();
    let mut project = ProjectAssetLibrary::default();
    let first_mat_id = builtin
        .materials()
        .ordered()
        .next()
        .unwrap()
        .id()
        .to_owned();
    let first_app_id = builtin
        .appearances()
        .ordered()
        .next()
        .unwrap()
        .id()
        .to_owned();

    // Create & update material in project library.
    let mats = ScopedAssets {
        document: doc.materials(),
        project: project.materials(),
        builtin: builtin.materials(),
    };
    let apps = ScopedAssets {
        document: doc.appearances(),
        project: project.appearances(),
        builtin: builtin.appearances(),
    };
    AssetWireService::prepare_command(
        &mats,
        &apps,
        METHOD_MATERIALS_CREATE,
        format!(r#"{{"baseId":{first_mat_id:?},"name":"Shop Brass"}}"#).as_bytes(),
    )
    .unwrap();
    let proj_mat = MaterialAsset::from_info(MaterialInfo {
        id: "shop-brass".into(),
        display_name: "Shop Brass".into(),
        source: ASSET_PROJECT.0.into_owned(),
        ..Default::default()
    })
    .unwrap();
    project = project.with_material(proj_mat).unwrap();
    let mats = ScopedAssets {
        document: doc.materials(),
        project: project.materials(),
        builtin: builtin.materials(),
    };
    let apps = ScopedAssets {
        document: doc.appearances(),
        project: project.appearances(),
        builtin: builtin.appearances(),
    };
    AssetWireService::prepare_command(
        &mats,
        &apps,
        METHOD_MATERIALS_UPDATE,
        br#"{"id":"shop-brass","displayName":"Shop Brass v2","source":"project"}"#,
    )
    .unwrap();

    // Create & update appearance in project library.
    AssetWireService::prepare_command(
        &mats,
        &apps,
        METHOD_APPEARANCES_CREATE,
        format!(r#"{{"baseId":{first_app_id:?},"name":"Shop Red"}}"#).as_bytes(),
    )
    .unwrap();
    let proj_app = AppearanceAsset::from_info(AppearanceInfo {
        id: "shop-red".into(),
        display_name: "Shop Red".into(),
        source: ASSET_PROJECT.0.into_owned(),
        ..Default::default()
    })
    .unwrap();
    project = project.with_appearance(proj_app).unwrap();
    let mats = ScopedAssets {
        document: doc.materials(),
        project: project.materials(),
        builtin: builtin.materials(),
    };
    let apps = ScopedAssets {
        document: doc.appearances(),
        project: project.appearances(),
        builtin: builtin.appearances(),
    };
    AssetWireService::prepare_command(
        &mats,
        &apps,
        METHOD_APPEARANCES_UPDATE,
        br#"{"id":"shop-red","displayName":"Shop Red v2"}"#,
    )
    .unwrap();
}
