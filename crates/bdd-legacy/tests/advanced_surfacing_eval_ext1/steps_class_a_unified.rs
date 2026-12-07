// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Unified Surfacing & Parametric CAD UX scenarios
//! in `common-class-a-surface-tool.feature` (-23 and -24; Refs #4248, #4253, #4255, #4261).

use super::EvalExt1World;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiParameterAction, GuiParameterCreation, GuiParameterInitialValue,
    GuiParameterTextEdit, GuiParameterTextField, GuiParameterTextTarget, GuiSurfacingToolKind,
    tool_option_field_labels, tool_requires_picks,
};
use oblikovati_head::HeadWork;
use oblikovati_model::document_sketch::{DocumentSketchId, SketchPlacement};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::history::{DocumentSketchCreation, SketchLineChainCreation};
use oblikovati_model::sketch::SketchPlane;
use oblikovati_model::surfacing::primary_surfaces::SkinCrownMode;

pub(super) fn active_doc_id(world: &EvalExt1World) -> u64 {
    world
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part document")
}

fn xy_offset_plane(z: f64) -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .expect("valid offset XY sketch plane")
}

fn add_line_sketch(
    world: &mut EvalExt1World,
    name: &str,
    plane: SketchPlane,
    start: [f64; 2],
    end: [f64; 2],
) -> DocumentSketchId {
    let doc = active_doc_id(world);
    let sid = world
        .owner
        .create_sketch_for_edit(
            doc,
            &DocumentSketchCreation {
                name: name.into(),
                placement: SketchPlacement::Fixed(plane),
                orientation: None,
                project_origin: false,
            },
        )
        .expect("create sketch for edit");
    world
        .owner
        .commit_sketch_line_chain(
            doc,
            sid,
            &SketchLineChainCreation {
                points: vec![start, end],
                closed: false,
                construction: false,
                centerline: false,
                joins: [None, None],
                locks: [None, None],
            },
        )
        .expect("commit line segment in sketch");
    world
        .owner
        .finish_sketch_edit()
        .expect("finish sketch edit");
    sid
}

pub(super) fn create_two_skin_sketches(world: &mut EvalExt1World) -> DocumentSketchId {
    let sk1 = add_line_sketch(world, "Sketch1", SketchPlane::xy(), [0.0, 0.0], [4.0, 0.0]);
    let _sk2 = add_line_sketch(
        world,
        "Sketch2",
        xy_offset_plane(4.0),
        [0.0, 0.0],
        [4.0, 0.0],
    );
    sk1
}

// --- Scenario 23: Selector Slot gating & zero Demo Defaults ---

#[given("a part document is open with no pre-selected geometry")]
fn given_part_open_no_preselection(world: &mut EvalExt1World) {
    let _ = active_doc_id(world);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
    assert_eq!(world.owner.active_surfacing_tool(), None);
}

#[when("I start any Class-A surface or curve tool that requires input picks")]
fn when_start_pick_gated_class_a_tool(world: &mut EvalExt1World) {
    assert!(tool_requires_picks(GuiSurfacingToolKind::Skin));
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSkin)
        .expect("start Skin tool");
}

#[then("its dockable Properties panel opens with focus on the first required Selector Slot")]
fn then_properties_panel_focuses_first_slot(world: &mut EvalExt1World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert_eq!(
        state.advanced_surfacing.active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin)
    );
    assert!(
        state.advanced_surfacing.active_tool_pick_mode,
        "Properties panel must open in strict Selector Slot pick mode"
    );
    assert!(
        state
            .advanced_surfacing
            .active_tool_picked_labels
            .is_empty()
    );
}

#[then("OK and Apply and create new are disabled until all required Selector Slots are populated")]
fn then_ok_and_apply_new_gated(world: &mut EvalExt1World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(!state.advanced_surfacing.active_tool_can_accept);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
            .is_err(),
        "OK must be rejected while required Selector Slots are empty"
    );
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::ApplyAndNewSurfacingTool
            )
            .is_err(),
        "Apply and create new must be rejected while required Selector Slots are empty"
    );

    let _ = create_two_skin_sketches(world);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
            "sketch:Sketch1".into(),
        ))
        .expect("pick Sketch1");
    assert!(
        !world
            .owner
            .gui_command_state()
            .expect("gui command state")
            .advanced_surfacing
            .active_tool_can_accept,
        "Skin must still gate OK after only 1 of 2 required profiles"
    );
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
            "sketch:Sketch2".into(),
        ))
        .expect("pick Sketch2");
    assert!(
        world
            .owner
            .gui_command_state()
            .expect("gui command state")
            .advanced_surfacing
            .active_tool_can_accept,
        "OK must enable once all required Selector Slots are populated"
    );
}

#[then("no Demo Defaults mode or synthetic geometry dimensions are shown")]
fn then_no_demo_defaults_or_synthetic_dims(world: &mut EvalExt1World) {
    let kind = world
        .owner
        .active_surfacing_tool()
        .expect("active Class-A surfacing tool");
    let labels = tool_option_field_labels(kind, true);
    for forbidden in [
        "Use Demo Defaults",
        "Demo Defaults",
        "Width",
        "Height",
        "Length",
    ] {
        assert!(
            !labels.iter().any(|l| l.contains(forbidden)),
            "pick-gated Class-A tool {kind:?} leaked forbidden field '{forbidden}' in {labels:?}"
        );
    }
}

