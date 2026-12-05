// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for `CommandCatalog`, `FeatureSlice`, and `CommandSlice` wire operations.

use super::mock_tool::{SampleCommandSlice, SampleFeatureSlice};
use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, BUTTON_CONTROL, LARGE_ICON_BUTTON, PART_RIBBON, PLACEMENT_RIBBON,
        SKETCH_ENVIRONMENT,
    },
    wire::{CreateCommandArgs, ExecuteCommandArgs, SearchCommandsArgs, SetCommandStateArgs},
};
use oblikovati_command_core::{
    CommandCatalog, CommandError, FeatureSlice, KeyboardRouter, Surface, validate_command_id,
};

#[test]
fn command_catalog_serves_search_list_create_set_state_execute_and_slices() {
    let mut catalog = CommandCatalog::with_canonical_defaults();
    let mut router = KeyboardRouter::with_canonical_defaults();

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
    catalog.register_feature_slice(&feat).unwrap();
    catalog.register_command_slice(&cmd).unwrap();
    router.register_feature_slice(&feat).unwrap();
    router.register_command_slice(&cmd).unwrap();

    let listed = catalog.list().commands.unwrap();
    assert!(listed.iter().any(|c| c.id == "Sketch.Line"));
    assert!(listed.iter().any(|c| c.id == "Create.Loft"));
    assert!(listed.iter().any(|c| c.id == "View.ZoomAll"));

    let by_alias = catalog
        .search(&SearchCommandsArgs { query: "E".into() })
        .commands
        .unwrap();
    assert_eq!(by_alias[0].id, "Create.Extrude");
    let by_keyword = catalog
        .search(&SearchCommandsArgs {
            query: "sections".into(),
        })
        .commands
        .unwrap();
    assert_eq!(by_keyword[0].id, "Create.Loft");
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
        validate_command_id("badid"),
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
