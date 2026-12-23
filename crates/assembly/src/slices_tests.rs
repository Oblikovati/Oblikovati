// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `AssemblyEvaluationService`, `AssemblyCommandSlice`, headless tool
//! rejections/commits, and canonical `assembly.*` wire routing.

use crate::{
    AssemblyCommandKind, AssemblyCommandSlice, AssemblyDocument, AssemblyEvaluationService,
    AssemblyLoadMode, ComponentSnapshotRegistry,
    bc_tests::{sample_view, shift_x},
    identity_transform,
};
use oblikovati_api::wire::{
    METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_PLACE,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION, METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
    METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE, METHOD_ASSEMBLY_SUPPRESS,
    METHOD_ASSEMBLY_TRANSFORM,
};
use oblikovati_command_core::{
    CommandCoord, CommandSlice, CommandToken, FeatureSlice, PanelValue, Surface, ToolLaunchMode,
    ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{DocumentId, FeatureId};
use oblikovati_part::{
    EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureDefinition, PrismMeshOptions,
    PrismResolution, PrismResolutionPolicy,
};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use std::sync::Arc;

#[allow(clippy::arc_with_non_send_sync)]
fn sample_cube_part(id: u64) -> Arc<EvaluatedPart> {
    let mut part = PartDocument::new(DocumentId::new(id).unwrap(), "Cube");
    let plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let recipe = serde_json::json!({
        "version": 5,
        "points": [
            {"id": 1, "position": [0.0, 0.0]}, {"id": 2, "position": [1.0, 0.0]},
            {"id": 3, "position": [1.0, 1.0]}, {"id": 4, "position": [0.0, 1.0]}
        ],
        "lines": [
            {"id": 5, "endpoints": [1, 2]}, {"id": 6, "endpoints": [2, 3]},
            {"id": 7, "endpoints": [3, 4]}, {"id": 8, "endpoints": [4, 1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [1, 2, 3, 4, 5, 6, 7, 8],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    let sk = part
        .add_sketch(
            "S1",
            plane,
            Sketch2D::from_recipe(&serde_json::from_value(recipe).unwrap()).unwrap(),
        )
        .unwrap();
    let policy = PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1.0e-4,
            sew: 1.0e-4,
            angular: 1.0e-4,
            display_chordal: 1.0e-2,
            display_angular: 0.25,
            maximum_tolerance: 1.0e-2,
        },
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    };
    let sel = part.discover_sketch_profiles(sk, policy).unwrap()[0].selection();
    part.append_feature(
        "Cube",
        PartFeatureDefinition::extrude_new_body(sk, sel, 1.0, 0.0).unwrap(),
    )
    .unwrap();
    Arc::new(PartEvaluationService::new().evaluate(&mut part).unwrap())
}

#[test]
fn evaluation_service_full_express_and_error_guards() {
    let cube = sample_cube_part(60);
    let mut sub_doc = AssemblyDocument::new(DocumentId::new(61).unwrap(), "Sub");
    let _ = sub_doc
        .place_occurrence("Leaf", "cube.opd", shift_x(2.0))
        .unwrap();
    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("cube.opd", Arc::clone(&cube));

    let mut svc = AssemblyEvaluationService::new();
    assert!(svc.cached().is_none());
    let sub_eval = svc.evaluate_full(&sub_doc, &reg).unwrap();
    assert!(svc.cached().is_some());
    assert_eq!(sub_eval.generation(), sub_doc.generation());

    let mut top = AssemblyDocument::new(DocumentId::new(62).unwrap(), "Top");
    let _ = top
        .place_occurrence("Sub:1", "sub.opd", identity_transform())
        .unwrap();
    assert!(svc.evaluate_full(&top, &reg).is_err());

    reg.insert_assembly("sub.opd", sub_eval);
    let full = svc.load_full(&top, &reg).unwrap();
    assert_eq!(full.load_mode(), AssemblyLoadMode::Full);
    assert!((full.total_volume() - 1.0).abs() < 1.0e-3);
    assert!((full.total_area() - 6.0).abs() < 1.0e-2);
    let mesh = PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    };
    assert!(!full.world_display_triangles(mesh).unwrap().is_empty());

    let mut occ = top.occurrences()[0].clone();
    occ.session_id = 0;
    let ev = svc.evaluate_express(&top, &sample_view(occ)).unwrap();
    assert_eq!(ev.express_triangles().len(), 1);
    assert_eq!(ev.world_display_triangles(mesh).unwrap().len(), 1);
}

fn start_slice_tool(
    kind: AssemblyCommandKind,
    mode: ToolLaunchMode,
) -> Box<dyn oblikovati_command_core::InteractiveTool> {
    let Surface::Provided(tool) = AssemblyCommandSlice::new(kind).start_tool(mode) else {
        panic!("expected provided tool for {kind:?}");
    };
    tool
}

fn dispatch_ok(doc: &mut AssemblyDocument, method: &str, json: &str) {
    AssemblyCommandSlice::dispatch_wire(doc, method, json).unwrap();
}

#[test]
fn command_slice_metadata_matches_all_kinds() {
    assert_eq!(
        AssemblyCommandSlice::all().len(),
        AssemblyCommandKind::ALL.len()
    );
    assert_eq!(AssemblyCommandKind::Place.command_id(), "Assembly.Place");
    let slice = AssemblyCommandSlice::new(AssemblyCommandKind::Transform);
    assert!(matches!(slice.bindable_operations(), Surface::Provided(_)));
}

#[test]
fn command_slice_transform_tool_rejects_invalid_panel_edits() {
    let mode = ToolLaunchMode::Edit {
        target_id: FeatureId::new(1).unwrap(),
    };
    let mut tool = start_slice_tool(AssemblyCommandKind::Transform, mode);
    assert_eq!(tool.command_id(), "Assembly.Transform");
    assert!(!tool.prompt().is_empty() && !tool.options().is_empty());
    assert!(tool.dimension_input_focused());
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
    let v = PanelValue::Toggle(true);
    assert_panel_edit_rejected(tool.as_mut(), "unknown", v.clone(), "occurrence");
    assert_panel_edit_rejected(tool.as_mut(), "offset", v, "Toggle(true)");
}

fn assert_panel_edit_rejected(
    tool: &mut dyn oblikovati_command_core::InteractiveTool,
    field: &str,
    value: PanelValue,
    expected_substr: &str,
) {
    let ToolStepOutcome::Rejected { reason } = tool.on_panel_edit(field, value) else {
        panic!("expected rejection for {field}");
    };
    assert!(reason.contains(expected_substr), "got: {reason}");
}

#[test]
fn command_slice_transform_tool_rejects_bad_tokens() {
    let mut tool = start_slice_tool(AssemblyCommandKind::Transform, ToolLaunchMode::Create);
    let nan = tool.on_command_token(&CommandToken::Value(f64::NAN));
    let bogus = tool.on_command_token(&CommandToken::Keyword("bogus".into()));
    assert!(matches!(nan, ToolStepOutcome::Rejected { .. }));
    assert!(matches!(bogus, ToolStepOutcome::Rejected { .. }));
}

fn sample_coord_and_pick() -> (CommandCoord, ToolPick) {
    let coord = CommandCoord {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        has_z: true,
        relative: false,
    };
    let pick = ToolPick::Entity {
        id: "occ:1".into(),
        role: "body".into(),
    };
    (coord, pick)
}

#[test]
fn command_slice_transform_tool_accepts_coord_pick_commit_and_escape() {
    let mut tool = start_slice_tool(AssemblyCommandKind::Transform, ToolLaunchMode::Create);
    let (coord, pick) = sample_coord_and_pick();
    let r1 = tool.on_command_token(&CommandToken::Coord(coord));
    let r2 = tool.on_viewport_pick(pick);
    let r3 = tool.on_command_token(&CommandToken::Keyword("OK".into()));
    let r4 = tool.on_escape();
    assert!(matches!(r1, ToolStepOutcome::Continue { .. }));
    assert!(matches!(r2, ToolStepOutcome::Continue { .. }));
    assert!(matches!(r3, ToolStepOutcome::Committed { .. }));
    assert!(matches!(r4, ToolStepOutcome::Cancelled { .. }));
}

#[test]
fn command_slice_place_by_definition_tool_commits_after_value_and_pick() {
    let mut tool = start_slice_tool(
        AssemblyCommandKind::PlaceByDefinition,
        ToolLaunchMode::Create,
    );
    let _ = tool.on_panel_edit("grounded", PanelValue::Toggle(true));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Keyword("DONE".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(5.0)),
        ToolStepOutcome::Continue { .. }
    ));
    let _ = tool.on_viewport_pick(ToolPick::Point3D([0.0, 0.0, 0.0]));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

fn seed_wire_occurrences() -> AssemblyDocument {
    let mut wdoc = AssemblyDocument::new(DocumentId::new(63).unwrap(), "WireUnit");
    let d = serde_json::json!({"source": 1, "name": "W:2", "transform": shift_x(1.0)});
    let b = serde_json::json!({"source": 1, "placements": [{"name": "W:3", "transform": shift_x(2.0)}]});
    wdoc.place_occurrence("W:1", "doc:1", identity_transform())
        .unwrap();
    dispatch_ok(&mut wdoc, METHOD_ASSEMBLY_OCCURRENCES, "{}");
    dispatch_ok(
        &mut wdoc,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
        &d.to_string(),
    );
    dispatch_ok(
        &mut wdoc,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
        &b.to_string(),
    );
    wdoc
}

#[test]
fn command_slice_wire_dispatch_handles_occurrence_edits_and_errors() {
    let mut wdoc = seed_wire_occurrences();
    let xf = format!(r#"{{"id":2,"transform":{:?}}}"#, shift_x(3.0));
    for (m, j) in [
        (METHOD_ASSEMBLY_SUPPRESS, r#"{"id":2,"suppressed":true}"#),
        (METHOD_ASSEMBLY_GROUND, r#"{"id":2,"grounded":true}"#),
        (METHOD_ASSEMBLY_TRANSFORM, xf.as_str()),
        (METHOD_ASSEMBLY_REMOVE, r#"{"id":2}"#),
    ] {
        dispatch_ok(&mut wdoc, m, j);
    }
    assert!(AssemblyCommandSlice::dispatch_wire(&mut wdoc, "assembly.unknown", "{}").is_err());
    for method in [METHOD_ASSEMBLY_PLACE, METHOD_ASSEMBLY_REPLACE] {
        let request = r#"{"id":1,"document":9}"#;
        let refused = AssemblyCommandSlice::dispatch_wire(&mut wdoc, method, request);
        assert!(refused.unwrap_err().to_string().contains(method));
    }
    let bad = AssemblyCommandSlice::dispatch_wire(&mut wdoc, METHOD_ASSEMBLY_REMOVE, "bad");
    assert!(bad.is_err());
}

#[test]
fn command_slice_codec_rejects_invalid_json_and_evaluate_returns_occurrence() {
    let slice = AssemblyCommandSlice::new(AssemblyCommandKind::Transform);
    assert!(matches!(slice.codec(), Surface::Provided(c) if (c.decode)(b"not-json").is_err()));
    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("cube.opd", sample_cube_part(65));
    let mut svc = AssemblyEvaluationService::new();
    let mut edoc = AssemblyDocument::new(DocumentId::new(64).unwrap(), "EvalSlice");
    let _ = edoc
        .place_occurrence("W:1", "cube.opd", identity_transform())
        .unwrap();
    let recipe = edoc.occurrences()[0].clone();
    let fid = FeatureId::new(1).unwrap();
    let res = slice.evaluate(fid, &recipe, &mut (&mut edoc, &mut svc, &reg));
    let Surface::Provided(eval) = res else {
        panic!("expected evaluate")
    };
    assert_eq!(eval.unwrap().occurrences().len(), 1);
}

#[test]
fn wire_joint_origin_drive_preview_and_constraint_solve_update_state() {
    use oblikovati_api::wire::*;
    let mut doc = AssemblyDocument::new(DocumentId::new(66).unwrap(), "WireSolve");
    let a = doc
        .place_occurrence("A:1", "a.opd", identity_transform())
        .unwrap();
    let b = doc.place_occurrence("B:1", "b.opd", shift_x(10.0)).unwrap();
    doc.set_occurrence_grounded(a, true).unwrap();

    let add_joint = format!(
        r#"{{"a":{{"occurrence":{a},"entity":"f1"}},"b":{{"occurrence":{b},"entity":"f2"}},"flip":false,"gap":0.0}}"#
    );
    let joint_res: AssemblyJointResult = serde_json::from_str(
        &AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
            &add_joint,
        )
        .unwrap(),
    )
    .unwrap();
    let set_origin = format!(
        r#"{{"id":{},"which":1,"mode":"offset","xOffset":2.5,"yOffset":-1.5,"faceA":{{"occurrence":0,"entity":""}},"faceB":{{"occurrence":0,"entity":""}}}}"#,
        joint_res.joint.id
    );
    let updated: AssemblyJointResult = serde_json::from_str(
        &AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            &set_origin,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(updated.joint.origin_one_mode, "offset");
    assert!((updated.joint.origin_one_x_offset - 2.5).abs() < 1e-9);
    assert!((updated.joint.origin_one_y_offset + 1.5).abs() < 1e-9);

    let drive_request = |collision: bool| {
        format!(
            r#"{{"joint":{},"settings":{{"variable":"linear","start":0.0,"end":-12.0,"step":2.0,"repetitionCount":1,"repetitionStartEndStart":false,"collisionDetection":{collision}}}}}"#,
            joint_res.joint.id
        )
    };
    let refused = AssemblyCommandSlice::dispatch_wire(
        &mut doc,
        METHOD_ASSEMBLY_DRIVE_PREVIEW,
        &drive_request(true),
    )
    .unwrap_err()
    .to_string();
    assert!(refused.contains("collisionDetection"), "{refused}");
    let drive_json = drive_request(false);
    let drive: DriveResult = serde_json::from_str(
        &AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_DRIVE_PREVIEW, &drive_json)
            .unwrap(),
    )
    .unwrap();
    assert!(!drive.stopped_by_collision);
    let frames = drive.frames.unwrap();
    assert_eq!(frames.len(), 7);
    assert_ne!(
        frames[0].placements.as_ref().unwrap()[1].transform.cells[3],
        frames[1].placements.as_ref().unwrap()[1].transform.cells[3]
    );

    let add_mate = format!(
        r#"{{"a":{{"occurrence":{a},"entity":"f1"}},"b":{{"occurrence":{b},"entity":"f2"}},"offset":5.0,"solution":"opposed"}}"#
    );
    let _ = AssemblyCommandSlice::dispatch_wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        &add_mate,
    )
    .unwrap();
    let before_z = doc.find_occurrence(b).unwrap().placement().unwrap().cells[11];
    let health: AssemblyHealthResult = serde_json::from_str(
        &AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, "{}")
            .unwrap(),
    )
    .unwrap();
    assert!(health.converged);
    let after_z = doc.find_occurrence(b).unwrap().placement().unwrap().cells[11];
    assert!((after_z - (before_z - 5.0)).abs() < 1e-9);
}

/// The split box-extent and sketch-operation validators must keep refusing bad
/// input with the offending value in the message (PR #4370 review).
#[test]
fn assembly_feature_add_rejects_bad_box_axis_and_sketch_inputs_with_values() {
    use oblikovati_api::wire::{
        METHOD_ASSEMBLY_FEATURES_ADD, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    };
    let mut doc = AssemblyDocument::new(DocumentId::new(64).unwrap(), "FeatureValidation");
    let flat_box = r#"{"toolMin":[0,0,5],"toolMax":[10,10,5],"operation":"cut"}"#;
    let err = AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_FEATURES_ADD, flat_box)
        .unwrap_err()
        .to_string();
    assert!(err.contains("toolMax[2] > toolMin[2], got 5 <= 5"), "{err}");
    let bad_op = r#"{"sketchIndex":0,"profileIndex":0,"distance":1,"operation":"weld"}"#;
    let err =
        AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, bad_op)
            .unwrap_err()
            .to_string();
    assert!(err.contains("got \"weld\""), "{err}");
    let bad_profile = r#"{"sketchIndex":0,"profileIndex":-1,"distance":1,"operation":"cut"}"#;
    let err = AssemblyCommandSlice::dispatch_wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        bad_profile,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("got (0, -1)"), "{err}");
}

