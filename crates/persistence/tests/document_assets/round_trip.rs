// SPDX-License-Identifier: GPL-2.0-only
use super::fixture::*;
use oblikovati_api::{
    contract::{Appearance, Material},
    types::ASSET_DOCUMENT,
};
use oblikovati_model::assets::ProjectAssetLibrary;
use oblikovati_persistence::{assets::load_builtin_catalog, package::DocumentPackage};
#[test]
fn owned_definition_groups_and_assignment_intent_survive_without_the_project() {
    let assets = owned_assets();
    let saved = empty_package().with_assets(&assets).unwrap();
    let restored = DocumentPackage::decode(&saved.encode().unwrap())
        .unwrap()
        .restore_assets()
        .unwrap();
    assert_eq!(restored, assets);
    assert_eq!(
        restored.materials().get("custom-steel").unwrap().source(),
        ASSET_DOCUMENT
    );
    assert_eq!(
        restored.appearances().get("custom-look").unwrap().source(),
        ASSET_DOCUMENT
    );
    let empty_project = ProjectAssetLibrary::default();
    let catalog = load_builtin_catalog().unwrap();
    assert_eq!(
        restored
            .resolve_entity_appearance(&empty_project, &catalog, &target("body", ""), None)
            .unwrap()
            .id(),
        "custom-look"
    );
}
#[test]
fn each_assignment_family_and_occurrence_path_round_trips_deterministically() {
    let mut assets = owned_assets();
    let left = target("body", "left");
    let right = target("body", "right");
    assets
        .assignments
        .set_body_material(&left, "custom-steel")
        .unwrap();
    assets
        .assignments
        .set_body_appearance(&right, "custom-look")
        .unwrap();
    assets
        .assignments
        .set_face_appearance(&target("face", "left"), "custom-look")
        .unwrap();
    let saved = empty_package().with_assets(&assets).unwrap();
    assert_eq!(saved.manifest().schema_version, 3);
    let restored = DocumentPackage::decode(&saved.encode().unwrap())
        .unwrap()
        .restore_assets()
        .unwrap();
    assert_eq!(restored, assets);
    assert_eq!(
        restored.assignments.effective_material_id(&right),
        Some("custom-steel")
    );
    assert_eq!(
        saved.encode().unwrap(),
        empty_package()
            .with_assets(&assets)
            .unwrap()
            .encode()
            .unwrap()
    );
}
#[test]
fn legacy_flat_part_references_restore_without_an_occurrence_path() {
    let package = package_with_model(
        "  materials:\n    assignments:\n      partMaterial: steel\n      bodyMaterial: {bodykey: aluminum-6061}\n      bodyAppearance: {bodykey: oak}\n      faceAppearance: {facekey: abs-black}",
    );
    let restored = package.restore_assets().unwrap();
    assert_eq!(
        restored
            .assignments
            .effective_material_id(&target("bodykey", "")),
        Some("aluminum-6061")
    );
    assert_eq!(
        restored
            .assignments
            .face_appearances()
            .next()
            .unwrap()
            .0
            .occurrence_path()
            .len(),
        0
    );
    assert_eq!(package.with_assets(&restored).unwrap(), package);
}
#[test]
fn absence_null_and_cleared_assets_do_not_create_an_authored_section() {
    let original = empty_package();
    assert!(original.restore_assets().unwrap().is_empty());
    assert_eq!(original.with_assets(&Default::default()).unwrap(), original);
    let null =
        package_with_model("  materials: {materials: null, appearances: null, assignments: null}");
    assert!(null.restore_assets().unwrap().is_empty());
    let cleared = original
        .with_assets(&owned_assets())
        .unwrap()
        .with_assets(&Default::default())
        .unwrap();
    assert!(raw_package(&cleared)["model"].get("materials").is_none());
    let nullable =
        package_with_model("  materials: {assignments: {partMaterial: null, bodyMaterial: null}}");
    assert!(nullable.restore_assets().unwrap().is_empty());
}

