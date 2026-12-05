// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_assets::{
    AppearanceFamily, AssetCatalog, AssignmentTarget, DocumentAssets, handle_assets_wire,
    register_assets_slices,
};
use oblikovati_command_core::CommandCatalog;
use oblikovati_foundation::{BodyKey, DocumentKind, FaceKey, OccurrenceId, RawPackageSections};
use serde_json::json;

#[test]
fn document_assets_resolves_hierarchical_overrides_and_migrates_legacy_gamma() {
    let catalog = AssetCatalog::with_builtins();
    assert!(catalog.material("steel-mild").is_some());
    assert!(catalog.appearance("ceramic-gloss").is_some());
    assert!(catalog.color_scheme("dark").is_some());
    assert!(catalog.materials().count() >= 2);
    assert!(catalog.appearances().count() >= 4);

    let mut assets = DocumentAssets::from_catalog(&catalog);
    let body = BodyKey::parse("body-1").unwrap();
    let face = FaceKey::parse("face-top").unwrap();
    let occ = OccurrenceId::try_new(3).unwrap();

    // Default resolves to active material's default appearance (metal-steel).
    assert_eq!(
        assets.resolve_appearance(None, None, None).unwrap().id,
        "metal-steel"
    );
    assets.assign_material("aluminum-6061").unwrap();
    assert_eq!(
        assets.resolve_appearance(None, None, None).unwrap().id,
        "metal-aluminum"
    );
    assert!(assets.assign_material("unobtainium").is_err());

    // Duplicate ceramic as generic + update appearance.
    let mut custom = assets
        .create_appearance("ceramic-gloss", "custom-blue", "Custom Blue", true)
        .unwrap();
    assert_eq!(custom.family, AppearanceFamily::Generic);
    custom.base_color_rgb = [0.2, 0.4, 0.9];
    assets.update_appearance(custom).unwrap();
    assert!(
        assets
            .create_appearance("ceramic-gloss", "custom-blue", "Dup", false)
            .is_err()
    );

    // Precedence: Occurrence > Face > Body > Document > Material.
    assets
        .assign_appearance(AssignmentTarget::Document, "generic-default")
        .unwrap();
    assert_eq!(
        assets
            .resolve_appearance(None, Some(&body), Some(&face))
            .unwrap()
            .id,
        "generic-default"
    );
    assets
        .assign_appearance(AssignmentTarget::Body(body.clone()), "metal-steel")
        .unwrap();
    assert_eq!(
        assets
            .resolve_appearance(None, Some(&body), Some(&face))
            .unwrap()
            .id,
        "metal-steel"
    );
    assets
        .assign_appearance(AssignmentTarget::Face(face.clone()), "custom-blue")
        .unwrap();
    assert_eq!(
        assets
            .resolve_appearance(None, Some(&body), Some(&face))
            .unwrap()
            .id,
        "custom-blue"
    );
    assets
        .assign_appearance(AssignmentTarget::Occurrence(occ), "ceramic-gloss")
        .unwrap();
    assert_eq!(
        assets
            .resolve_appearance(Some(occ), Some(&body), Some(&face))
            .unwrap()
            .id,
        "ceramic-gloss"
    );
    assert!(assets.clear_appearance(&AssignmentTarget::Occurrence(occ)));
    assert_eq!(
        assets
            .resolve_appearance(Some(occ), Some(&body), Some(&face))
            .unwrap()
            .id,
        "custom-blue"
    );

    // .opd section round-trip + legacy sRGB gamma migration.
    let mut raw = RawPackageSections::new(3, DocumentKind::Part, "Part1");
    assets.encode_section(&mut raw).unwrap();
    let restored = DocumentAssets::decode_section(&raw).unwrap();
    assert_eq!(restored.active_material().unwrap().id, "aluminum-6061");

    let legacy_yaml = raw
        .sections
        .get("assets")
        .unwrap()
        .replace("legacy_srgb_migrated: true", "legacy_srgb_migrated: false");
    raw.sections.insert("assets".into(), legacy_yaml);
    let migrated = DocumentAssets::decode_section(&raw).unwrap();
    let blue = migrated
        .appearances()
        .find(|a| a.id == "custom-blue")
        .unwrap();
    assert!((blue.base_color_rgb[0] - 0.2_f32.powf(2.2)).abs() < 1e-4);
}

#[test]
fn assets_slices_and_wire_dispatch_work_end_to_end() {
    let mut cmd_catalog = CommandCatalog::new();
    register_assets_slices(&mut cmd_catalog).unwrap();
    assert!(cmd_catalog.resolve_word_or_alias("MAT").is_some());
    assert!(cmd_catalog.resolve_word_or_alias("APP").is_some());
    assert_eq!(cmd_catalog.search("appearance").len(), 4);

    let catalog = AssetCatalog::with_builtins();
    let mut assets = DocumentAssets::from_catalog(&catalog);
    let mats = handle_assets_wire(&mut assets, &catalog, "materials.list", &json!({})).unwrap();
    assert!(mats["materials"].as_array().unwrap().len() >= 2);
    let apps = handle_assets_wire(&mut assets, &catalog, "appearances.list", &json!({})).unwrap();
    assert!(apps["appearances"].as_array().unwrap().len() >= 4);
    handle_assets_wire(
        &mut assets,
        &catalog,
        "appearances.create",
        &json!({"baseId": "metal-steel", "id": "brass-1", "name": "Brushed Brass", "asGeneric": false}),
    )
    .unwrap();
    handle_assets_wire(
        &mut assets,
        &catalog,
        "model.assignMaterial",
        &json!({"id": "aluminum-6061"}),
    )
    .unwrap();
    handle_assets_wire(
        &mut assets,
        &catalog,
        "model.assignAppearance",
        &json!({"bodyKey": "body-1", "id": "brass-1"}),
    )
    .unwrap();
    handle_assets_wire(
        &mut assets,
        &catalog,
        "model.assignAppearance",
        &json!({"bodyKey": "body-1", "id": ""}),
    )
    .unwrap();
    handle_assets_wire(
        &mut assets,
        &catalog,
        "colorSchemes.set",
        &json!({"id": "dark"}),
    )
    .unwrap();
    let schemes =
        handle_assets_wire(&mut assets, &catalog, "colorSchemes.list", &json!({})).unwrap();
    assert_eq!(schemes["active"], "dark");
    assert!(
        handle_assets_wire(
            &mut assets,
            &catalog,
            "colorSchemes.set",
            &json!({"id": "neon"})
        )
        .is_err()
    );
    assert!(handle_assets_wire(&mut assets, &catalog, "assets.unknown", &json!({})).is_err());
}
