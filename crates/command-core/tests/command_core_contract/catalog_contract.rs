// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `CommandCatalog`, `FeatureSlice`, and `CommandSlice` wire operations.

use super::mock_tool::{SampleCommandSlice, SampleEvalCtx, SampleFeatureSlice, SampleLoftRecipe};
use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, BUTTON_CONTROL, LARGE_ICON_BUTTON, PART_RIBBON, PLACEMENT_RIBBON,
        SKETCH_ENVIRONMENT,
    },
    wire::{CreateCommandArgs, ExecuteCommandArgs, SearchCommandsArgs, SetCommandStateArgs},
};
use oblikovati_command_core::{
    CatalogState, CommandAvailability, CommandCatalog, CommandDescriptor, CommandError,
    CommandSlice, FeatureSlice, KeyboardRouter, MarkingMenus, Surface, ToolLaunchMode,
};
use oblikovati_foundation::{DocumentKind, FeatureId};

#[test]
fn command_catalog_serves_search_list_create_set_state_execute_and_slices() {
    let mut catalog = CommandCatalog::with_canonical_defaults();
    let mut router = KeyboardRouter::with_canonical_defaults();

    // Seeded directly from the full CommandVocabulary (150+ commands).
    let seeded_count = catalog.list().commands.unwrap().len();
    assert!(
        seeded_count >= 150,
        "expected >= 150 CommandVocabulary entries, got {seeded_count}"
    );
    let id = |name: &str| catalog.get(name).map(|command| command.id.as_str());
    assert_eq!(id("Create.Loft"), Some("Create.Loft"));
    // An add-in or a saved setting can have the name from before Loft and Skin became one command.
    assert_eq!(id("Surface.Skin"), Some("Create.Loft"));
    let old = ExecuteCommandArgs {
        id: "Surface.Skin".into(),
    };
    assert!(catalog.execute(&old).is_ok());
    assert!(catalog.resolve_id_or_alias("SURFSKIN").is_some());
    assert!(!MarkingMenus::default().all().is_empty());

    let feat = SampleFeatureSlice;
    let cmd = SampleCommandSlice;
    assert!(feat.command_descriptor().is_provided());
    assert_eq!(
        Surface::<()>::NotApplicable("test-only").not_applicable_reason(),
        Some("test-only")
    );
    assert!(
        Surface::<()>::NotApplicable("test-only")
            .as_option()
            .is_none()
    );
    // Executable FeatureSlice: CommandSlice surfaces (Create + Edit, WireEndpoint, RecipeCodec, evaluate).
    let create_tool = feat
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(create_tool.prompt().contains("first point"));
    let target_id = FeatureId::new(7).unwrap();
    let edit_tool = feat
        .start_tool(ToolLaunchMode::Edit { target_id })
        .into_option()
        .unwrap();
    assert!(edit_tool.prompt().contains("Edit line"));
    let endpoints = feat.wire_handler().into_option().unwrap();
    assert!(endpoints[0].is_stateless());
    assert!(!endpoints[0].is_mutating());
    assert_eq!(endpoints[0].invoke("ping").unwrap(), "loft-ok:ping");
    assert!(!endpoints[1].is_stateless());
    assert!(endpoints[1].is_mutating());
    assert!(endpoints[1].invoke("{}").is_err());
    let codec = feat.codec().into_option().unwrap();
    let recipe = SampleLoftRecipe { sections: 3 };
    let encoded = codec.encode_recipe(&recipe).unwrap();
    assert_eq!(codec.decode_recipe(&encoded).unwrap(), recipe);
    let mut eval_ctx = SampleEvalCtx::default();
    let eval_out = feat
        .evaluate(target_id, &recipe, &mut eval_ctx)
        .into_option()
        .unwrap()
        .unwrap();
    assert_eq!(eval_out, "loft:7:3");
    assert_eq!(eval_ctx.evaluated, vec![target_id]);

    // Unified register_slice accepts both FeatureSlice (via supertrait) and CommandSlice.
    catalog.register_slice(&feat).unwrap();
    catalog.register_slice(&cmd).unwrap();
    router.register_slice(&feat).unwrap();
    router.register_slice(&cmd).unwrap();

    let listed = catalog.list().commands.unwrap();
    assert!(listed.iter().any(|c| c.id == "Sketch.Line"));
    assert!(listed.iter().any(|c| c.id == "Create.CustomLoft"));
    assert!(listed.iter().any(|c| c.id == "View.CustomZoomAll"));

    // Declarative CommandAvailability predicates react to live CatalogState.
    assert!(matches!(
        catalog.execute(&ExecuteCommandArgs {
            id: "Sketch.Line".into(),
        }),
        Err(CommandError::DisabledCommand { .. })
    ));
    assert!(matches!(
        catalog.execute(&ExecuteCommandArgs {
            id: "Create.CustomLoft".into(),
        }),
        Err(CommandError::DisabledCommand { .. })
    ));
    catalog.set_catalog_state(CatalogState {
        has_active_document: true,
        active_environment: SKETCH_ENVIRONMENT,
        has_selection: true,
        ..CatalogState::default()
    });
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Sketch.Line".into(),
            })
            .is_ok()
    );
    assert!(
        catalog
            .execute(&ExecuteCommandArgs {
                id: "Create.CustomLoft".into(),
            })
            .is_ok()
    );
    catalog.set_catalog_state(CatalogState {
        has_active_document: false,
        active_document_kind: None,
        active_environment: BASE_ENVIRONMENT,
        has_selection: false,
    });
    assert!(matches!(
        catalog.execute(&ExecuteCommandArgs {
            id: "Create.Extrude".into(),
        }),
        Err(CommandError::DisabledCommand { .. })
    ));
    catalog.set_catalog_state(CatalogState::default());

    let by_alias = catalog
        .search(&SearchCommandsArgs { query: "E".into() })
        .commands
        .unwrap();
    assert_eq!(by_alias[0].id, "Create.Extrude");
    let by_keyword = catalog
        .search(&SearchCommandsArgs {
            query: "multisections".into(),
        })
        .commands
        .unwrap();
    assert_eq!(by_keyword[0].id, "Create.CustomLoft");
    assert!(
        !catalog
            .search_for_marking_menu(SKETCH_ENVIRONMENT, "line")
            .is_empty()
    );

    let created = catalog
        .create_addin_command(&CreateCommandArgs {
            id: "Addin.ExportBom".into(),
            display_name: "Export BOM".into(),
            ribbon: PART_RIBBON,
            tab: "Tools".into(),
            category: "BOM".into(),
            environment: BASE_ENVIRONMENT,
            alias: "EBOM".into(),
            tooltip: "Export bill of materials".into(),
            tooltip_title: "Export BOM".into(),
            tooltip_expanded: "Writes CSV bill of materials".into(),
            icon: String::new(),
            icon_svg: "<svg viewBox='0 0 24 24'></svg>".into(),
            icon_small_svg: String::new(),
            button_style: LARGE_ICON_BUTTON,
            kind: BUTTON_CONTROL,
            items: None,
            placement: PLACEMENT_RIBBON,
            ribbons: None,
            environment_id: String::new(),
        })
        .unwrap();
    assert_eq!(created.id, "Addin.ExportBom");
    assert!(matches!(
        catalog.create_addin_command(&CreateCommandArgs {
            id: "badid".into(),
            display_name: "Bad".into(),
            ..CreateCommandArgs::default()
        }),
        Err(CommandError::InvalidId { .. })
    ));
    assert!(matches!(
        catalog.create_addin_command(&CreateCommandArgs {
            id: "Addin.TooBig".into(),
            display_name: "Huge".into(),
            ribbon: PART_RIBBON,
            tab: String::new(),
            category: String::new(),
            environment: BASE_ENVIRONMENT,
            alias: String::new(),
            tooltip: String::new(),
            tooltip_title: String::new(),
            tooltip_expanded: String::new(),
            icon: String::new(),
            icon_svg: "x".repeat(70_000),
            icon_small_svg: String::new(),
            button_style: LARGE_ICON_BUTTON,
            kind: BUTTON_CONTROL,
            items: None,
            placement: PLACEMENT_RIBBON,
            ribbons: None,
            environment_id: String::new(),
        }),
        Err(CommandError::OversizedSvg { .. })
    ));

    let exec = catalog
        .execute(&ExecuteCommandArgs {
            id: "Addin.ExportBom".into(),
        })
        .unwrap();
    assert!(exec.is_addin);

    let updated = catalog
        .set_state(&SetCommandStateArgs {
            id: "Addin.ExportBom".into(),
            active: true,
            enabled: Some(Box::new(false)),
            display_name: "Exporting BOM".into(),
        })
        .unwrap();
    assert!(!updated.enabled);
    assert_eq!(updated.display_name, "Exporting BOM");
    assert!(matches!(
        catalog.execute(&ExecuteCommandArgs {
            id: "Addin.ExportBom".into(),
        }),
        Err(CommandError::DisabledCommand { .. })
    ));
    assert!(matches!(
        catalog.execute(&ExecuteCommandArgs {
            id: "Missing.Cmd".into(),
        }),
        Err(CommandError::UnknownCommand { .. })
    ));
}

