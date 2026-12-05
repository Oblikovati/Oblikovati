// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `AssetCommandSlice`, `AssetCodec`, and `AssetWireService`.

use oblikovati_api::{
    types::{ASSET_DOCUMENT, ASSET_PROJECT, BASE_ENVIRONMENT, GRADIENT_BACKGROUND},
    wire::*,
};
use oblikovati_assets::{
    AppearanceAsset, AppearanceAssignmentTarget, AssetChange, AssetCodec, AssetCommandSlice,
    AssetWireService, BuiltinAssetCatalog, CatalogSource, ColorSchemeRegistry, DocumentAssets,
    MaterialAsset, MaterialAssignmentTarget, ProjectAssetFamily, ProjectAssetLibrary, ScopedAssets,
};
use oblikovati_command_core::{
    CatalogState, CommandCatalog, CommandSlice, CommandToken, KeyboardRouter, PanelValue,
    ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{DocumentKind, FeatureId, ReferenceEnvelope, ReferenceScheme};
use oblikovati_storage::{MemoryDocumentFiles, RawDocumentPackage};
use std::path::Path;

#[test]
fn asset_command_slices_register_and_execute_wire_and_tool_contracts() {
    let mut catalog = CommandCatalog::new();
    let mut router = KeyboardRouter::with_canonical_defaults();
    for slice in AssetCommandSlice::all() {
        catalog.register_slice(&slice).unwrap();
        router.register_slice(&slice).unwrap();
        let grammar = slice.command_bar_grammar().into_option().unwrap();
        assert!(!grammar.primary_word.is_empty());
        let panel = slice.ui_panel_spec().into_option().unwrap();
        assert!(!panel.sections.is_empty());
    }

    // Selection-gated commands disabled until selection exists.
    catalog.set_catalog_state(CatalogState {
        has_active_document: true,
        active_environment: BASE_ENVIRONMENT,
        has_selection: false,
    });
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Tools.MaterialBrowser".into(),
            })
            .is_ok()
    );
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Tools.ClearAppearance".into(),
            })
            .is_err()
    );
    catalog.set_catalog_state(CatalogState {
        has_active_document: true,
        active_environment: BASE_ENVIRONMENT,
        has_selection: true,
    });
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Tools.ClearAppearance".into(),
            })
            .is_ok()
    );

    // Executable WireEndpoints on Material Browser, Appearance Browser, and Adjust Appearance.
    let mat_eps = AssetCommandSlice::material_browser()
        .wire_handler()
        .into_option()
        .unwrap();
    assert!(mat_eps[0].invoke("{}").unwrap().contains("materials"));
    assert!(mat_eps[1].invoke("{}").unwrap().contains("schemes"));

    let app_eps = AssetCommandSlice::appearance_browser()
        .wire_handler()
        .into_option()
        .unwrap();
    assert!(app_eps[0].invoke("{}").unwrap().contains("appearances"));

    let adj_eps = AssetCommandSlice::adjust_appearance()
        .wire_handler()
        .into_option()
        .unwrap();
    assert!(
        adj_eps[0]
            .invoke(r#"{"scope":"part","key":"","appearanceId":"default"}"#)
            .unwrap()
            .contains("\"ok\":true")
    );

    // Headless InteractiveTool Create + Edit modes.
    let mut tool = AssetCommandSlice::adjust_appearance()
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert_eq!(tool.command_id(), "Tools.AdjustAppearance");
    assert!(matches!(
        tool.on_viewport_pick(ToolPick::Entity {
            id: "face:1".into(),
            role: "face".into(),
        }),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_viewport_pick(ToolPick::Point2D([0.0, 0.0])),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("search", PanelValue::Text("steel".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Keyword("Done".into())),
        ToolStepOutcome::Committed { .. }
    ));
    let mut edit_tool = AssetCommandSlice::material_browser()
        .start_tool(ToolLaunchMode::Edit {
            target_id: FeatureId::new(1).unwrap(),
        })
        .into_option()
        .unwrap();
    assert!(matches!(
        edit_tool.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));
}

#[test]
fn asset_codec_round_trips_opd_legacy_pbr_and_project_yaml_libraries() {
    let builtin = AssetCodec::load_builtin_catalog().unwrap();
    assert!(
        builtin
            .appearances()
            .get(BuiltinAssetCatalog::DEFAULT_APPEARANCE_ID)
            .is_some()
    );
    assert!(builtin.materials().ordered().next().is_some());

    // Custom CatalogSource decoding.
    let custom_catalog = AssetCodec::decode_catalog_sources(&[CatalogSource {
        name: "00-default.yaml",
        text: "appearances:\n  - id: default\n    name: Default\n    base: { weight: 1, color: { r: 0.7, g: 0.7, b: 0.7 } }\n    specular: { weight: 1, roughness: 0.3, ior: 1.5 }\n    geometry: { opacity: 1.0 }\nmaterials:\n  - id: custom-steel\n    name: Custom Steel\n    appearance: default\n    density: 7.85\n    mechanical:\n      youngsModulus: 205\n      poissonsRatio: 0.29\n      yieldStrength: 370\n      ultimateTensileStrength: 440\n    thermal:\n      conductivity: 51.9\n      expansionCoeff: 0.000012\n      specificHeat: 486\n    electrical:\n      resistivity: 0.000000159\n      relativePermittivity: 1.0\n",
    }])
    .unwrap();
    assert!(custom_catalog.materials().get("custom-steel").is_some());

    // DocumentAssets `.opd` round-trip over RawDocumentPackage.
    let project = ProjectAssetLibrary::default();
    let first_mat = builtin.materials().ordered().next().unwrap().info().id;
    let assigned = DocumentAssets::default()
        .with_material_assignment(
            &project,
            &builtin,
            &MaterialAssignmentTarget::Part,
            &first_mat,
        )
        .unwrap()
        .with_appearance_assignment(
            &project,
            &builtin,
            &AppearanceAssignmentTarget::Part,
            BuiltinAssetCatalog::DEFAULT_APPEARANCE_ID,
        )
        .unwrap();
    let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    let saved = AssetCodec::with_assets(&pkg, &assigned).unwrap();
    let encoded = saved.encode().unwrap();
    let decoded = RawDocumentPackage::decode(&encoded).unwrap();
    assert_eq!(AssetCodec::restore_assets(&decoded).unwrap(), assigned);

    // Legacy PBR appearance (`albedo` / `metallic` / `roughness` / `opacity`) migration.
    let legacy_pkg = RawDocumentPackage::decode(
        b"schemaVersion: 2\ndocumentType: 1\nmodel:\n  materials:\n    appearances:\n      - id: legacy-paint\n        name: Legacy Paint\n        albedo: \"#804020\"\n        metallic: 0.2\n        roughness: 0.4\n        opacity: 1.0\n",
    )
    .unwrap();
    let migrated = AssetCodec::restore_assets(&legacy_pkg).unwrap();
    assert!(migrated.appearances().get("legacy-paint").is_some());
    // Re-saving rewrites legacy PBR into canonical format and round-trips identically.
    let rewritten = AssetCodec::with_assets(&legacy_pkg, &migrated).unwrap();
    assert_eq!(AssetCodec::restore_assets(&rewritten).unwrap(), migrated);

    // Project YAML library load + atomic persist + external change detection.
    let mut files = MemoryDocumentFiles::default();
    let dir = Path::new("/project-assets");
    let initial = AssetCodec::load_project_asset_library(Some(dir), &mut files).unwrap();
    assert!(initial.materials().ordered().next().is_none());

    let proj_app = AppearanceAsset::from_info(AppearanceInfo {
        id: "proj-blue".into(),
        display_name: "Project Blue".into(),
        source: ASSET_PROJECT.0.into_owned(),
        ..Default::default()
    })
    .unwrap();
    let updated = initial.with_appearance(proj_app).unwrap();
    AssetCodec::persist_project_asset_family(
        dir,
        ProjectAssetFamily::Appearance,
        &initial,
        &updated,
        &mut files,
    )
    .unwrap();
    let reloaded = AssetCodec::load_project_asset_library(Some(dir), &mut files).unwrap();
    assert!(reloaded.appearances().get("proj-blue").is_some());

    // Saving with stale `before` detects the external edit.
    let proj_app2 = AppearanceAsset::from_info(AppearanceInfo {
        id: "proj-green".into(),
        display_name: "Project Green".into(),
        source: ASSET_PROJECT.0.into_owned(),
        ..Default::default()
    })
    .unwrap();
    let stale_after = initial.with_appearance(proj_app2).unwrap();
    assert!(
        AssetCodec::persist_project_asset_family(
            dir,
            ProjectAssetFamily::Appearance,
            &initial,
            &stale_after,
            &mut files,
        )
        .is_err()
    );
}

#[test]
fn asset_wire_service_handles_queries_commands_assignments_and_color_schemes() {
    let builtin = AssetCodec::load_builtin_catalog().unwrap();
    let doc = DocumentAssets::default();
    let proj = ProjectAssetLibrary::default();
    let mats = ScopedAssets {
        document: doc.materials(),
        project: proj.materials(),
        builtin: builtin.materials(),
    };
    let apps = ScopedAssets {
        document: doc.appearances(),
        project: proj.appearances(),
        builtin: builtin.appearances(),
    };

    assert!(AssetWireService::validate_query("invalid.route", b"{}").is_err());
    assert!(AssetWireService::validate_query(METHOD_MATERIALS_LIST, b"{}").is_ok());

    let mats_json = AssetWireService::query(&mats, &apps, METHOD_MATERIALS_LIST, b"{}").unwrap();
    let mats_res: ListMaterialsResult = serde_json::from_slice(&mats_json).unwrap();
    let first_mat_id = mats_res.materials.unwrap()[0].id.clone();

    let single_mat = AssetWireService::query(
        &mats,
        &apps,
        METHOD_MATERIALS_GET,
        format!(r#"{{"id":"{first_mat_id}"}}"#).as_bytes(),
    )
    .unwrap();
    assert!(
        String::from_utf8(single_mat)
            .unwrap()
            .contains(&first_mat_id)
    );

    let apps_json = AssetWireService::query(&mats, &apps, METHOD_APPEARANCES_LIST, b"{}").unwrap();
    assert!(String::from_utf8(apps_json).unwrap().contains("default"));
    let single_app =
        AssetWireService::query(&mats, &apps, METHOD_APPEARANCES_GET, br#"{"id":"default"}"#)
            .unwrap();
    assert!(String::from_utf8(single_app).unwrap().contains("default"));

    // Prepare create material & create appearance commands.
    let mat_change = AssetWireService::prepare_command(
        &mats,
        &apps,
        METHOD_MATERIALS_CREATE,
        format!(r#"{{"baseId":"{first_mat_id}","name":"Shop Alloy"}}"#).as_bytes(),
    )
    .unwrap();
    assert_eq!(mat_change.source(), ASSET_PROJECT);
    assert!(matches!(mat_change, AssetChange::Material(_)));
    assert!(
        String::from_utf8(mat_change.response().unwrap())
            .unwrap()
            .contains("Shop Alloy")
    );

    let app_change = AssetWireService::prepare_command(
        &mats,
        &apps,
        METHOD_APPEARANCES_CREATE,
        br#"{"baseId":"default","name":"Shop Finish"}"#,
    )
    .unwrap();
    assert_eq!(app_change.source(), ASSET_PROJECT);
    assert!(matches!(app_change, AssetChange::Appearance(_)));
    assert!(
        String::from_utf8(app_change.response().unwrap())
            .unwrap()
            .contains("Shop Finish")
    );

    // Prepare assignment (Part + entity topology callback).
    let env_bytes = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 1,
        kind: 0,
        payload: b"body-1",
    }
    .encode_current()
    .unwrap();
    let env_hex: String = env_bytes.iter().map(|b| format!("{b:02x}")).collect();
    let mut verified_body = false;
    let updated_doc = AssetWireService::prepare_assignment(
        &doc,
        &proj,
        &builtin,
        METHOD_MODEL_ASSIGN_MATERIAL,
        format!(r#"{{"materialId":"{first_mat_id}","bodyKey":"{env_hex}"}}"#).as_bytes(),
        |key, is_face| {
            assert!(!is_face);
            assert_eq!(key, env_bytes.as_slice());
            verified_body = true;
            Ok(())
        },
    )
    .unwrap();
    assert!(verified_body);
    assert!(!updated_doc.is_empty());

    let mut verified_face = false;
    AssetWireService::prepare_assignment(
        &doc,
        &proj,
        &builtin,
        METHOD_MODEL_ASSIGN_APPEARANCE,
        format!(r#"{{"scope":"face","key":"{env_hex}","appearanceId":"default"}}"#).as_bytes(),
        |_, is_face| {
            verified_face = is_face;
            Ok(())
        },
    )
    .unwrap();
    assert!(verified_face);

    // Material asset response helper + Document-scoped update.
    let doc_mat = MaterialAsset::from_info(MaterialInfo {
        id: "doc-mat".into(),
        display_name: "Doc Mat".into(),
        source: ASSET_DOCUMENT.0.into_owned(),
        appearance_id: "default".into(),
        density: 7.85,
        ..Default::default()
    })
    .unwrap();
    assert!(
        String::from_utf8(AssetWireService::material_response(&doc_mat).unwrap())
            .unwrap()
            .contains("doc-mat")
    );

    // Color scheme wire methods.
    let mut schemes = ColorSchemeRegistry::default();
    schemes.set_background_type(GRADIENT_BACKGROUND).unwrap();
    let list_bytes =
        AssetWireService::apply_color_scheme(&mut schemes, METHOD_COLOR_SCHEMES_LIST, b"{}")
            .unwrap();
    let list: ColorSchemesResult = serde_json::from_slice(&list_bytes).unwrap();
    let target_name = list.schemes.unwrap()[1].name.clone();
    let active_bytes = AssetWireService::apply_color_scheme(
        &mut schemes,
        METHOD_COLOR_SCHEMES_SET_ACTIVE,
        format!(r#"{{"name":"{target_name}"}}"#).as_bytes(),
    )
    .unwrap();
    let active: ColorSchemeView = serde_json::from_slice(&active_bytes).unwrap();
    assert_eq!(active.name, target_name);
    assert!(active.active);
    let get_bytes =
        AssetWireService::apply_color_scheme(&mut schemes, METHOD_COLOR_SCHEMES_GET_ACTIVE, b"{}")
            .unwrap();
    let got: ColorSchemeView = serde_json::from_slice(&get_bytes).unwrap();
    assert_eq!(got.name, target_name);
}
