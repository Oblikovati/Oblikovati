// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Round 16 edit fixes (DirectEdit, Hole, Sweep, Loft, Mirror).

use super::edit_support::{part_doc, rect_sketch, xy_at_z};
use crate::{
    PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice,
    feature::{
        FeatureId,
        direct_edit::{
            DirectEditDefinition, DirectEditOperation, DirectEditOperationKind,
            DirectEditSelectionFilter,
        },
        hole::{
            HoleDefinition, HoleExtent, HoleOptions, HolePosition, HoleRecipe,
            HoleTerminationSurface,
        },
        mirror::{MirrorDefinition, MirrorOriginPlane, MirrorPlaneRef, MirrorRecipe},
        part::PartFeatureDefinition,
        sketch_loft::{
            SketchLoftCenterLine, SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe,
            SketchLoftSection,
        },
        work_geometry::DatumLength,
    },
};
use oblikovati_api::{
    json::JsonValue,
    wire::{EditFeatureArgs, METHOD_FEATURES_EDIT, ScalarEdit},
};
use oblikovati_command_core::{
    CommandSlice, CommandToken, PanelControlSpec, PanelValue, ToolLaunchMode, ToolStepOutcome,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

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

fn box_with_plane() -> (PartDocument, PartEvaluationService, FeatureId, FeatureId) {
    let mut doc = part_doc(962, "R16Box");
    let eval = PartEvaluationService::new();
    let (sketch, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk = doc.add_sketch("S1", xy_at_z(0.0), sketch).unwrap();
    let def = PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap();
    let base_id = doc.append_feature("Base", def).unwrap();
    let plane =
        SketchPlane::from_origin_normal([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], Default::default())
            .unwrap();
    let wp_id = doc
        .append_feature("OffsetX1", PartFeatureDefinition::work_plane_fixed(plane))
        .unwrap();
    (doc, eval, base_id, wp_id)
}

fn direct_edit_move_doc() -> (PartDocument, PartEvaluationService, FeatureId) {
    let (mut doc, mut eval, base_id, _) = box_with_plane();
    let body = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(base_id)
        .unwrap();
    let op = DirectEditOperation {
        name: "Move1".into(),
        kind: DirectEditOperationKind::Move {
            filter: DirectEditSelectionFilter::Solids,
            faces: Vec::new(),
            translation: [1.0, 0.0, 0.0],
        },
    };
    let de = DirectEditDefinition::new(body, vec![op]).unwrap();
    let fid = doc
        .append_feature("DE1", PartFeatureDefinition::DirectEdit(Box::new(de)))
        .unwrap();
    (doc, eval, fid)
}

#[test]
fn a_typed_number_goes_to_the_field_of_the_direct_edit_mode() {
    let (doc, _, fid) = direct_edit_move_doc();
    let id = oblikovati_foundation::FeatureId::new(fid.0).unwrap();
    let mut tool = PartFeatureSlice::edit_tool(&doc, id).unwrap();
    for (mode, field) in [
        ("Scale", "scale"),
        ("Rotate", "angle"),
        ("Move", "distance"),
    ] {
        let out = tool.on_panel_edit("mode", PanelValue::Choice(mode.into()));
        assert!(matches!(out, ToolStepOutcome::Continue { .. }));
        tool.on_command_token(&CommandToken::Value(3.0));
        assert!(tool.panel_spec().is_valid(), "panel valid in {mode}");
        let got = tool.commit_values().get(field).cloned();
        assert_eq!(got, Some(PanelValue::Expression("3".into())), "{mode}");
    }
    tool.on_panel_edit("mode", PanelValue::Choice("Delete".into()));
    let out = tool.on_command_token(&CommandToken::Value(3.0));
    assert!(matches!(out, ToolStepOutcome::Rejected { .. }));
}

#[test]
fn an_api_edit_cannot_change_the_mode_of_a_direct_edit() {
    let (mut doc, mut eval, fid) = direct_edit_move_doc();
    let to_scale = Some(json!({ "mode": "Scale" }));
    let number = Some(vec![sc(0, "2.0")]);
    let error = dispatch_edit(&mut doc, &mut eval, fid, number.clone(), to_scale).unwrap_err();
    assert!(error.to_string().contains("mode \"Scale\""), "{error}");
    let same = Some(json!({ "mode": "Move" }));
    dispatch_edit(&mut doc, &mut eval, fid, number, same).unwrap();
    let other = Some(vec![sc(9, "1.0")]);
    let error = dispatch_edit(&mut doc, &mut eval, fid, other, None).unwrap_err();
    assert!(error.to_string().contains("index: 9"), "{error}");
}

fn plus_x_hole_doc() -> (PartDocument, PartEvaluationService, FeatureId, FeatureId) {
    let (mut doc, mut eval, base_id, wp_id) = box_with_plane();
    let ev = eval.evaluate(&mut doc).unwrap();
    let body = ev.body_reference_key(base_id).unwrap();
    let face = ev
        .pick_face([10.0, 2.0, 2.0], [-1.0, 0.0, 0.0])
        .unwrap()
        .unwrap()
        .face_key;
    let recipe = HoleRecipe {
        version: 1,
        body,
        face,
        position: HolePosition::FaceCentroid,
        diameter: DatumLength::Constant(0.6),
        extent: HoleExtent::ThroughAll,
        options: HoleOptions::default(),
    };
    let hole = PartFeatureDefinition::Hole(Box::new(HoleDefinition::from_recipe(recipe).unwrap()));
    let fid = doc.append_feature("H1", hole).unwrap();
    (doc, eval, fid, wp_id)
}

#[test]
fn hole_to_surface_resolves_custom_work_plane_on_plus_x_face() {
    let (mut doc, mut eval, fid, wp_id) = plus_x_hole_doc();
    let tag = format!("plane/{}", wp_id.0);
    let args = Some(json!({ "termination": "ToSurface", "termination_surface": tag }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, Some(vec![sc(0, "0.6")]), args).is_ok());
    assert!(eval.evaluate(&mut doc).is_ok());
    let PartFeatureDefinition::Hole(h) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected Hole");
    };
    let expected = HoleExtent::ToSurface(HoleTerminationSurface::WorkPlane(wp_id));
    assert_eq!(h.recipe().extent, expected);
    let id = oblikovati_foundation::FeatureId::new(fid.0).unwrap();
    let tool = PartFeatureSlice::edit_tool(&doc, id).unwrap();
    assert_eq!(
        tool.commit_values().get("termination_surface"),
        Some(&PanelValue::Selection(vec![format!("plane/{}", wp_id.0)]))
    );
    let bad = Some(json!({ "termination": "ToSurface", "termination_surface": "missing" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, Some(vec![sc(0, "0.6")]), bad).is_err());
}

#[test]
fn sweep_panel_boolean_choices_exclude_intersect() {
    let tool = PartFeatureSlice::new(PartFeatureKind::Sweep)
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let spec = tool.panel_spec();
    let opts = spec
        .sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::EnumChoice { id, options, .. } if id == "boolean" => Some(options),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        opts,
        &vec!["NewBody".to_string(), "Join".into(), "Cut".into()]
    );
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

fn plain_loft_doc(
    with_centerline: bool,
    surface: bool,
) -> (PartDocument, PartEvaluationService, FeatureId) {
    let mut doc = part_doc(963, "LoftR16");
    let (sections, cl) = loft_sections(&mut doc);
    let output = if surface {
        SketchLoftOutput::Surface
    } else {
        SketchLoftOutput::Solid
    };
    let recipe = SketchLoftRecipe {
        sections,
        output,
        center_line: with_centerline.then_some(cl),
        placed: None,
        takeoff: None,
    };
    let def = PartFeatureDefinition::SketchLoft(Box::new(
        SketchLoftDefinition::from_recipe(recipe).unwrap(),
    ));
    let fid = doc.append_feature("L1", def).unwrap();
    (doc, PartEvaluationService::new(), fid)
}

fn mirror_recipe(doc: &PartDocument, fid: FeatureId) -> MirrorRecipe {
    let PartFeatureDefinition::Mirror(m) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected Mirror");
    };
    m.recipe().clone()
}

#[test]
fn mirror_edit_supports_selector_only_sources_and_mirror_plane() {
    let (mut doc, mut eval, base_id, wp_id) = box_with_plane();
    let recipe = MirrorRecipe::v1_features(vec![base_id], [0.0; 3], [1.0, 0.0, 0.0]);
    let def = PartFeatureDefinition::Mirror(Box::new(MirrorDefinition::new(recipe).unwrap()));
    let fid = doc.append_feature("Mir1", def).unwrap();
    let xz = Some(json!({ "mirror_plane": "origin/plane/xz" }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, None, xz).is_ok());
    let expected_xz = Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xz));
    assert_eq!(mirror_recipe(&doc, fid).plane_ref, expected_xz);
    let wp = Some(json!({ "mirror_plane": format!("plane/{}", wp_id.0) }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, None, wp).is_ok());
    let src = Some(json!({ "sources": [format!("feature:{}", base_id.0)] }));
    assert!(dispatch_edit(&mut doc, &mut eval, fid, None, src).is_ok());
    let updated = mirror_recipe(&doc, fid);
    assert_eq!(updated.plane_ref, Some(MirrorPlaneRef::WorkPlane(wp_id)));
    assert_eq!(updated.sources, vec![base_id]);
}