#[test]
fn smooth_g2_commands_are_searchable_in_canonical_catalog() {
    let catalog = CommandCatalog::with_canonical_defaults();
    let found = catalog.search(&SearchCommandsArgs {
        query: "Smooth (G2)".into(),
    });
    let ids: Vec<String> = found
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert!(ids.iter().any(|id| id == "Sketch.Smooth"), "got {ids:?}");
    assert!(ids.iter().any(|id| id == "Sketch3D.Smooth"), "got {ids:?}");
}

#[test]
fn a_search_with_two_words_finds_the_names_that_have_both() {
    let catalog = CommandCatalog::with_canonical_defaults();
    let query = "X Parallel".into();
    let found = catalog.search(&SearchCommandsArgs { query }).commands;
    let ids: Vec<String> = found.into_iter().flatten().map(|item| item.id).collect();
    assert_eq!(ids[0], "Sketch3D.ParallelX", "{ids:?}");
    assert!(ids.iter().any(|id| id == "Sketch3D.ParallelXZ"), "{ids:?}");
    assert!(!ids.iter().any(|id| id == "Sketch3D.ParallelY"), "{ids:?}");
}

fn catalog_state(has_active_document: bool, kind: Option<DocumentKind>) -> CatalogState {
    CatalogState {
        has_active_document,
        active_document_kind: kind,
        ..CatalogState::default()
    }
}

