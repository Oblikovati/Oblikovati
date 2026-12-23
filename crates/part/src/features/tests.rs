// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for exhaustive `PartFeatureKind` / `PartFeatureSlice`, multi-selector
//! `PartInteractiveTool`, signed vs positive values, recipe codec, keyboard routing,
//! and real evaluated datum geometry & health responses.

use super::{PartFeatureKind, PartFeatureSlice};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_axis::WorkAxisLine,
        work_geometry::DatumLength,
        work_plane::{WorkPlaneDistance, WorkPlaneReference},
    },
};
use oblikovati_api::{
    types::{
        BASE_ENVIRONMENT, WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS, WORK_PLANE_OFFSET,
        WORK_POINT_ON_POINT, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_XY_PLANE,
    },
    wire::{
        CreateWorkAxisArgs, CreateWorkPlaneArgs, CreateWorkPointArgs, ListWorkAxesResult,
        ListWorkPlanesResult, ListWorkPointsResult, METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST,
        METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE,
        METHOD_WORK_POINTS_CREATE, METHOD_WORK_POINTS_LIST, RedefineWorkPlaneArgs, ScalarEdit,
    },
};
use oblikovati_command_core::{
    CommandSlice, CommandToken, FeatureSlice, KeyInputEvent, KeyModifiers, KeyboardRouter,
    PanelValue, PhysicalKey, RouteDecision, RouterContext, ShortcutChord, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
use oblikovati_foundation::{Dimension, DocumentId, FeatureId, Quantity, Severity};
use oblikovati_sketch::WorkPlaneOrigin;
use std::collections::BTreeSet;

fn test_doc() -> PartDocument {
    PartDocument::new(DocumentId::new(901).unwrap(), "SliceUnitPart")
}

#[test]
fn all_60_kinds_have_unique_ids_aliases_and_zero_not_applicable_surfaces() {
    assert_eq!(PartFeatureKind::ALL.len(), 60);
    let mut ids = BTreeSet::new();
    let mut aliases = BTreeSet::new();
    let mut words = BTreeSet::new();
    for &kind in PartFeatureKind::ALL {
        let slice = PartFeatureSlice::new(kind);
        assert_eq!(slice.kind(), kind);
        let desc = slice
            .command_descriptor()
            .into_option()
            .expect("descriptor");
        let ops = slice.bindable_operations().into_option().expect("bindings");
        let grammar = slice.command_bar_grammar().into_option().expect("grammar");
        let panel = slice.ui_panel_spec().into_option().expect("panel");
        let tool = slice
            .start_tool(ToolLaunchMode::Create)
            .into_option()
            .expect("tool");
        let wire = slice.wire_handler().into_option().expect("wire");
        let _codec = slice.codec().into_option().expect("codec");

        assert!(ids.insert(desc.id.clone()), "duplicate id {}", desc.id);
        assert!(aliases.insert(desc.alias.to_ascii_uppercase()));
        assert!(words.insert(grammar.primary_word.to_ascii_uppercase()));
        assert!(!ops.is_empty());
        assert!(!panel.sections.is_empty());
        assert_eq!(tool.command_id(), desc.id);
        assert!(!wire.is_empty());
        for ep in wire {
            assert!(ep.invoke("{}").is_err(), "host endpoint must fail closed");
        }
    }
}

#[test]
fn bare_e_and_r_shortcuts_are_rejected_while_aliases_and_modified_chords_route() {
    assert!(ShortcutChord::parse("E").is_err());
    assert!(ShortcutChord::parse("R").is_err());
    assert_eq!(PartFeatureKind::Extrude.alias(), "E");
    assert_eq!(PartFeatureKind::Revolve.alias(), "R");
    assert_eq!(PartFeatureKind::Fillet.alias(), "F");
    assert_eq!(PartFeatureKind::Hole.alias(), "H");

    let mut router = KeyboardRouter::new();
    PartFeatureSlice::register_bindings(&mut router).expect("register part bindings");
    let ctx = RouterContext {
        active_environment: BASE_ENVIRONMENT,
        ..Default::default()
    };

    let bare_e = KeyInputEvent {
        key: PhysicalKey::E,
        modifiers: KeyModifiers::default(),
        text: Some('e'),
        pressed: true,
        repeat: false,
    };
    assert!(matches!(
        router.route(&bare_e, &ctx),
        RouteDecision::BeginCommandTyping { .. }
    ));

    for (key, expected) in [
        (PhysicalKey::E, "Create.Extrude"),
        (PhysicalKey::R, "Create.Revolve"),
    ] {
        let shifted = KeyInputEvent {
            key,
            modifiers: KeyModifiers {
                shift: true,
                ..Default::default()
            },
            text: None,
            pressed: true,
            repeat: false,
        };
        assert!(matches!(
            router.route(&shifted, &ctx),
            RouteDecision::InvokeOperation { ref operation_id, .. } if operation_id == expected
        ));
    }
}

#[test]
fn multi_selector_tool_advances_selectors_and_respects_signed_vs_positive_values() {
    // Strictly positive magnitude rejects <= 0.0 on Extrude.
    let mut ext = PartFeatureSlice::new(PartFeatureKind::Extrude)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(matches!(
        ext.on_command_token(&CommandToken::Value(-5.0)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        ext.on_command_token(&CommandToken::Value(0.0)),
        ToolStepOutcome::Rejected { .. }
    ));

    // Signed/zero values succeed on WorkPlane.Offset, WorkPoint.Coordinates, MoveBody.
    for kind in [
        PartFeatureKind::WorkPlaneOffset,
        PartFeatureKind::WorkPointCoordinates,
        PartFeatureKind::MoveBody,
    ] {
        let mut tool = PartFeatureSlice::new(kind)
            .start_tool(ToolLaunchMode::Create)
            .into_option()
            .unwrap();
        assert!(matches!(
            tool.on_command_token(&CommandToken::Value(-3.5)),
            ToolStepOutcome::Continue { .. }
        ));
        assert!(matches!(
            tool.on_command_token(&CommandToken::Value(0.0)),
            ToolStepOutcome::Continue { .. }
        ));
    }

    // Multi-selector advancement: Revolve requires profile (1) + axis (1) = 2 picks.
    let mut rev = PartFeatureSlice::new(PartFeatureKind::Revolve)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(matches!(rev.on_enter(), ToolStepOutcome::Rejected { .. }));
    let _ = rev.on_viewport_pick(ToolPick::Entity {
        id: "p1".into(),
        role: "profile".into(),
    });
    assert!(matches!(rev.on_enter(), ToolStepOutcome::Rejected { .. }));
    let _ = rev.on_viewport_pick(ToolPick::Entity {
        id: "a1".into(),
        role: "axis".into(),
    });
    assert!(rev.panel_spec().is_valid());
    assert!(matches!(rev.on_enter(), ToolStepOutcome::Committed { .. }));

    // Three-point WorkPlane requires exactly 3 picks.
    let mut wp3 = PartFeatureSlice::new(PartFeatureKind::WorkPlaneThroughThreePoints)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    for i in 0..2 {
        let _ = wp3.on_viewport_pick(vertex_pick(i));
        assert!(matches!(wp3.on_enter(), ToolStepOutcome::Rejected { .. }));
    }
    let _ = wp3.on_viewport_pick(vertex_pick(2));
    assert!(wp3.panel_spec().is_valid());
    assert!(matches!(wp3.on_enter(), ToolStepOutcome::Committed { .. }));
}

fn vertex_pick(number: usize) -> ToolPick {
    ToolPick::Entity {
        id: format!("body/0/vertex/{number}"),
        role: "vertex".into(),
    }
}

#[test]
fn feature_slice_codec_and_evaluate_enforce_kind_and_roundtrip() {
    let slice = PartFeatureSlice::new(PartFeatureKind::WorkPlaneOffset);
    let codec = slice.codec().into_option().unwrap();
    let def = PartFeatureDefinition::Offset {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        distance: WorkPlaneDistance::Constant(2.5),
    };
    let bytes = codec.encode_recipe(&def).expect("encode offset plane");
    assert_eq!(codec.decode_recipe(&bytes).expect("decode"), def);

    let mut doc = test_doc();
    let mut eval = PartEvaluationService::new();
    let fid = FeatureId::new(1).unwrap();
    let wrong = PartFeatureDefinition::Point([
        DatumLength::Constant(1.0),
        DatumLength::Constant(2.0),
        DatumLength::Constant(3.0),
    ]);
    assert!(
        slice
            .evaluate(fid, &wrong, &mut (&mut doc, &mut eval))
            .into_option()
            .unwrap()
            .is_err()
    );
    let out = slice
        .evaluate(fid, &def, &mut (&mut doc, &mut eval))
        .into_option()
        .unwrap()
        .unwrap();
    assert_eq!(out.health().len(), 1);
}

#[test]
fn datum_wire_create_redefine_and_list_return_real_evaluated_geometry_and_kinds() {
    let mut doc = test_doc();
    let mut eval = PartEvaluationService::new();
    assert!(PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, "unknown.method", "{}").is_err());

    let plane_req = serde_json::to_string(&CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into_owned(),
        refs: Some(vec![WORK_REF_XY_PLANE.into()]),
        offset: "2.0".into(),
        ..CreateWorkPlaneArgs::default()
    })
    .unwrap();
    let created =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_PLANES_CREATE, &plane_req)
            .unwrap();
    let idx = serde_json::from_str::<serde_json::Value>(&created).unwrap()["index"]
        .as_i64()
        .unwrap();

    let redef = serde_json::to_string(&RedefineWorkPlaneArgs {
        index: idx,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "4.5 cm".into(),
        }]),
        ..RedefineWorkPlaneArgs::default()
    })
    .unwrap();
    let _ =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_PLANES_REDEFINE, &redef)
            .unwrap();
    let planes: ListWorkPlanesResult = serde_json::from_str(
        &PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_PLANES_LIST, "{}")
            .unwrap(),
    )
    .unwrap();
    // The origin frame comes first: three planes, one point, three axes.
    let p_info = &planes.planes.unwrap()[3];
    assert_eq!(p_info.kind, WORK_PLANE_OFFSET.0);
    assert_eq!(p_info.origin.as_deref(), Some(&[0.0, 0.0, 4.5][..]));
    assert!(p_info.healthy);

    // Create two points ([1, 2, 3] and onPoint) and verify real coordinates + kinds.
    let pt1_req = serde_json::to_string(&CreateWorkPointArgs {
        kind: WORK_POINT_POSITION.0.into_owned(),
        at: Some(vec![1.0, 2.0, 3.0]),
        ..CreateWorkPointArgs::default()
    })
    .unwrap();
    let pt1_resp: serde_json::Value = serde_json::from_str(
        &PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_POINTS_CREATE, &pt1_req)
            .unwrap(),
    )
    .unwrap();
    let pt1_ref = pt1_resp["ref"].as_str().unwrap().to_owned();
    let pt2_req = serde_json::to_string(&CreateWorkPointArgs {
        kind: WORK_POINT_ON_POINT.0.into_owned(),
        refs: Some(vec![pt1_ref.clone()]),
        ..CreateWorkPointArgs::default()
    })
    .unwrap();
    let _ =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_POINTS_CREATE, &pt2_req)
            .unwrap();

    let pts: ListWorkPointsResult = serde_json::from_str(
        &PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_POINTS_LIST, "{}")
            .unwrap(),
    )
    .unwrap();
    let pts = &pts.points.unwrap()[1..];
    assert_eq!(pts[0].kind, WORK_POINT_POSITION.0);
    assert_eq!(pts[0].position.as_deref(), Some(&[1.0, 2.0, 3.0][..]));
    assert_eq!(pts[1].kind, WORK_POINT_ON_POINT.0);
    assert_eq!(pts[1].position.as_deref(), Some(&[1.0, 2.0, 3.0][..]));

    // Create Line axis + TwoPoints axis and verify real origins, directions, and kinds.
    let _ = doc.append_feature(
        "AxisLine",
        PartFeatureDefinition::Axis(WorkAxisLine::new([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).unwrap()),
    );
    let ax2_req = serde_json::to_string(&CreateWorkAxisArgs {
        kind: WORK_AXIS_TWO_POINTS.0.into_owned(),
        refs: Some(vec![WORK_REF_CENTER.into(), pt1_ref]),
        ..CreateWorkAxisArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_AXES_CREATE, &ax2_req)
        .unwrap();
    let axes: ListWorkAxesResult = serde_json::from_str(
        &PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_AXES_LIST, "{}").unwrap(),
    )
    .unwrap();
    let axes = &axes.axes.unwrap()[3..];
    assert_eq!(axes[0].kind, WORK_AXIS_LINE.0);
    assert_eq!(axes[0].origin.as_deref(), Some(&[1.0, 0.0, 0.0][..]));
    assert_eq!(axes[0].direction.as_deref(), Some(&[0.0, 1.0, 0.0][..]));
    assert_eq!(axes[1].kind, WORK_AXIS_TWO_POINTS.0);
    assert_eq!(axes[1].origin.as_deref(), Some(&[0.0, 0.0, 0.0][..]));
    let dir = axes[1].direction.as_deref().unwrap();
    assert!(dir[0] > 0.2 && dir[1] > 0.5 && dir[2] > 0.7);
}

