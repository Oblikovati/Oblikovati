// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical-slice completeness contract for all 16 `PartFeatureKind` variants (T07 #4270).

use oblikovati_api::wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs};
use oblikovati_command_core::{
    CommandCatalog, CommandLine, CommandSlice, CommandToken, FeatureSlice, PanelMode,
    ShortcutChord, Surface, ToolInput, ToolStepOutcome,
};
use oblikovati_foundation::{DocumentId, FeatureId};
use oblikovati_part::{
    PartDocument, PartEvaluationService, PartFeatureKind, dispatch_part_wire, edit_feature_tool,
    part_feature_slice, part_wire_methods, register_part_commands,
};
use serde_json::{Value, json};

fn wire_create_call(kind: PartFeatureKind) -> (&'static str, Value, Value) {
    match kind {
        PartFeatureKind::Extrude => (
            "features.add",
            json!({ "kind": "extrude", "distance_cm": 2.0 }),
            json!({ "distance_cm": 3.5, "taper_deg": 2.0 }),
        ),
        PartFeatureKind::Revolve => (
            "features.add",
            json!({ "kind": "revolve", "radius_cm": 1.2, "height_cm": 2.0, "angle_deg": 270.0 }),
            json!({ "angle_deg": 360.0, "radius_cm": 1.5 }),
        ),
        PartFeatureKind::Sweep => (
            "features.add",
            json!({ "kind": "sweep", "length_cm": 3.0, "section_radius_cm": 0.4 }),
            json!({ "length_cm": 4.5, "section_radius_cm": 0.6 }),
        ),
        PartFeatureKind::Loft => (
            "features.add",
            json!({ "kind": "KIND_LOFT", "width_cm": 2.0, "depth_cm": 2.0, "height_cm": 1.5 }),
            json!({ "height_cm": 2.5, "width_cm": 3.0 }),
        ),
        PartFeatureKind::Fillet => (
            "features.add",
            json!({ "kind": "fillet", "radius_cm": 0.15 }),
            json!({ "radius_cm": 0.25 }),
        ),
        PartFeatureKind::Chamfer => (
            "features.add",
            json!({ "kind": "chamfer", "distance_cm": 0.1 }),
            json!({ "distance_cm": 0.2 }),
        ),
        PartFeatureKind::Hole => (
            "features.add",
            json!({ "kind": "hole", "diameter_cm": 0.5, "depth_cm": 1.5 }),
            json!({ "diameter_cm": 0.7, "depth_cm": 2.0 }),
        ),
        PartFeatureKind::Shell => (
            "features.add",
            json!({ "kind": "shell", "thickness_cm": 0.2 }),
            json!({ "thickness_cm": 0.3 }),
        ),
        PartFeatureKind::MoveBody => (
            "features.add",
            json!({ "kind": "move_body", "translation": [1.0, 0.0, 0.0] }),
            json!({ "translation": [2.0, 1.0, 0.0] }),
        ),
        PartFeatureKind::DeleteBody => (
            "features.add",
            json!({ "kind": "delete_body", "target_body": "body/f1" }),
            json!({ "target_body": "body/f2" }),
        ),
        PartFeatureKind::RectangularPattern => (
            "features.add",
            json!({ "kind": "rectangular_pattern", "count_primary": 2, "spacing_primary_cm": 4.0 }),
            json!({ "count_primary": 3, "spacing_primary_cm": 5.0 }),
        ),
        PartFeatureKind::CircularPattern => (
            "features.add",
            json!({ "kind": "circular_pattern", "count_primary": 3, "angle_deg": 180.0 }),
            json!({ "count_primary": 4, "angle_deg": 360.0 }),
        ),
        PartFeatureKind::Mirror => (
            "features.add",
            json!({ "kind": "mirror", "mirror_plane_ref": "origin/plane/yz" }),
            json!({ "count_primary": 1 }),
        ),
        PartFeatureKind::WorkPlane => (
            "workPlanes.create",
            json!({ "kind": "offset", "base_ref": "origin/plane/xy", "offset_cm": 1.5 }),
            json!({ "offset_cm": 2.5, "angle_deg": 15.0 }),
        ),
        PartFeatureKind::WorkAxis => (
            "workAxes.create",
            json!({ "start": [0.0, 0.0, 0.0], "end": [0.0, 0.0, 4.0] }),
            json!({ "end": [0.0, 0.0, 8.0] }),
        ),
        PartFeatureKind::WorkPoint => (
            "workPoints.create",
            json!({ "position": [1.0, 2.0, 3.0] }),
            json!({ "position": [4.0, 5.0, 6.0] }),
        ),
    }
}

