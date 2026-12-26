// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `PartInteractiveTool` positivity checks, parameter factories, and slice errors.

use crate::{
    PartDocument, PartEvaluationService, PartFeatureDefinition, PartFeatureKind, PartFeatureSlice,
};
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, FeatureSlice, PanelControlSpec, PanelValue, ToolLaunchMode,
    ToolStepOutcome,
};
use oblikovati_foundation::{Dimension, DocumentId, FeatureId, Quantity, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;

fn make_tool(kind: PartFeatureKind) -> Box<dyn oblikovati_command_core::InteractiveTool> {
    PartFeatureSlice::new(kind).start_tool_with_parameters(
        ToolLaunchMode::Create,
        ParameterSheet::new(UnitsOfMeasure::default()),
    )
}

#[test]
fn circular_pattern_rejects_non_positive_count_and_disables_ok() {
    let mut tool = make_tool(PartFeatureKind::CircularPattern);
    let _ = tool.on_panel_edit("sources", PanelValue::Selection(vec!["feature:1".into()]));
    let _ = tool.on_panel_edit("axis", PanelValue::Selection(vec!["axis:z".into()]));
    assert!(tool.panel_spec().is_valid());
    assert!(matches!(
        tool.on_panel_edit("count", PanelValue::Expression("0".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(!tool.panel_spec().is_valid());
    assert!(matches!(
        tool.on_panel_edit("count", PanelValue::Expression("-3".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(!tool.panel_spec().is_valid());
    assert!(matches!(
        tool.on_panel_edit("count", PanelValue::Expression("4".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(tool.panel_spec().is_valid());
}

#[test]
fn rectangular_pattern_rejects_non_positive_secondary_quantities() {
    let mut tool = make_tool(PartFeatureKind::RectangularPattern);
    let _ = tool.on_panel_edit("sources", PanelValue::Selection(vec!["feature:1".into()]));
    for (field, bad) in [("count1", "0"), ("count2", "-1")] {
        assert!(matches!(
            tool.on_panel_edit(field, PanelValue::Expression(bad.into())),
            ToolStepOutcome::Rejected { .. }
        ));
        assert!(!tool.panel_spec().is_valid(), "{field}={bad} must fail");
    }
    let _ = tool.on_panel_edit("spacing1", PanelValue::Expression("10 mm".into()));
    let _ = tool.on_panel_edit("count1", PanelValue::Expression("3".into()));
    let _ = tool.on_panel_edit("count2", PanelValue::Expression("1".into()));
    let _ = tool.on_panel_edit("spacing2", PanelValue::Expression("0 cm".into()));
    assert!(tool.panel_spec().is_valid());
}

#[test]
fn hole_rejects_non_positive_depth_and_disables_ok() {
    let mut tool = make_tool(PartFeatureKind::Hole);
    let _ = tool.on_panel_edit("placement", PanelValue::Selection(vec!["face:1".into()]));
    let _ = tool.on_panel_edit("termination", PanelValue::Choice("Distance".into()));
    assert!(tool.panel_spec().is_valid());
    assert!(matches!(
        tool.on_panel_edit("depth", PanelValue::Expression("0 mm".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(!tool.panel_spec().is_valid());
    assert!(matches!(
        tool.on_panel_edit("depth", PanelValue::Expression("-4 mm".into())),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(!tool.panel_spec().is_valid());
}

#[test]
fn register_tool_factories_with_parameters_binds_live_sheet() {
    let mut catalog = CommandCatalog::new();
    PartFeatureSlice::register_slices(&mut catalog).expect("register slices");
    let mut repl = CommandRepl::new(catalog);
    let mut doc = PartDocument::new(DocumentId::new(1).expect("doc id"), "ParamPart");
    let (_, name, _) = doc.add_model_parameter("15 mm").expect("add model param");
    let sheet = doc.parameters().clone();
    PartFeatureSlice::register_tool_factories_with_parameters(&mut repl, move || sheet.clone());
    let res = repl.submit(&oblikovati_api::wire::SubmitCommandLineArgs {
        line: "EXTRUDE".into(),
    });
    assert!(res.awaiting, "EXTRUDE should start active tool: {res:?}");
    let edit = repl.apply_panel_edit("distance", PanelValue::Expression(name));
    assert!(edit.error.is_empty(), "live param must resolve: {edit:?}");
}

#[test]
fn evaluate_part_slice_mismatch_quotes_offending_recipe_kind() {
    let mut doc = PartDocument::new(DocumentId::new(1).expect("doc id"), "Part1");
    let mut eval = PartEvaluationService::new();
    let recipe =
        PartFeatureDefinition::work_plane_offset_from_plane(crate::feature::FeatureId(1), 1.0);
    let fid = FeatureId::new(1).expect("fid");
    let slice = PartFeatureSlice::new(PartFeatureKind::Extrude);
    let err = slice
        .evaluate(fid, &recipe, &mut (&mut doc, &mut eval))
        .into_option()
        .expect("provided")
        .err()
        .expect("mismatched recipe kind must fail");
    let msg = err.to_string();
    assert!(msg.contains("WorkPlaneOffset"), "got: {msg}");
    assert!(msg.contains("Extrude"), "got: {msg}");
}

#[test]
fn quantity_panel_value_preserves_canonical_unit_in_panel_spec() {
    let mut tool = make_tool(PartFeatureKind::Extrude);
    let outcome = tool.on_panel_edit(
        "distance",
        PanelValue::Quantity(Quantity::new(2.5, Dimension::Length)),
    );
    assert!(matches!(outcome, ToolStepOutcome::Continue { .. }));
    let spec = tool.panel_spec();
    let expr = spec
        .sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::QuantityInput { id, expression, .. } if id == "distance" => {
                Some(expression.as_str())
            }
            _ => None,
        });
    assert_eq!(expr, Some("2.5 cm"));
}

fn scalar_edits(pairs: &[(i64, &str)]) -> Option<Vec<oblikovati_api::wire::ScalarEdit>> {
    let map = |&(index, v): &(i64, &str)| oblikovati_api::wire::ScalarEdit {
        index,
        value: v.into(),
    };
    Some(pairs.iter().map(map).collect())
}

fn dispatch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: u64,
    scalars: &[(i64, &str)],
    args: Option<serde_json::Value>,
) {
    let req = oblikovati_api::wire::EditFeatureArgs {
        id,
        scalars: scalar_edits(scalars),
        args: oblikovati_api::json::JsonValue(args),
        ..Default::default()
    };
    let raw = serde_json::to_string(&req).unwrap();
    let m = oblikovati_api::wire::METHOD_FEATURES_EDIT;
    let _ = PartFeatureSlice::dispatch_wire(doc, eval, m, &raw).unwrap();
}

#[test]
fn rectangular_pattern_1d_edit_hydrates_and_applies_all_four_scalars() {
    let (mut doc, mut eval, base_id, _, _) = super::edit_tests::doc_with_box();
    let def =
        PartFeatureDefinition::rectangular_pattern_solid(base_id, 3, [2.0, 0.0, 0.0]).unwrap();
    let fid = doc.append_feature("RPat1", def).unwrap();
    let tool = PartFeatureSlice::edit_tool(&doc, FeatureId::new(fid.0).unwrap()).unwrap();
    assert!(tool.panel_spec().is_valid());
    let edits = [(0, "2.5"), (1, "4"), (2, "1.5"), (3, "2")];
    dispatch_edit(&mut doc, &mut eval, fid.0, &edits, None);
    let PartFeatureDefinition::RectangularPattern(r) =
        doc.features().get(fid).unwrap().definition()
    else {
        panic!("expected RectangularPattern");
    };
    assert_eq!(r.recipe().counts, [4, 2]);
    assert!((r.recipe().steps[1][1] - 1.5).abs() < 1e-9);
}

fn sample_through_all_hole(body: Vec<u8>, face: Vec<u8>) -> PartFeatureDefinition {
    use crate::feature::hole::{HoleDefinition, HoleExtent, HoleOptions, HolePosition, HoleRecipe};
    let hole = HoleDefinition::from_recipe(HoleRecipe {
        version: 1,
        body,
        face,
        position: HolePosition::FaceCentroid,
        diameter: crate::feature::work_geometry::DatumLength::Constant(0.6),
        extent: HoleExtent::ThroughAll,
        options: HoleOptions::default(),
    })
    .unwrap();
    PartFeatureDefinition::Hole(Box::new(hole))
}

#[test]
fn hole_through_all_edit_preserves_through_all_extent() {
    let (mut doc, mut eval, _, body, face) = super::edit_tests::doc_with_box();
    let fid = doc
        .append_feature("Hole1", sample_through_all_hole(body, face))
        .unwrap();
    let args = Some(serde_json::json!({ "termination": "ThroughAll" }));
    dispatch_edit(&mut doc, &mut eval, fid.0, &[(0, "0.8"), (1, "1.0")], args);
    let PartFeatureDefinition::Hole(h) = doc.features().get(fid).unwrap().definition() else {
        panic!("expected Hole");
    };
    assert_eq!(
        h.recipe().extent,
        crate::feature::hole::HoleExtent::ThroughAll
    );
}

fn sample_direct_move(body: Vec<u8>) -> PartFeatureDefinition {
    use crate::feature::direct_edit::{
        DirectEditDefinition, DirectEditOperation, DirectEditOperationKind,
        DirectEditSelectionFilter,
    };
    let op = DirectEditOperation {
        name: "Move1".into(),
        kind: DirectEditOperationKind::Move {
            filter: DirectEditSelectionFilter::Solids,
            faces: Vec::new(),
            translation: [1.0, 0.0, 0.0],
        },
    };
    PartFeatureDefinition::DirectEdit(Box::new(DirectEditDefinition::new(body, vec![op]).unwrap()))
}

#[test]
fn direct_edit_move_hydration_validates_and_scale_requires_positive() {
    let (mut doc, _, _, body, _) = super::edit_tests::doc_with_box();
    let fid = doc.append_feature("DE1", sample_direct_move(body)).unwrap();
    let tool = PartFeatureSlice::edit_tool(&doc, FeatureId::new(fid.0).unwrap()).unwrap();
    assert!(
        tool.panel_spec().is_valid(),
        "Move hydration must pass P006"
    );
    let mut scale_tool = make_tool(PartFeatureKind::DirectEdit);
    let _ = scale_tool.on_panel_edit("target", PanelValue::Selection(vec!["body:1".into()]));
    assert!(matches!(
        scale_tool.on_panel_edit("scale", PanelValue::Expression("0".into())),
        ToolStepOutcome::Rejected { .. }
    ));
}

fn sample_sweep_sketches(
    doc: &mut PartDocument,
) -> (
    oblikovati_sketch::DocumentSketchId,
    oblikovati_sketch::DocumentSketchId,
) {
    let sk1 = doc
        .add_sketch(
            "P1",
            super::edit_tests::xy(0.0),
            super::edit_tests::circle(10, 1.0),
        )
        .unwrap();
    let sk2 = doc
        .add_sketch(
            "P2",
            super::edit_tests::xy(1.0),
            super::edit_tests::circle(20, 1.0),
        )
        .unwrap();
    (sk1, sk2)
}

fn sample_sweep_def(doc: &mut PartDocument) -> PartFeatureDefinition {
    use crate::feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection};
    use crate::feature::sketch_sweep::SketchSweepDefinition;
    use crate::feature::work_geometry::DatumAngle;
    let (sk1, sk2) = sample_sweep_sketches(doc);
    let curve = |id| SketchDirectedCurve {
        curve: crate::sketch::SketchEntityId(id),
        reversed: false,
    };
    let prof = SketchPrismSelection {
        outer: vec![curve(12)],
        holes: Vec::new(),
    };
    let ang = |d: f64| DatumAngle::constant(d.to_radians()).unwrap();
    let def = SketchSweepDefinition::new(sk1, prof, sk2, vec![curve(22)])
        .unwrap()
        .with_taper(ang(5.0))
        .unwrap()
        .with_twist(ang(15.0))
        .unwrap();
    PartFeatureDefinition::SketchSweep(Box::new(def))
}

#[test]
fn sweep_scalars_include_twist_and_taper() {
    use oblikovati_api::wire::{FeatureDetailResult, METHOD_FEATURES_GET};
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Sweep");
    let mut eval = PartEvaluationService::new();
    let def = sample_sweep_def(&mut doc);
    let fid = doc.append_feature("Sw1", def).unwrap();
    let req = serde_json::json!({ "id": fid.0 }).to_string();
    let raw =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_GET, &req).unwrap();
    let got: FeatureDetailResult = serde_json::from_str(&raw).unwrap();
    let scalars = got.feature.scalars.unwrap();
    assert_eq!(scalars.len(), 2);
    assert_eq!(scalars[1].label, "Taper");
}

#[test]
fn a_tool_needs_only_the_selections_of_its_panel() {
    let mut derive = make_tool(PartFeatureKind::DerivedPart);
    let path = oblikovati_command_core::CommandToken::Keyword("parts/Base.opd".into());
    assert!(matches!(
        derive.on_enter(),
        ToolStepOutcome::Rejected { .. }
    ));
    let _ = derive.on_command_token(&path);
    let source = derive.commit_values().get("source").cloned();
    assert_eq!(source, Some(PanelValue::Text("parts/Base.opd".into())));
    assert!(!matches!(
        derive.on_enter(),
        ToolStepOutcome::Rejected { .. }
    ));

    // An envelope for each body needs no selection.
    let mut simplify = make_tool(PartFeatureKind::Simplify);
    let each = PanelValue::Choice("Each Top-Level Component".into());
    let _ = simplify.on_panel_edit("envelope", each);
    assert!(!matches!(
        simplify.on_enter(),
        ToolStepOutcome::Rejected { .. }
    ));
}