/// Feature scalar edits and derive/shrinkwrap source checks after their
/// helpers were split out (PR #4370 review); messages keep the offending value.
#[test]
fn assembly_feature_edit_and_derive_sources_reject_bad_values_with_values() {
    use oblikovati_api::wire::{
        METHOD_ASSEMBLY_DERIVE_CREATE, METHOD_ASSEMBLY_FEATURES_ADD, METHOD_ASSEMBLY_FEATURES_EDIT,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    };
    let mut doc = AssemblyDocument::new(DocumentId::new(65).unwrap(), "FeatureEdit");
    let add = r#"{"toolMin":[0,0,0],"toolMax":[10,10,10],"operation":"cut"}"#;
    AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_FEATURES_ADD, add).unwrap();
    let id = doc.wire_state().features[0].id;
    let bad = format!(r#"{{"id":{id},"scalars":[{{"index":0,"value":"abc"}}]}}"#);
    let err = AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_FEATURES_EDIT, &bad)
        .unwrap_err()
        .to_string();
    assert!(err.contains(r#"got "abc""#), "{err}");
    let good = format!(r#"{{"id":{id},"scalars":[{{"index":0,"value":"7"}}]}}"#);
    AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_FEATURES_EDIT, &good).unwrap();
    let width = doc.wire_state().features[0].scalars.as_ref().unwrap()[0].value;
    assert_eq!(width, 7.0);
    for method in [
        METHOD_ASSEMBLY_DERIVE_CREATE,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    ] {
        let err = AssemblyCommandSlice::dispatch_wire(&mut doc, method, r#"{"source":0}"#)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("non-zero source document id, got 0"),
            "{method}: {err}"
        );
    }
}

/// Pattern listing and unknown read-only methods after the query helpers split.
#[test]
fn assembly_pattern_list_query_and_unknown_query_method_name_the_method() {
    use oblikovati_api::wire::METHOD_ASSEMBLY_PATTERN_LIST;
    let doc = AssemblyDocument::new(DocumentId::new(66).unwrap(), "Queries");
    let listed =
        AssemblyCommandSlice::dispatch_query(&doc, METHOD_ASSEMBLY_PATTERN_LIST, "{}").unwrap();
    assert_eq!(listed, r#"{"patterns":[]}"#);
    let err = AssemblyCommandSlice::dispatch_query(&doc, "assembly.bogus", "{}")
        .unwrap_err()
        .to_string();
    assert!(err.contains(r#"got "assembly.bogus""#), "{err}");
}

#[test]
fn a_placement_without_volume_is_refused_by_each_edit() {
    let mut doc = AssemblyDocument::new(DocumentId::new(66).unwrap(), "Flat");
    let mut flat = identity_transform();
    flat[10] = 0.0;
    let refused = doc.place_occurrence("F:1", "f.opd", flat.clone());
    assert!(refused.unwrap_err().to_string().contains("F:1"));
    assert!(doc.occurrences().is_empty());
    let id = doc
        .place_occurrence("F:1", "f.opd", identity_transform())
        .unwrap();
    assert!(doc.set_occurrence_transform(id, flat).is_err());
    assert_eq!(doc.occurrences()[0].transform, identity_transform());
    let mut mirror = identity_transform();
    mirror[0] = -1.0;
    doc.set_occurrence_transform(id, mirror).unwrap();
}
