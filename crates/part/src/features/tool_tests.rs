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
    for (field, bad) in [("count1", "0"), ("count2", "-1"), ("spacing2", "0 mm")] {
        assert!(matches!(
            tool.on_panel_edit(field, PanelValue::Expression(bad.into())),
            ToolStepOutcome::Rejected { .. }
        ));
        assert!(!tool.panel_spec().is_valid(), "{field}={bad} must fail");
    }
    let _ = tool.on_panel_edit("count1", PanelValue::Expression("3".into()));
    let _ = tool.on_panel_edit("count2", PanelValue::Expression("2".into()));
    let _ = tool.on_panel_edit("spacing2", PanelValue::Expression("5 mm".into()));
    assert!(tool.panel_spec().is_valid());
}

#[test]
fn hole_rejects_non_positive_depth_and_disables_ok() {
    let mut tool = make_tool(PartFeatureKind::Hole);
    let _ = tool.on_panel_edit("placement", PanelValue::Selection(vec!["face:1".into()]));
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
