// SPDX-License-Identifier: GPL-2.0-only
//! The typed sizes of the center arc of an arc slot (#4430).

use super::{
    SketchToolKind as Kind, SketchToolSlice,
    tool_recipe::SketchToolRecipe,
    tool_steps::{check_pick, shown_sizes, step_fields},
};
use crate::sketch::Sketch2D;
use oblikovati_api::wire::AddDimensionArgs;
use oblikovati_command_core::SketchPickCheck;
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;

const ROUNDED: f64 = 1.0e-6; // tol:test
const START: &str = "0,0";

fn sheet() -> ParameterSheet {
    ParameterSheet::new(UnitsOfMeasure::default())
}

fn slot(kind: Kind, points: &[&str], fields: &[(&str, &str)]) -> SketchToolRecipe {
    let mut recipe = SketchToolRecipe::new(kind);
    recipe.points = points.iter().map(|point| (*point).into()).collect();
    for (id, typed) in fields {
        recipe.fields.insert((*id).into(), (*typed).into());
    }
    recipe
}

/// The slot in an empty sketch, and the dimensions of its typed sizes.
fn drawn(recipe: &SketchToolRecipe) -> (Sketch2D, Vec<AddDimensionArgs>) {
    let mut sketch = Sketch2D::default();
    let mut ids = RecipeIdAllocator::default();
    let edited = SketchToolSlice::new(recipe.kind).edit_sketch(
        &recipe.to_values(),
        &mut sketch,
        &sheet(),
        &mut ids,
        None,
    );
    let (_, sizes) = edited.expect("an arc slot");
    (sketch, sizes)
}

/// The radius of each arc in millimeters, and the center of the center arc in centimeters.
fn arcs(sketch: &Sketch2D) -> (Vec<i64>, [f64; 2]) {
    let at = |id| sketch.point(id).expect("point").position;
    let radius = |center: [f64; 2], end: [f64; 2]| (end[0] - center[0]).hypot(end[1] - center[1]);
    let arcs = sketch.arcs();
    let mut radii: Vec<i64> = arcs
        .iter()
        .map(|arc| (radius(at(arc.center), at(arc.start)) * 10.0).round() as i64)
        .collect();
    radii.sort_unstable();
    let center_arc = arcs
        .last()
        .expect("the center arc is the last curve of the slot");
    (radii, at(center_arc.center))
}

fn check(recipe: &SketchToolRecipe, pick: &str) -> SketchPickCheck {
    let mut after = recipe.clone();
    after.points.push(pick.into());
    check_pick(recipe, &after, &Sketch2D::default(), &sheet())
}

fn refused_field(check: &SketchPickCheck) -> Option<&'static str> {
    match check {
        SketchPickCheck::Refused { field, .. } => *field,
        other => panic!("expected a refused pick, got {other:?}"),
    }
}

/// Scenario slot-arc-17: the pointer stays on the start, thus the long arc is on the right.
#[test]
fn a_slot_with_only_typed_sizes_has_the_long_center_arc() {
    let sizes = [
        ("primary", "6 mm"),
        ("angle", "90 deg"),
        ("curve", "4 mm"),
        ("secondary", "2 mm"),
    ];
    let (sketch, dimensions) = drawn(&slot(Kind::ArcSlot, &[START, START, START], &sizes));
    let (radii, center) = arcs(&sketch);
    assert_eq!(radii, [1, 1, 3, 4, 5]);
    assert!((center[0] - 0.07_f64.sqrt()).abs() < ROUNDED, "{center:?}");
    assert!((center[1] - 0.3).abs() < ROUNDED, "{center:?}");
    let kinds: Vec<&str> = dimensions.iter().map(|size| size.kind.as_str()).collect();
    assert_eq!(kinds, ["distance", "radius", "diameter"]);
}

#[test]
fn the_pick_gives_the_side_of_a_center_arc_with_a_typed_radius() {
    let sizes = [("curve", "5 mm"), ("secondary", "2 mm")];
    for (picked, depth) in [("4 mm,2 mm", -0.3), ("4 mm,-2 mm", 0.3)] {
        let (sketch, _) = drawn(&slot(Kind::ArcSlot, &[START, "8 mm,0", picked], &sizes));
        let (_, center) = arcs(&sketch);
        assert!((center[1] - depth).abs() < ROUNDED, "{picked}: {center:?}");
    }
}

/// Scenario slot-center-point-arc-14: the pointer stays on the center.
#[test]
fn a_center_point_arc_slot_has_a_typed_radius_direction_and_sweep() {
    let typed = [("primary", "4 mm"), ("angle", "0 deg"), ("curve", "90 deg")];
    let picks = slot(
        Kind::SlotCenterPointArc,
        &[START, START, START, START],
        &typed,
    );
    let shown = shown_sizes(&picks, &Sketch2D::default(), &sheet()).expect("sizes");
    assert_eq!(shown, [("secondary", "8.000 mm".to_owned())]);
    let mut wide = slot(Kind::SlotCenterPointArc, &[START, START, START], &typed);
    wide.fields.insert("secondary".into(), "2 mm".into());
    let (sketch, dimensions) = drawn(&wide);
    assert_eq!(arcs(&sketch).0, [1, 1, 3, 4, 5]);
    let kinds: Vec<&str> = dimensions.iter().map(|size| size.kind.as_str()).collect();
    assert_eq!(kinds, ["radius", "threePointAngle", "diameter"]);
}

#[test]
fn each_step_of_an_arc_slot_has_its_own_fields() {
    let steps = [
        (Kind::ArcSlot, ["Length Angle", "Radius", "Width"]),
        (
            Kind::SlotCenterPointArc,
            ["Radius Start Angle", "Sweep", "Width"],
        ),
    ];
    for (kind, expected) in steps {
        for (picks, labels) in (1..).zip(expected) {
            let recipe = slot(kind, &[START; 3][..picks], &[]);
            let shown: Vec<&str> = step_fields(&recipe).map(|field| field.label).collect();
            assert_eq!(shown.join(" "), labels, "{kind:?} after {picks} picks");
        }
    }
}

#[test]
fn a_center_arc_refuses_a_size_that_it_cannot_have() {
    let chord = |typed| slot(Kind::ArcSlot, &[START], &[("primary", typed)]);
    assert_eq!(refused_field(&check(&chord("0"), "1,0")), Some("primary"));
    let bend = |typed| slot(Kind::ArcSlot, &[START, "8 mm,0"], &[("curve", typed)]);
    for typed in ["0", "3 mm"] {
        assert_eq!(
            refused_field(&check(&bend(typed), "4 mm,2 mm")),
            Some("curve")
        );
    }
    assert_eq!(check(&bend("5 mm"), "4 mm,0"), SketchPickCheck::Fits);
    assert_eq!(refused_field(&check(&bend(""), "4 mm,0")), None);
    let sweep = |typed| {
        slot(
            Kind::SlotCenterPointArc,
            &[START, "1,0"],
            &[("curve", typed)],
        )
    };
    assert_eq!(refused_field(&check(&sweep("0"), "0,1")), Some("curve"));
    assert_eq!(check(&sweep("90"), START), SketchPickCheck::Fits);
}