#[test]
fn requires_part_document_availability_allows_only_active_part() {
    let mut desc = CommandDescriptor::builtin("Sketch3D.TestCmd", "Test 3D");
    desc.availability = CommandAvailability::RequiresPartDocument;
    assert!(!desc.is_enabled_for(&catalog_state(false, None)));
    assert!(!desc.is_enabled_for(&catalog_state(true, Some(DocumentKind::Drawing))));
    assert!(!desc.is_enabled_for(&catalog_state(false, Some(DocumentKind::Part))));
    assert!(desc.is_enabled_for(&CatalogState::default()));
}

#[test]
fn sketch3d_commands_expose_ribbon_tab_panel_and_rank_first_when_active() {
    let mut catalog = CommandCatalog::with_canonical_defaults();
    catalog.set_catalog_state(CatalogState {
        active_environment: oblikovati_api::types::SKETCH3_D_ENVIRONMENT,
        ..CatalogState::default()
    });
    let hits = catalog
        .search(&SearchCommandsArgs {
            query: "Coincident".into(),
        })
        .commands
        .unwrap_or_default();
    assert_eq!(hits[0].id, "Sketch3D.Coincident");
    assert_eq!(hits[0].tab, "3D Sketch");
    assert_eq!(hits[0].category, "Constrain");
    assert!(hits[0].enabled);
    let sketch2d = hits.iter().find(|c| c.id == "Sketch.Coincident").unwrap();
    assert_eq!(sketch2d.tab, "Sketch");
    assert_eq!(sketch2d.category, "Constrain");
    assert!(!sketch2d.enabled);
}