// --- Scenario 24: ScalarParameter expressions ---

#[given(
    regex = r#"^a named parameter "([A-Za-z0-9_]+) = ([^"]+)" in the part's Parameters table$"#
)]
fn given_named_parameter(world: &mut EvalExt1World, name: String, expr: String) {
    let doc = active_doc_id(world);
    let action = GuiParameterAction::Add(GuiParameterCreation {
        document: doc,
        request: 1,
        name: name.clone(),
        value: GuiParameterInitialValue::Numeric(expr),
    });
    world
        .owner
        .apply_gui_parameter(&action)
        .expect("add user parameter");
    let view = world
        .owner
        .gui_parameter_snapshot()
        .expect("parameter snapshot")
        .expect("active parameter snapshot");
    let row = view
        .rows
        .iter()
        .find(|r| r.detail.parameter_info.name == name)
        .expect("created user parameter row");
    world.unified.ref_len_param_id = Some(row.parameter);
}

#[when(
    regex = r#"^I enter "([^"]+)" into a dimensional field of a Class-A tool's Properties panel and click OK$"#
)]
fn when_enter_expression_and_ok(world: &mut EvalExt1World, expr: String) {
    let _ = create_two_skin_sketches(world);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSkin)
        .expect("start Skin");
    for key in ["sketch:Sketch1", "sketch:Sketch2"] {
        world
            .owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.into()),
            )
            .expect("pick skin curve");
    }
    world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingParamExpression {
                key: "crown".into(),
                expression: expr,
            },
        )
        .expect("set crown expression");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .expect("commit Skin with expression");
    let doc = active_doc_id(world);
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let feat = session
        .snapshot()
        .work_geometry
        .features()
        .last()
        .expect("committed Skin feature");
    world.unified.committed_feature_id = Some(feat.id());
}

#[then(
    regex = r#"^the feature evaluates with ([0-9.]+) mm and records "([^"]+)" in its dependency footprint$"#
)]
fn then_feature_evaluates_and_records_dep(
    world: &mut EvalExt1World,
    expected_mm: f64,
    param_name: String,
) {
    let doc = active_doc_id(world);
    let fid = world
        .unified
        .committed_feature_id
        .expect("committed feature id");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let snap = session.snapshot();
    let feat = snap
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == fid)
        .expect("feature in document");
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    let stored_expr = def
        .input_refs()
        .parameter_expressions
        .get("crown")
        .expect("stored crown expression");
    assert!(
        stored_expr.contains(&param_name),
        "dependency expression '{stored_expr}' must reference '{param_name}'"
    );
    let resolved = def
        .resolve_with_snapshot(snap, Some(fid))
        .expect("resolve surfacing feature with parameter expression");
    let SurfacingOperation::Skin { options, .. } = resolved else {
        panic!("expected Skin operation");
    };
    let expected_working = expected_mm / 10.0 * snap.parameters.units().working_scale();
    match options.expect("skin options").crown {
        SkinCrownMode::Absolute(val) => assert!(
            (val - expected_working).abs() < 1e-6,
            "expected crown {expected_working} (from {expected_mm} mm), got {val}"
        ),
        other => panic!("expected Absolute crown, got {other:?}"),
    }
}

#[when(regex = r#"^I update "([^"]+)" to "([^"]+)"$"#)]
fn when_update_named_parameter(world: &mut EvalExt1World, _name: String, new_expr: String) {
    let doc = active_doc_id(world);
    let param_id = world
        .unified
        .ref_len_param_id
        .expect("registered user parameter id");
    let action = GuiParameterAction::Text(GuiParameterTextEdit {
        target: GuiParameterTextTarget {
            document: doc,
            parameter: param_id,
            field: GuiParameterTextField::Equation,
        },
        request: 2,
        value: new_expr,
    });
    world
        .owner
        .apply_gui_parameter(&action)
        .expect("update user parameter expression");
}

#[then(regex = r#"^the feature recomputes automatically with ([0-9.]+) mm$"#)]
fn then_feature_recomputes_with_mm(world: &mut EvalExt1World, expected_mm: f64) {
    let doc = active_doc_id(world);
    let fid = world
        .unified
        .committed_feature_id
        .expect("committed feature id");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let snap = session.snapshot();
    let feat = snap
        .work_geometry
        .features()
        .iter()
        .find(|f| f.id() == fid)
        .expect("feature in document");
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    let resolved = def
        .resolve_with_snapshot(snap, Some(fid))
        .expect("recompute surfacing feature after parameter update");
    let SurfacingOperation::Skin { options, .. } = resolved else {
        panic!("expected Skin operation");
    };
    let expected_working = expected_mm / 10.0 * snap.parameters.units().working_scale();
    match options.expect("skin options").crown {
        SkinCrownMode::Absolute(val) => assert!(
            (val - expected_working).abs() < 1e-6,
            "expected recomputed crown {expected_working} ({expected_mm} mm), got {val}"
        ),
        other => panic!("expected Absolute crown, got {other:?}"),
    }
}