#[test]
fn document_appearance_information_round_trips_and_clears() {
    use oblikovati_model::assets::AppearanceMetadata;

    let mut assets = owned_assets();
    let appearance = "custom-look";
    let mut effects = oblikovati_model::assets::GenericAppearanceEffects {
        cutouts_enabled: true,
        ..Default::default()
    };
    effects.bump.enabled = true;
    effects.bump.amount = 42;
    effects.tint.enabled = true;
    effects.tint.color = [32, 128, 192];
    let mut information = AppearanceMetadata {
        description: "Metallic finish\nFinish per drawing".into(),
        keywords: "metal, finition".into(),
        ceramic: None,
        concrete: None,
        metal: None,
        checker: Some(oblikovati_model::assets::AppearanceChecker {
            size_mm: [18, 32],
            rotation_degrees: 45,
            repeat: [
                oblikovati_model::assets::TextureRepeat::Mirror,
                oblikovati_model::assets::TextureRepeat::Clamp,
            ],
            ..Default::default()
        }),
        generic_effects: Some(effects),
        transparency: Some(Default::default()),
        reflectivity: Some(Default::default()),
    };
    let transparency = information.transparency.as_mut().unwrap();
    transparency.enabled = true;
    transparency.amount = 40;
    transparency.translucency = 25;
    transparency.refraction = oblikovati_model::assets::RefractionPreset::Custom;
    transparency.custom_index_milli = 1800;
    let reflectivity = information.reflectivity.as_mut().unwrap();
    reflectivity.enabled = false;
    reflectivity.direct = 28;
    reflectivity.oblique = 72;
    assets
        .set_appearance_metadata(appearance, information.clone())
        .unwrap();
    let saved = empty_package().with_assets(&assets).unwrap();
    let mut restored = DocumentPackage::decode(&saved.encode().unwrap())
        .unwrap()
        .restore_assets()
        .unwrap();
    assert_eq!(restored.appearance_metadata(appearance), Some(&information));
    restored
        .set_appearance_metadata(appearance, AppearanceMetadata::default())
        .unwrap();
    let cleared = saved.with_assets(&restored).unwrap();
    assert_eq!(cleared.restore_assets().unwrap(), owned_assets());
    assert!(
        raw_package(&cleared)["model"]["materials"]
            .get("appearanceMetadata")
            .is_none()
    );
}

#[test]
fn document_material_metadata_round_trips_and_omits_default_entries() {
    use oblikovati_model::assets::{MaterialMetadata, MaterialType};
    let mut assets = owned_assets();
    let material = "custom-steel";
    let metadata = MaterialMetadata {
        description: "Structural carbon steel".into(),
        material_type: MaterialType::Metal,
        comments: "Fixture comment".into(),
        keywords: "steel, structural".into(),
        manufacturer: "Acme Steel".into(),
        model: "A36".into(),
        cost: "4.50".into(),
        url: "https://example.invalid/a36".into(),
        keynote: "05-12-00".into(),
        mark: "M1".into(),
        shear_modulus: 79.3,
        damping_coefficient: 0.02,
        thermally_treated: true,
        thermal_conductivity_xyz: [50.0, 48.0, 46.0],
    };
    assets
        .set_material_metadata(material, metadata.clone())
        .unwrap();
    let saved = empty_package().with_assets(&assets).unwrap();
    let mut restored = DocumentPackage::decode(&saved.encode().unwrap())
        .unwrap()
        .restore_assets()
        .unwrap();
    assert_eq!(restored.material_metadata(material), Some(&metadata));
    restored
        .set_material_metadata(material, MaterialMetadata::default())
        .unwrap();
    let cleared = saved.with_assets(&restored).unwrap();
    assert_eq!(cleared.restore_assets().unwrap(), owned_assets());
    assert!(
        raw_package(&cleared)["model"]["materials"]
            .get("materialMetadata")
            .is_none()
    );
}
