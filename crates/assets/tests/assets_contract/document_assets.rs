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
fn an_appearance_goes_in_from_a_library_and_out_only_without_a_use() {
    let look = AppearanceAsset::from_info(support::appearance_record(ASSET_BUILTIN)).unwrap();
    let mut assets = DocumentAssets::default();
    assets.add_library_appearance(&look).unwrap();
    let kept = assets.appearances().get("visual").unwrap().info();
    assert_eq!(kept.source, ASSET_DOCUMENT.0);
    let again = assets.add_library_appearance(&look).unwrap_err();
    assert!(again.contains("Visual asset is already"), "{again}");
    let physical = MaterialAsset::from_info(support::material_record(ASSET_PROJECT)).unwrap();
    let mut with_material = assets.clone();
    with_material.embed_material(&physical).unwrap();
    let usage = with_material.appearance_usage("visual");
    assert_eq!(usage.materials, ["Physical asset"]);
    assert!(with_material.remove_appearance("visual").is_err());
    let face = AssignmentReference::new("face", vec![]).unwrap();
    assets
        .assignments
        .set_face_appearance(&face, "visual")
        .unwrap();
    assert_eq!(assets.appearance_usage("visual").faces, 1);
    assert!(assets.remove_appearance("visual").is_err());
    assets.assignments.set_face_appearance(&face, "").unwrap();
    assets.remove_appearance("visual").unwrap();
    assert_eq!(assets.appearances().insertion_order().count(), 0);
    let missing = assets.remove_appearance("visual").unwrap_err();
    assert!(missing.contains("visual"), "{missing}");
}

#[test]
fn a_merge_moves_each_use_of_an_appearance_and_removes_it() {
    let red = AppearanceAsset::from_info(support::appearance_record(ASSET_PROJECT)).unwrap();
    let green = red.duplicate("green", "Green", ASSET_PROJECT).unwrap();
    let physical = MaterialAsset::from_info(support::material_record(ASSET_PROJECT)).unwrap();
    let mut assets = DocumentAssets::default();
    assets.embed_appearance(&red).unwrap();
    assets.embed_appearance(&green).unwrap();
    assets.embed_material(&physical).unwrap();
    let [body, face] = ["body", "face"].map(|it| AssignmentReference::new(it, vec![]).unwrap());
    let given = &mut assets.assignments;
    given.set_body_appearance(&body, "visual").unwrap();
    given.set_face_appearance(&face, "visual").unwrap();
    given.set_part_appearance("visual").unwrap();
    for [keep, other] in [
        ["green", "green"],
        ["missing", "visual"],
        ["green", "missing"],
    ] {
        let refused = assets.merge_appearances(keep, other).unwrap_err();
        assert!(refused.contains("expected"), "{refused}");
    }
    assets.merge_appearances("green", "visual").unwrap();
    assert!(assets.appearances().get("visual").is_none());
    let usage = assets.appearance_usage("green");
    assert!(
        usage.whole && usage.bodies == 1 && usage.faces == 1,
        "{usage:?}"
    );
    assert_eq!(usage.materials, ["Physical asset"]);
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