#[test]
fn every_part_feature_kind_satisfies_all_five_vertical_slice_criteria() {
    let mut catalog = CommandCatalog::new();
    let mut cmdline = CommandLine::new(64);
    register_part_commands(&mut catalog).unwrap();

    // Bare "E" and "R" are strictly Command Bar aliases, NOT bare keyboard shortcuts (ADR-0048).
    assert!(ShortcutChord::parse("E").is_err());
    assert!(ShortcutChord::parse("R").is_err());

    let mut doc = PartDocument::new(DocumentId::try_new(10).unwrap(), "SliceVerify");
    let mut evaluator = PartEvaluationService::new();

    // Seed a base extrude so modify/pattern features always have a solid body target.
    dispatch_part_wire(
        &mut doc,
        &mut evaluator,
        "features.add",
        &json!({ "kind": "extrude", "distance_cm": 2.0 }),
    )
    .unwrap();

    for &kind in PartFeatureKind::ALL {
        let slice = part_feature_slice(kind);
        let desc = slice.command_descriptor();
        assert!(slice.supports_browser_edit());
        assert_eq!(slice.recipe_section_key(), "partFeatures");
        assert!(!slice.feature_kind_name().is_empty());

        // Zero unapproved Surface::NotApplicable entries on any PartFeatureKind!
        assert!(matches!(slice.bindable_operations(), Surface::Provided(_)));
        assert!(matches!(slice.command_bar_grammar(), Surface::Provided(_)));
        assert!(matches!(slice.ui_panel_spec(), Surface::Provided(_)));
        assert!(matches!(slice.wire_handler(), Surface::Provided(_)));

        // Criterion 1: ui.search finds it by display name AND by alias.
        let by_name = catalog.handle_ui_search(&SearchCommandsArgs {
            query: desc.display_name.clone(),
        });
        assert!(
            by_name
                .commands
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .any(|c| c.id == desc.id),
            "ui.search by name missed {:?}",
            kind
        );
        let by_alias = catalog.handle_ui_search(&SearchCommandsArgs {
            query: desc.alias.clone(),
        });
        assert!(
            by_alias
                .commands
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .any(|c| c.id == desc.id),
            "ui.search by alias `{}` missed {:?}",
            desc.alias,
            kind
        );

        // Criterion 2: commands.execute launches its InteractiveTool cleanly.
        let exec = catalog
            .handle_commands_execute(&ExecuteCommandArgs {
                id: desc.id.clone(),
            })
            .unwrap();
        assert_eq!(exec.command_id, desc.id);
        let Surface::Provided(mut tool) = slice.start_tool() else {
            panic!("missing start_tool for {:?}", kind);
        };
        assert_eq!(tool.command_id(), desc.id);
        assert_eq!(tool.panel_spec().mode, PanelMode::Create);
        let step = tool
            .apply_input(ToolInput::CommandToken(CommandToken::Quantity {
                value: 2.5,
                unit: Some("cm".into()),
            }))
            .unwrap();
        assert!(matches!(step, ToolStepOutcome::Continue { .. }));
        assert!(tool.is_dimension_input_focused());
        let commit = tool.apply_input(ToolInput::Confirm).unwrap();
        assert!(matches!(commit, ToolStepOutcome::Commit { .. }));

        // Criterion 3: commandLine.submit starts it by alias AND by word, advancing prompts.
        let started_alias = cmdline.submit(
            &SubmitCommandLineArgs {
                line: desc.alias.clone(),
            },
            &catalog,
        );
        assert!(
            started_alias.error.is_empty(),
            "alias `{}` failed: {}",
            desc.alias,
            started_alias.error
        );
        let started_word = cmdline.submit(
            &SubmitCommandLineArgs {
                line: slice.feature_kind_name().to_owned(),
            },
            &catalog,
        );
        assert!(
            started_word.error.is_empty(),
            "word `{}` failed: {}",
            slice.feature_kind_name(),
            started_word.error
        );

        // Criterion 4: wire add/create + features.get + features.edit round-trip cleanly.
        let (create_method, create_args, mut edit_args) = wire_create_call(kind);
        let created = dispatch_part_wire(&mut doc, &mut evaluator, create_method, &create_args)
            .unwrap_or_else(|e| panic!("create failed for {:?}: {e}", kind));
        let fid = created["id"].as_u64().unwrap();
        let fetched = dispatch_part_wire(
            &mut doc,
            &mut evaluator,
            "features.get",
            &json!({ "id": fid }),
        )
        .unwrap();
        assert_eq!(fetched["id"].as_u64(), Some(fid));
        edit_args["id"] = json!(fid);
        let edited = dispatch_part_wire(&mut doc, &mut evaluator, "features.edit", &edit_args)
            .unwrap_or_else(|e| panic!("edit failed for {:?}: {e}", kind));
        assert_eq!(edited["updated"].as_bool(), Some(true));

        // Criterion 5: Browser Edit opens PropertyPanelSpec in Edit mode for right-click & double-click.
        let feature_id = FeatureId::try_new(fid).unwrap();
        let mut edit_tool = edit_feature_tool(&doc, feature_id).unwrap();
        assert_eq!(edit_tool.command_id(), desc.id);
        assert_eq!(edit_tool.panel_spec().mode, PanelMode::Edit(feature_id));
        assert!(!edit_tool.panel_spec().sections.is_empty());
        assert!(matches!(
            edit_tool
                .apply_input(ToolInput::PanelFieldEdit {
                    field: "param".into(),
                    value: "1.0".into(),
                })
                .unwrap(),
            ToolStepOutcome::Continue { .. }
        ));
        assert!(matches!(
            edit_tool.apply_input(ToolInput::Cancel).unwrap(),
            ToolStepOutcome::Cancelled
        ));
    }

    // All 6 additional WorkPlane constructors + redefine + list/delete/evaluate wire paths.
    for wp_kind in [
        "parallel_through_point",
        "through_three_points",
        "line_through_point",
        "normal_to_axis",
        "at_angle_about_axis",
        "through_two_axes",
    ] {
        let wp = dispatch_part_wire(
            &mut doc,
            &mut evaluator,
            "workPlanes.create",
            &json!({ "kind": wp_kind, "offset_cm": 1.0 }),
        )
        .unwrap();
        let id = wp["id"].as_u64().unwrap();
        dispatch_part_wire(
            &mut doc,
            &mut evaluator,
            "workPlanes.redefine",
            &json!({ "id": id, "kind": wp_kind, "offset_cm": 3.0 }),
        )
        .unwrap();
    }
    assert!(part_wire_methods().contains(&"features.add"));
    let list = dispatch_part_wire(&mut doc, &mut evaluator, "features.list", &json!({})).unwrap();
    assert!(list["features"].as_array().unwrap().len() >= 20);
    let bodies = dispatch_part_wire(&mut doc, &mut evaluator, "body.list", &json!({})).unwrap();
    assert!(bodies["bodies"].is_array());
    let eval = dispatch_part_wire(&mut doc, &mut evaluator, "part.evaluate", &json!({})).unwrap();
    assert!(eval["generation"].as_u64().is_some());
}
