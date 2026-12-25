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
    AppearanceAsset, AppearanceAssignmentTarget, AppearanceMetadata, AssetCodec, AssetWireService,
    AssignmentReference, DocumentAssets, MaterialAsset, MaterialMetadata, MaterialType,
    ProjectAssetLibrary, SurfaceDefinition,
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

    let tile = |kind: &str| AppearanceMetadata {
        description: format!("{kind} tile"),
        keywords: "tile".into(),
        surface: Some(SurfaceDefinition::new(kind).unwrap()),
    };
    let (ceramic_meta, concrete_meta, metal_meta) =
        (tile("Ceramic"), tile("Concrete"), tile("Metal"));
    for (id, metadata) in [
        ("ceramic-1", &ceramic_meta),
        ("concrete-1", &concrete_meta),
        ("metal-1", &metal_meta),
    ] {
        doc.set_appearance_metadata(id, metadata.clone()).unwrap();
    }
    assert!(
        doc.set_appearance_metadata("missing", tile("Metal"))
            .is_err()
    );
    let with_nul = AppearanceMetadata {
        keywords: "a\0b".into(),
        ..Default::default()
    };
    assert!(doc.set_appearance_metadata("metal-1", with_nul).is_err());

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
    assert_eq!(
        restored
            .resolve_entity_appearance(&project, &builtin, &body_ref, None)
            .unwrap()
            .id(),
        "ceramic-1"
    );
    assert_eq!(
        restored
            .resolve_entity_appearance(&project, &builtin, &body_ref, Some(&face_ref))
            .unwrap()
            .id(),
        "concrete-1"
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
    AssetWireService::prepare_command(
        &doc,
        &project,
        &builtin,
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
    AssetWireService::prepare_command(
        &doc,
        &project,
        &builtin,
        METHOD_MATERIALS_UPDATE,
        br#"{"id":"shop-brass","displayName":"Shop Brass v2","source":"project"}"#,
    )
    .unwrap();

    // Create & update appearance in project library.
    AssetWireService::prepare_command(
        &doc,
        &project,
        &builtin,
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
    AssetWireService::prepare_command(
        &doc,
        &project,
        &builtin,
        METHOD_APPEARANCES_UPDATE,
        br#"{"id":"shop-red","displayName":"Shop Red v2"}"#,
    )
    .unwrap();
}