fn start_picked_extrude_tool() -> Box<dyn oblikovati_command_core::InteractiveTool> {
    let slice = PartFeatureSlice::new(PartFeatureKind::Extrude);
    let mut tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let _ = tool.on_viewport_pick(ToolPick::Entity {
        id: "sketch:1/profile:0".into(),
        role: "profile".into(),
    });
    tool
}

#[test]
fn extrude_panel_edit_rejects_zero_distance_and_clears_on_positive() {
    let mut tool = start_picked_extrude_tool();
    assert!(tool.panel_spec().is_valid());
    let zero = tool.on_panel_edit("distance", PanelValue::Expression("0".into()));
    assert!(matches!(zero, ToolStepOutcome::Rejected { .. }));
    let invalid = tool.panel_spec();
    let has_err = invalid
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error);
    assert!(!invalid.is_valid() && has_err);
    let ok = tool.on_panel_edit("distance", PanelValue::Expression("8".into()));
    assert!(matches!(ok, ToolStepOutcome::Continue { .. }));
    let valid = tool.panel_spec();
    assert!(valid.is_valid() && valid.diagnostics.is_empty());
}

#[test]
fn extrude_panel_edit_validates_panel_quantity_values() {
    let mut tool = start_picked_extrude_tool();
    let zero = tool.on_panel_edit(
        "distance",
        PanelValue::Quantity(Quantity::new(0.0, Dimension::Length)),
    );
    assert!(matches!(zero, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
    let ok = tool.on_panel_edit(
        "distance",
        PanelValue::Quantity(Quantity::new(8.0, Dimension::Length)),
    );
    assert!(matches!(ok, ToolStepOutcome::Continue { .. }));
    assert!(tool.panel_spec().is_valid());
}

#[test]
fn extrude_panel_edit_validates_units_dimension_and_commit_grammar() {
    let mut tool = start_picked_extrude_tool();
    let zero_mm = tool.on_panel_edit("distance", PanelValue::Expression("0 mm".into()));
    assert!(matches!(zero_mm, ToolStepOutcome::Rejected { .. }));
    let pos_mm = tool.on_panel_edit("distance", PanelValue::Expression("8 mm".into()));
    assert!(matches!(pos_mm, ToolStepOutcome::Continue { .. }));
    assert!(tool.panel_spec().is_valid());
    let sum_mm = tool.on_panel_edit("distance", PanelValue::Expression("4 mm + 4 mm".into()));
    assert!(matches!(sum_mm, ToolStepOutcome::Continue { .. }));
    let bad_dialect = tool.on_panel_edit("distance", PanelValue::Expression("(4 + 4) mm".into()));
    assert!(matches!(bad_dialect, ToolStepOutcome::Rejected { .. }));
    let bad_dim = tool.on_panel_edit("distance", PanelValue::Expression("8 deg".into()));
    assert!(matches!(bad_dim, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
}

#[test]
fn extrude_panel_edit_evaluates_against_live_parameter_sheet() {
    let mut doc = PartDocument::new(DocumentId::new(9).unwrap(), "ParamPart");
    let _ = doc.add_model_parameter("10 mm").unwrap();
    let mut tool = PartFeatureSlice::new(PartFeatureKind::Extrude)
        .start_tool_with_parameters(ToolLaunchMode::Create, doc.parameters().clone());
    tool.on_viewport_pick(ToolPick::Entity {
        id: "sketch:1".into(),
        role: "profile".into(),
    });
    let bound = tool.on_panel_edit("distance", PanelValue::Expression("d0".into()));
    assert!(matches!(bound, ToolStepOutcome::Continue { .. }));
    assert!(tool.panel_spec().is_valid());
    let zero_param = tool.on_panel_edit("distance", PanelValue::Expression("d0 - d0".into()));
    assert!(matches!(zero_param, ToolStepOutcome::Rejected { .. }));
    let unknown = tool.on_panel_edit("distance", PanelValue::Expression("bogus".into()));
    assert!(matches!(unknown, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
}

#[test]
fn extrude_panel_edit_rejects_zero_formulas_and_malformed_tokens() {
    let mut tool = start_picked_extrude_tool();
    let zero_formula = tool.on_panel_edit("distance", PanelValue::Expression("8 - 8".into()));
    assert!(matches!(zero_formula, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
    let bogus = tool.on_panel_edit("distance", PanelValue::Expression("8bogus".into()));
    assert!(matches!(bogus, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
}

#[test]
fn extrude_secondary_taper_quantity_validation_disables_ok() {
    let mut tool = start_picked_extrude_tool();
    assert!(tool.panel_spec().is_valid());
    let bad = tool.on_panel_edit("taper", PanelValue::Expression("bad_angle".into()));
    assert!(matches!(bad, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
    let wrong_dim = tool.on_panel_edit(
        "taper",
        PanelValue::Quantity(Quantity::new(5.0, Dimension::Length)),
    );
    let ToolStepOutcome::Rejected { reason } = wrong_dim else {
        panic!("expected Angle mismatch rejection");
    };
    assert!(reason.contains("Length") && reason.contains("Angle"));
    assert!(!tool.panel_spec().is_valid());
    let ok = tool.on_panel_edit("taper", PanelValue::Expression("5 deg".into()));
    assert!(matches!(ok, ToolStepOutcome::Continue { .. }));
    assert!(tool.panel_spec().is_valid());
}

#[test]
fn move_body_secondary_dy_dz_validation_disables_ok() {
    let mut tool = PartFeatureSlice::new(PartFeatureKind::MoveBody)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    tool.on_viewport_pick(ToolPick::Entity {
        id: "body:1".into(),
        role: "body".into(),
    });
    assert!(tool.panel_spec().is_valid());
    let bad_dy = tool.on_panel_edit("dy", PanelValue::Expression("10 deg".into()));
    assert!(matches!(bad_dy, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
    let ok_dy = tool.on_panel_edit("dy", PanelValue::Expression("10 mm".into()));
    assert!(matches!(ok_dy, ToolStepOutcome::Continue { .. }));
    assert!(tool.panel_spec().is_valid());
}
