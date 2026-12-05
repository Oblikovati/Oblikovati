// SPDX-License-Identifier: GPL-2.0-only
use crate::assets_support as support;
use oblikovati_api::types::{ASSET_BUILTIN, ASSET_DOCUMENT, ASSET_PROJECT};
use oblikovati_assets::{AppearanceAsset, AssignmentReference, DocumentAssets, MaterialAsset};

#[test]
fn only_nonbuiltin_definitions_are_embedded_as_independent_document_snapshots() {
    let mut assets = DocumentAssets::default();
    let builtin = MaterialAsset::from_info(support::material_record(ASSET_BUILTIN)).unwrap();
    assert!(!assets.embed_material(&builtin).unwrap());
    let builtin_look =
        AppearanceAsset::from_info(support::appearance_record(ASSET_BUILTIN)).unwrap();
    assert!(!assets.embed_appearance(&builtin_look).unwrap());
    assert!(assets.is_empty());
    let mut project = builtin
        .duplicate("physical", "Project", ASSET_PROJECT)
        .unwrap();
    assets.embed_material(&project).unwrap();
    assets
        .embed_appearance(
            &builtin_look
                .duplicate("visual", "Project look", ASSET_PROJECT)
                .unwrap(),
        )
        .unwrap();
    let mut edit = project.info();
    edit.density = 1.;
    project.edit(edit).unwrap();
    assert_eq!(
        assets.materials().get("physical").unwrap().info().density,
        7.85
    );
    assert_eq!(
        assets.materials().get("physical").unwrap().info().source,
        ASSET_DOCUMENT.0
    );
    assert_eq!(assets.appearances().ordered().count(), 1);
}

#[test]
fn document_asset_assignments_validate_ids_and_body_targets() {
    let mut assets = DocumentAssets::default();
    assert!(assets.assignments.set_part_material("bad\0id").is_err());
    assert!(assets.is_empty());
    assets.assignments.set_part_material("steel").unwrap();
    assert_eq!(assets.assignments.part_material_id(), Some("steel"));
    let body = AssignmentReference::new("body", vec![]).unwrap();
    assets
        .assignments
        .set_body_material(&body, "aluminum")
        .unwrap();
    assert!(!assets.is_empty());
}
