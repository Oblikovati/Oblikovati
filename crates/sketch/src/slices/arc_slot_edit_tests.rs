// SPDX-License-Identifier: GPL-2.0-only
//! The edit of a size of a drawn arc slot (#4430).

use super::{
    SketchConstraintSlice, SketchToolKind as Kind, SketchToolSlice, tool_recipe::SketchToolRecipe,
};
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::SolveOptions;

const SKETCH: DocumentSketchId = DocumentSketchId(1);

/// The slot, solved with a parameter for each of its typed sizes: 1, 2 and 3 in their order.
fn slot(
    kind: Kind,
    points: [&str; 3],
    typed: &[(&str, &str)],
) -> (DocumentSketches, ParameterSheet) {
    let mut recipe = SketchToolRecipe::new(kind);
    recipe.points = points.map(Into::into).to_vec();
    let fields = typed
        .iter()
        .map(|(id, value)| ((*id).into(), (*value).into()));
    recipe.fields.extend(fields);
    let mut parameters = ParameterSheet::new(UnitsOfMeasure::default());
    let mut geometry = Sketch2D::default();
    let mut ids = RecipeIdAllocator::default();
    let values = recipe.to_values();
    let tool = SketchToolSlice::new(kind);
    let made = tool.edit_sketch(&values, &mut geometry, &parameters, &mut ids, None);
    for (id, size) in (1..).zip(made.expect("an arc slot").1) {
        parameters
            .insert_expression(id, &format!("size{id}"), USER_PARAM, &size.expression)
            .unwrap();
        SketchConstraintSlice::add_dimension(&mut geometry, &size, 900 + id, id).unwrap();
    }
    let mut sketches = DocumentSketches::default();
    sketches
        .add(SKETCH, "Sketch1", SketchPlane::xy(), geometry)
        .unwrap();
    let sketches = solved(&sketches, &parameters).expect("the drawn slot");
    (sketches, parameters)
}

fn solved(
    sketches: &DocumentSketches,
    parameters: &ParameterSheet,
) -> Result<DocumentSketches, String> {
    let outcome = sketches.solve_pending(parameters, SolveOptions::default(), || false);
    for row in &outcome.report.reports {
        let result = row.result.as_ref().map_err(ToString::to_string)?;
        let end = result.numerical().termination;
        if end != oblikovati_solve::nonlinear::SolveTermination::Converged {
            return Err(format!("{end:?}"));
        }
    }
    Ok(outcome.candidate)
}

/// The center of each arc and its radius; the center arc of the slot is the last one.
fn arcs(sketches: &DocumentSketches) -> Vec<([f64; 2], f64)> {
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    let at = |id: SketchEntityId| geometry.point(id).unwrap().position;
    let arcs = geometry.arcs().iter();
    arcs.map(|arc| {
        let (center, start) = (at(arc.center), at(arc.start));
        let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
        (center, radius)
    })
    .collect()
}

const ROUNDED: f64 = 1.0e-6; // tol:test

fn assert_center_arc(sketches: &DocumentSketches, center: [f64; 2], end: [f64; 2]) {
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    let arc = geometry.arcs().last().expect("the center arc");
    for (id, place) in [(arc.center, center), (arc.end, end)] {
        let now = geometry.point(id).unwrap().position;
        let way = (now[0] - place[0]).hypot(now[1] - place[1]);
        assert!(
            way < ROUNDED,
            "point {id:?}: expected {place:?}, got {now:?}"
        );
    }
}

/// Slot-center-point-arc-22: the center and the start stay, and the end turns about the center.
#[test]
fn a_new_sweep_turns_the_end_about_the_center() {
    let sizes = [
        ("primary", "4 mm"),
        ("angle", "0 deg"),
        ("curve", "90 deg"),
        ("secondary", "3 mm"),
    ];
    let (sketches, mut parameters) = slot(Kind::SlotCenterPointArc, ["0,0"; 3], &sizes);
    assert_center_arc(&sketches, [0.0; 2], [0.0, 0.4]);
    parameters.set_expression(2, "120 deg").unwrap();
    let wide = solved(&sketches, &parameters).expect("a longer slot");
    let height = 0.2 * 3.0_f64.sqrt();
    assert_center_arc(&wide, [0.0; 2], [-0.2, height]);
    let radii: Vec<_> = arcs(&wide).into_iter().map(|(_, radius)| radius).collect();
    for (radius, expected) in radii.iter().zip([0.55, 0.15, 0.25, 0.15, 0.4]) {
        assert!((radius - expected).abs() < ROUNDED, "{radii:?}");
    }
}

/// Slot-arc-22: the inner side has no radius when the width is more than two center radii.
#[test]
fn a_width_over_two_center_radii_has_no_solution() {
    let sizes = [
        ("primary", "6 mm"),
        ("angle", "90 deg"),
        ("curve", "4 mm"),
        ("secondary", "3 mm"),
    ];
    let (sketches, mut parameters) = slot(Kind::ArcSlot, ["0,0"; 3], &sizes);
    parameters.set_expression(3, "9 mm").unwrap();
    solved(&sketches, &parameters).expect_err("no slot");
}
