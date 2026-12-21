// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Round 15 edit_tool & apply_edit fixes (Loft, Draft, RectPattern, Hole, Sweep, DirectEdit, Mirror).

use super::support::{part_doc, rect_sketch, xy_at_z};
use oblikovati_api::{
    json::JsonValue,
    wire::{EditFeatureArgs, METHOD_FEATURES_EDIT, ScalarEdit},
};
use oblikovati_command_core::{CommandSlice, PanelValue, ToolLaunchMode, ToolStepOutcome};
use oblikovati_part::{
    PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice, SketchDirectedCurve,
    SketchPrismSelection,
    legacy::feature::{
        FeatureId,
        direct_edit::{
            DirectEditDefinition, DirectEditMode, DirectEditOperation, DirectEditOperationKind,
            DirectEditScaleMode,
        },
        hole::{
            HoleDefinition, HoleExtent, HoleOptions, HoleOriginPlane, HolePosition, HoleRecipe,
            HoleTerminationSurface,
        },
        mirror::{MirrorDefinition, MirrorMode, MirrorRecipe, MirrorSolidOperation},
        part::PartFeatureDefinition,
        rectangular_pattern::{
            RectangularPatternDefinition, RectangularPatternOptions, RectangularPatternRecipe,
        },
        sketch_loft::{
            SketchLoftCenterLine, SketchLoftDefinition, SketchLoftOutput, SketchLoftPlacedSection,
            SketchLoftRecipe, SketchLoftSection,
        },
        sketch_prism::PrismBoolean,
        sketch_sweep::SketchSweepDefinition,
        work_geometry::{DatumAngle, DatumLength},
    },
};
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn dispatch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
    scalars: Option<Vec<ScalarEdit>>,
    args: Option<Value>,
) -> Result<String, oblikovati_foundation::DomainError> {
    let req = EditFeatureArgs {
        id: id.0,
        scalars,
        args: JsonValue(args),
        ..EditFeatureArgs::default()
    };
    let payload = serde_json::to_string(&req).unwrap();
    PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &payload)
}

fn sc(index: i64, value: &str) -> ScalarEdit {
    let owned = value.to_owned();
    ScalarEdit {
        index,
        value: owned,
    }
}

