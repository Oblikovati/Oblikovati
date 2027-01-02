// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the four forms of Equation Curve (#4430).

use super::*;
use crate::slices::{
    SketchToolSlice, tool_panel::build_tool_panel, tool_session::SketchInteractiveTool,
};
use oblikovati_command_core::{
    InteractiveTool, PanelValue, ToolLaunchMode, ToolPick, ToolStepOutcome,
};

pub(super) fn sheet() -> ParameterSheet {
    ParameterSheet::new(Default::default())
}

pub(super) fn tool(edits: &[(&str, &str)]) -> SketchInteractiveTool {
    let mut tool =
        SketchInteractiveTool::new(SketchToolKind::EquationCurve, ToolLaunchMode::Create);
    for (id, value) in edits {
        let step = tool.on_panel_edit(id, PanelValue::Text((*value).into()));
        assert!(
            !matches!(step, ToolStepOutcome::Rejected { .. }),
            "{id}: {step:?}"
        );
    }
    tool
}

pub(super) fn recipe(edits: &[(&str, &str)]) -> SketchToolRecipe {
    tool(edits).recipe
}

/// Give OK to the tool in `sketch`.
pub(super) fn place(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<SketchEntityId, DomainError> {
    let mut ids = RecipeIdAllocator::default();
    let used = sketch.entity_ids().iter().map(|id| id.0).max();
    ids.reserve_through(used.unwrap_or(0));
    let mut ctx = SketchEvalContext {
        sketch,
        parameters: &sheet(),
        ids: &mut ids,
        inference: None,
        fillet_anchor: None,
    };
    Ok(place_equation(recipe, &mut ctx)?.entities[0])
}

pub(super) const CIRCLE: [(&str, &str); 3] = [(FORM, "Explicit"), (SYSTEM, "Polar"), (FIRST, "5")];

#[test]
fn each_form_has_its_own_inputs_and_first_values() {
    let shown = |edits: &[(&str, &str)]| -> Vec<(String, String)> {
        let controls = equation_controls(&recipe(edits)).unwrap().into_iter();
        let input = |control| match control {
            PanelControlSpec::TextInput { label, value, .. } => Some((label, value)),
            _ => None,
        };
        controls.filter_map(input).collect()
    };
    let wanted = |rows: &[(&str, &str)]| -> Vec<(String, String)> {
        rows.iter()
            .map(|(a, b)| ((*a).into(), (*b).into()))
            .collect()
    };
    let start = [("x(t)", "0"), ("y(t)", "0"), ("tmin", "0"), ("tmax", "1")];
    assert_eq!(shown(&[]), wanted(&start));
    let polar = [("r(a)", "0"), ("amin", "0"), ("amax", "360deg")];
    assert_eq!(shown(&CIRCLE[..2]), wanted(&polar));
    let back = [CIRCLE[0], CIRCLE[1], CIRCLE[2], (SYSTEM, "Cartesian")];
    let explicit = [("y(x)", "0"), ("xmin", "0"), ("xmax", "1")];
    assert_eq!(shown(&back), wanted(&explicit));
}

#[test]
fn an_unknown_form_is_refused_and_other_tools_have_no_form() {
    let mut open = tool(&[]);
    let step = open.on_panel_edit(FORM, PanelValue::Choice("Implicit".into()));
    assert!(matches!(step, ToolStepOutcome::Rejected { .. }));
    let line = SketchToolRecipe::new(SketchToolKind::Line);
    assert!(equation_controls(&line).is_none() && equation_check(&line, &sheet()).is_none());
}

#[test]
fn a_wrong_value_names_its_field() {
    let refused = |edits: &[(&str, &str)]| refused_equation(&recipe(edits), &sheet());
    assert_eq!(
        refused(&[]),
        Some(EQUATION),
        "zero in both equations gives no curve"
    );
    assert_eq!(refused(&[(FIRST, "t*")]), Some(FIRST));
    assert_eq!(refused(&[(FIRST, "t"), (SECOND, "90*")]), Some(SECOND));
    assert_eq!(refused(&[(FIRST, "t"), (MINIMUM, "2")]), Some(MAXIMUM));
    let low = [(FIRST, "t"), (MAXIMUM, "0")];
    assert_eq!(refused(&low), Some(MINIMUM), "the user changed the maximum");
    assert_eq!(refused(&[(FIRST, "t"), (SECOND, "t*t")]), None);
}

#[test]
fn wrong_units_and_a_constant_give_a_reason() {
    let slice = SketchToolSlice::new(SketchToolKind::EquationCurve);
    let reason = |edits: &[(&str, &str)]| {
        let values = tool(edits).commit_values();
        let pick = ToolPick::Point2D([0.0; 2]);
        match slice.check_pick(&values, &pick, &Sketch2D::default(), &sheet()) {
            SketchPickCheck::Refused { reason, .. } => reason,
            _ => None,
        }
    };
    let units = reason(&[(FORM, "Explicit"), (FIRST, "x*x")]).unwrap();
    assert!(
        units.contains("y(x)") && units.contains("length"),
        "{units}"
    );
    let constant = [(SYSTEM, "Polar"), (FIRST, "1"), (SECOND, "90")];
    assert!(reason(&constant).unwrap().contains("vary"));
    assert_eq!(reason(&[]), None, "the first zeros are not an error");
    assert_eq!(reason(&CIRCLE), None);
}

#[test]
fn the_preview_and_the_tool_have_the_same_curve() {
    let circle = recipe(&CIRCLE);
    let (sketch, ids) = equation_preview(&circle, &sheet()).unwrap();
    let curve = sketch.equation_curve(ids[0]).unwrap();
    let on_circle = |at: &[f64; 2]| (at[0].hypot(at[1]) - 0.5).abs() < 1.0e-9; // tol:test
    assert!(curve.samples.iter().all(on_circle), "{:?}", curve.samples);
    let mut drawn = Sketch2D::default();
    let made = place(&circle, &mut drawn).unwrap();
    let placed = drawn.equation_curve(made).unwrap();
    assert_eq!(placed.samples, curve.samples);
    assert_eq!((&*placed.expr_a, &*placed.min_expr), ("5 mm", "0 deg"));
    let empty = recipe(&[(FIRST, "t"), (MAXIMUM, "0")]);
    assert!(equation_preview(&empty, &sheet()).is_none());
    assert!(place(&empty, &mut drawn).is_err());
}

#[test]
fn the_panel_of_an_explicit_curve_has_one_equation() {
    let spec = build_tool_panel(&recipe(&CIRCLE));
    let controls = spec.sections[0].controls.iter();
    let ids: Vec<_> = controls.map(|it| it.id().to_owned()).collect();
    assert_eq!(
        ids,
        [
            FORM,
            SYSTEM,
            FIRST,
            MINIMUM,
            MAXIMUM,
            "units",
            "transform",
            "construction"
        ]
    );
}