fn circle_sketch(base: u64, radius: f64) -> Sketch2D {
    let raw = json!({
        "version": 5,
        "points": [{"id": base + 1, "position": [0.0, 0.0]}],
        "lines": [],
        "circles": [{"id": base + 2, "center": base + 1, "radius": radius}],
        "arcs": [], "constraints": [],
        "entity_order": [base + 1, base + 2],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    let recipe = serde_json::from_value(raw).unwrap();
    Sketch2D::from_recipe(&recipe).unwrap()
}

fn box_doc() -> (
    PartDocument,
    PartEvaluationService,
    FeatureId,
    Vec<u8>,
    Vec<u8>,
) {
    let mut doc = part_doc(961, "R15Box");
    let mut eval = PartEvaluationService::new();
    let (sketch, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk = doc.add_sketch("S1", xy_at_z(0.0), sketch).unwrap();
    let def = PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap();
    let fid = doc.append_feature("Base", def).unwrap();
    let ev = eval.evaluate(&mut doc).unwrap();
    let body = ev.body_reference_key(fid).unwrap();
    let hit = ev
        .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap();
    (doc, eval, fid, body, hit.face_key)
}

fn loft_sections(doc: &mut PartDocument) -> ([SketchLoftSection; 2], SketchLoftCenterLine) {
    let s1 = doc
        .add_sketch("S1", xy_at_z(0.0), circle_sketch(10, 1.0))
        .unwrap();
    let s2 = doc
        .add_sketch("S2", xy_at_z(3.0), circle_sketch(20, 1.5))
        .unwrap();
    let s3 = doc
        .add_sketch("CL", xy_at_z(1.0), circle_sketch(30, 1.0))
        .unwrap();
    let sec = |sketch, id| SketchLoftSection {
        sketch,
        circle: SketchEntityId(id),
    };
    let cl = SketchLoftCenterLine {
        sketch: s3,
        line: SketchEntityId(32),
    };
    ([sec(s1, 12), sec(s2, 22)], cl)
}

fn loft_doc(with_centerline: bool) -> (PartDocument, PartEvaluationService, FeatureId) {
    let mut doc = part_doc(960, "LoftR15");
    let eval = PartEvaluationService::new();
    let (sections, cl) = loft_sections(&mut doc);
    let recipe = SketchLoftRecipe {
        sections,
        output: SketchLoftOutput::Solid,
        center_line: with_centerline.then_some(cl),
        placed: with_centerline.then(|| SketchLoftPlacedSection::new(0.5, 1.4).unwrap()),
        takeoff: None,
    };
    let def = PartFeatureDefinition::SketchLoft(Box::new(
        SketchLoftDefinition::from_recipe(recipe).unwrap(),
    ));
    let fid = doc.append_feature("L1", def).unwrap();
    (doc, eval, fid)
}

#[test]
fn loft_panel_edit_handles_solid_unchanged_output_and_centerline_scale() {
    let (mut doc, mut eval, fid) = loft_doc(false);
    let panel = Some(json!({ "panelEdit": true }));
    let s = Some(vec![sc(0, "1.0"), sc(1, "0.5")]);
    assert!(dispatch_edit(&mut doc, &mut eval, fid, s, panel.clone()).is_ok());
    let (mut cdoc, mut ceval, cfid) = loft_doc(true);
    let cs = Some(vec![sc(0, "1.0"), sc(1, "0.65")]);
    assert!(dispatch_edit(&mut cdoc, &mut ceval, cfid, cs, panel).is_ok());
    let def = cdoc.features().get(cfid).unwrap().definition();
    let PartFeatureDefinition::SketchLoft(d) = def else {
        panic!("expected SketchLoft");
    };
    let placed = d.recipe().placed.unwrap();
    assert!((placed.position - 0.65).abs() < 1e-9);
    assert!((placed.area_scale - 1.4).abs() < 1e-9);
}

#[test]
fn loft_tool_rejects_placed_position_at_or_above_one() {
    let mut tool = PartFeatureSlice::new(PartFeatureKind::Loft)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let bad_one = tool.on_panel_edit("placed_position", PanelValue::Expression("1.0".into()));
    assert!(matches!(bad_one, ToolStepOutcome::Rejected { .. }));
    assert!(!tool.panel_spec().is_valid());
    let bad_hi = tool.on_panel_edit("placed_position", PanelValue::Expression("1.5".into()));
    assert!(matches!(bad_hi, ToolStepOutcome::Rejected { .. }));
    let ok = tool.on_panel_edit("placed_position", PanelValue::Expression("0.5".into()));
    assert!(matches!(ok, ToolStepOutcome::Continue { .. }));
}

#[test]
fn draft_tool_rejects_non_positive_angle_and_accepts_positive_angle() {
    let mut tool = PartFeatureSlice::new(PartFeatureKind::Draft)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let zero = tool.on_panel_edit("angle", PanelValue::Expression("0 deg".into()));
    assert!(matches!(zero, ToolStepOutcome::Rejected { .. }));
    let neg = tool.on_panel_edit("angle", PanelValue::Expression("-2 deg".into()));
    assert!(matches!(neg, ToolStepOutcome::Rejected { .. }));
    let ok = tool.on_panel_edit("angle", PanelValue::Expression("5 deg".into()));
    assert!(matches!(ok, ToolStepOutcome::Continue { .. }));
}

#[test]
fn rectangular_pattern_rejects_non_positive_spacing2_when_count2_gt_one() {
    let mut tool = PartFeatureSlice::new(PartFeatureKind::RectangularPattern)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let ok_1d = tool.on_panel_edit("spacing2", PanelValue::Expression("0 mm".into()));
    assert!(matches!(ok_1d, ToolStepOutcome::Continue { .. }));
    let _ = tool.on_panel_edit("count2", PanelValue::Expression("2".into()));
    assert!(!tool.panel_spec().is_valid());
    let bad_2d = tool.on_panel_edit("spacing2", PanelValue::Expression("0 mm".into()));
    assert!(matches!(bad_2d, ToolStepOutcome::Rejected { .. }));
    let ok_2d = tool.on_panel_edit("spacing2", PanelValue::Expression("12 mm".into()));
    assert!(matches!(ok_2d, ToolStepOutcome::Continue { .. }));
}

fn rect_pattern_doc() -> (PartDocument, PartEvaluationService, FeatureId) {
    let (mut doc, eval, base_id, _, _) = box_doc();
    let recipe = RectangularPatternRecipe {
        version: 1,
        sources: vec![base_id],
        counts: [2, 1],
        steps: [[2.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options: RectangularPatternOptions::default(),
    };
    let rp = RectangularPatternDefinition::from_parts(recipe).unwrap();
    let fid = doc
        .append_feature(
            "RP1",
            PartFeatureDefinition::RectangularPattern(Box::new(rp)),
        )
        .unwrap();
    (doc, eval, fid)
}

#[test]
fn rectangular_pattern_apply_edit_rejects_bad_spacing2_and_empty_scalars() {
    let (mut doc, mut eval, fid) = rect_pattern_doc();
    let bad_idx = Some(vec![sc(9, "1.0")]);
    let idx_err = dispatch_edit(&mut doc, &mut eval, fid, bad_idx, None).unwrap_err();
    assert!(idx_err.to_string().contains("index: 9"));
    let bad = Some(vec![sc(2, "0.0"), sc(3, "2")]);
    let sp_err = dispatch_edit(&mut doc, &mut eval, fid, bad, None).unwrap_err();
    assert!(sp_err.to_string().contains("spacing2=0"));
}

fn hole_to_surface_doc() -> (PartDocument, PartEvaluationService, FeatureId) {
    let (mut doc, eval, _, body, face) = box_doc();
    let extent = HoleExtent::ToSurface(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xy));
    let recipe = HoleRecipe {
        version: 2,
        body,
        face,
        position: HolePosition::FaceCentroid,
        diameter: DatumLength::Constant(0.6),
        extent,
        options: HoleOptions::default(),
    };
    let def = HoleDefinition::from_recipe(recipe).unwrap();
    let fid = doc
        .append_feature("H1", PartFeatureDefinition::Hole(Box::new(def)))
        .unwrap();
    (doc, eval, fid)
}

#[test]
fn hole_edit_switches_between_to_surface_through_all_and_distance() {
    let (mut doc, mut eval, fid) = hole_to_surface_doc();
    let s = Some(vec![sc(0, "0.8")]);
    let thru = Some(json!({ "termination": "ThroughAll" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, s.clone(), thru).is_ok());
    let surf = Some(json!({
        "termination": "ToSurface",
        "termination_surface": "origin/plane/xy"
    }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, s, surf).is_ok());
    let sd = Some(vec![sc(0, "0.8"), sc(1, "2.5")]);
    let dist = Some(json!({ "termination": "Distance" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, sd, dist).is_ok());
    let PartFeatureDefinition::Hole(h) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected Hole");
    };
    assert_eq!(
        h.recipe().extent,
        HoleExtent::Distance(DatumLength::Constant(2.5))
    );
}

fn sweep_curve(id: u64) -> SketchDirectedCurve {
    let curve = SketchEntityId(id);
    SketchDirectedCurve {
        curve,
        reversed: false,
    }
}

fn sweep_with_box() -> (PartDocument, PartEvaluationService, FeatureId) {
    let (mut doc, eval, _, _, _) = box_doc();
    let c1 = circle_sketch(30, 0.5);
    let c2 = circle_sketch(40, 0.5);
    let s1 = doc.add_sketch("SP1", xy_at_z(0.0), c1).unwrap();
    let s2 = doc.add_sketch("SP2", xy_at_z(1.0), c2).unwrap();
    let prof = SketchPrismSelection {
        outer: vec![sweep_curve(32)],
        holes: Vec::new(),
    };
    let ang = |d: f64| DatumAngle::constant(d.to_radians()).unwrap();
    let sw = SketchSweepDefinition::new(s1, prof, s2, vec![sweep_curve(42)])
        .unwrap()
        .with_taper(ang(5.0))
        .unwrap()
        .with_twist(ang(15.0))
        .unwrap();
    let def = PartFeatureDefinition::SketchSweep(Box::new(sw));
    let fid = doc.append_feature("Sw1", def).unwrap();
    (doc, eval, fid)
}

#[test]
fn sweep_edit_handles_fixed_orientation() {
    let (mut doc, mut eval, fid) = sweep_with_box();
    let s = Some(vec![sc(0, "15.0"), sc(1, "5.0")]);
    let fixed = Some(json!({ "orientation": "Fixed" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, s, fixed).is_ok());
    let bad = Some(vec![sc(0, "10.0")]);
    assert!(dispatch_edit(&mut doc, &mut eval, fid, bad, None).is_err());
    let zero = Some(vec![sc(0, "0.0"), sc(1, "0.0")]);
    assert!(dispatch_edit(&mut doc, &mut eval, fid, zero, None).is_ok());
}

#[test]
fn sweep_edit_handles_boolean_modes() {
    let (mut doc, mut eval, fid) = sweep_with_box();
    let z = Some(vec![sc(0, "0.0"), sc(1, "0.0")]);
    let join = Some(json!({ "boolean": "Join" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, z.clone(), join).is_ok());
    let cut = Some(json!({ "boolean": "Cut" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, z.clone(), cut).is_ok());
    let def = doc.features().get(fid).unwrap().definition();
    let PartFeatureDefinition::SketchSweep(sw) = def else {
        panic!("expected SketchSweep");
    };
    let op = sw.boolean_target().map(|(op, _, _)| op);
    assert_eq!(op, Some(PrismBoolean::Cut));
    let bad = Some(json!({ "boolean": "Intersect" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, z, bad).is_err());
}

fn direct_edit_doc() -> (PartDocument, PartEvaluationService, FeatureId) {
    let (mut doc, eval, _, body, _) = box_doc();
    let kind = DirectEditOperationKind::Scale {
        mode: DirectEditScaleMode::Uniform,
        uniform: 1.2,
        factors: [1.2; 3],
    };
    let op = DirectEditOperation {
        name: "Scale1".into(),
        kind,
    };
    let de = DirectEditDefinition::new(body, vec![op]).unwrap();
    let fid = doc
        .append_feature("DE1", PartFeatureDefinition::DirectEdit(Box::new(de)))
        .unwrap();
    (doc, eval, fid)
}

#[test]
fn direct_edit_handles_delete_mode_and_mode_switching() {
    let (mut doc, mut eval, fid) = direct_edit_doc();
    let s0 = Some(vec![sc(0, "0.0")]);
    let del = Some(json!({ "mode": "Delete" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, s0.clone(), del).is_ok());
    assert!(dispatch_edit(&mut doc, &mut eval, fid, s0, None).is_err());
    let PartFeatureDefinition::DirectEdit(d) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected DirectEdit");
    };
    assert_eq!(d.operations()[0].kind.mode(), DirectEditMode::Delete);
}

#[test]
fn mirror_edit_handles_operation_and_mode_without_scalars() {
    let (mut doc, mut eval, base_id, _, _) = box_doc();
    let recipe = MirrorRecipe::v1_features(vec![base_id], [0.0; 3], [1.0, 0.0, 0.0]);
    let def = PartFeatureDefinition::Mirror(Box::new(MirrorDefinition::new(recipe).unwrap()));
    let fid = doc.append_feature("Mir1", def).unwrap();
    let args = Some(json!({ "mode": "Solid", "operation": "Join" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, None, args).is_ok());
    let PartFeatureDefinition::Mirror(m) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected Mirror");
    };
    assert_eq!(m.recipe().mode, MirrorMode::Solid);
    assert_eq!(m.recipe().solid_operation, MirrorSolidOperation::Join);
    let back = Some(json!({ "mode": "Features" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, None, back).is_ok());
}
