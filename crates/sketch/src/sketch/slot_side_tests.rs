// SPDX-License-Identifier: GPL-2.0-only
//! A slot with a width of twice its radius, and the way back to a smaller width (#4430).
use crate::parameter::ParameterCollection;
use crate::sketch::{
    CircleContact, PlanarConstraint, Sketch2D, SketchArc2D, SketchConstraintId, SketchEntityId,
    SketchSolveOutcome, slot_side::SlotInnerSide, tangent, tangent_residual,
};
use crate::units::UnitsOfMeasure;
use oblikovati_api::types::MODEL_PARAM;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

const WIDTH: u64 = 1;
const RADIUS: u64 = 2;
const OUTER: SketchEntityId = SketchEntityId(11);
const INNER: SketchEntityId = SketchEntityId(13);

fn id(value: u64) -> SketchEntityId {
    SketchEntityId(value)
}

/// A quarter slot about (1, 1) with the radius 1 and this half width.
fn slot(half: f64, [from, to]: [f64; 2]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let at = |angle: f64, radius: f64| [1.0 + radius * angle.cos(), 1.0 + radius * angle.sin()];
    let (inner, outer) = (1.0 - half, 1.0 + half);
    let points = [
        [1.0, 1.0],
        at(from, outer),
        at(to, outer),
        at(to, inner),
        at(from, inner),
        at(from, 1.0),
        at(to, 1.0),
    ];
    for (number, place) in (1..).zip(points) {
        sketch.add_point(id(number), place).unwrap();
    }
    let arcs = [
        (OUTER, 1, [2, 3], true),
        (id(12), 7, [3, 4], true),
        (INNER, 1, [4, 5], false),
        (id(14), 6, [5, 2], true),
        (id(15), 1, [6, 7], true),
    ];
    for (arc, center, ends, ccw) in arcs {
        sketch.add_arc(arc, id(center), ends.map(id), ccw).unwrap();
    }
    sketch.set_curve_construction(&[id(15)], true).unwrap();
    for (number, curves) in (1..).zip([[11, 12], [11, 14], [12, 13], [14, 13]]) {
        let relation = SketchConstraintId(number);
        sketch
            .add_circular_tangent(relation, curves.map(id))
            .unwrap();
    }
    let width = PlanarConstraint::Diameter {
        curve: id(14),
        parameter: WIDTH,
    };
    sketch.add_constraint(SketchConstraintId(5), width).unwrap();
    sketch
}

fn parameters(width: f64) -> ParameterCollection<u64> {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    for (id, name, size) in [(WIDTH, "d0", width), (RADIUS, "d1", 1.0)] {
        let text = format!("{size} cm");
        let added = parameters.insert_expression(id, name, MODEL_PARAM, &text);
        added.unwrap();
    }
    parameters
}

fn solved(sketch: &Sketch2D, width: f64) -> SketchSolveOutcome {
    let options = SolveOptions::default();
    let outcome = sketch.solve(&parameters(width), options, || false).unwrap();
    let termination = &outcome.numerical().termination;
    assert_eq!(*termination, SolveTermination::Converged, "width {width}");
    outcome
}

/// The slot after an edit of its width, in centimeters.
fn with_width(sketch: &Sketch2D, width: f64) -> Sketch2D {
    solved(sketch, width).into_candidate()
}

fn freedoms(sketch: &Sketch2D, width: f64) -> usize {
    let outcome = solved(sketch, width);
    outcome.numerical().structure.degrees_of_freedom
}

const TURNS: [[f64; 2]; 3] = [[0.0, std::f64::consts::FRAC_PI_2], [0.3, 1.9], [-2.0, 0.4]];

#[test]
fn a_full_width_slot_needs_five_dimensions_as_each_slot_of_this_kind() {
    for turn in TURNS {
        assert_eq!(freedoms(&slot(1.0, turn), 2.0), 5, "{turn:?}");
        assert_eq!(freedoms(&slot(0.75, turn), 1.5), 5, "{turn:?}");
    }
}

#[test]
fn an_edit_of_the_width_closes_the_inner_side_and_opens_it_again() {
    for turn in TURNS {
        let mut sketch = slot(0.75, turn);
        let radius = PlanarConstraint::Radius {
            curve: id(15),
            parameter: RADIUS,
        };
        sketch
            .add_constraint(SketchConstraintId(6), radius)
            .unwrap();
        for _ in 0..2 {
            sketch = with_width(&sketch, 2.0);
            assert!(sketch.is_collapsed_slot_side(INNER), "{turn:?}");
            sketch = with_width(&sketch, 1.2);
            assert!(!sketch.is_collapsed_slot_side(INNER), "{turn:?}");
            let inner = sketch.arc_radius(INNER).unwrap();
            assert!((inner - 0.4).abs() < 1e-8, "{turn:?}: {inner}");
        }
    }
}

#[test]
fn only_the_radius_zero_collapses_the_inner_side() {
    let full = slot(1.0, TURNS[1]);
    assert!(!full.is_collapsed_slot_side(OUTER));
    let open = slot(0.999_99, TURNS[1]);
    assert!(!open.is_collapsed_slot_side(INNER));
    assert!(open.coincident_point_pairs().is_empty());
    let narrow = with_width(&open, 1.999_98);
    assert!(!narrow.is_collapsed_slot_side(INNER));
    let solved = with_width(&full, 2.0);
    assert_eq!(solved.arc_radius(INNER).unwrap(), 0.0);
    assert_eq!(solved.read_index().arc_radius(INNER).unwrap(), 0.0);
    assert!(!solved.region_curve_ids().contains(&INNER));
    assert!(solved.is_collapsed_slot_side(INNER));
    let joints = [[id(1), id(4)], [id(1), id(5)]];
    assert_eq!(solved.coincident_point_pairs(), joints);
}

#[test]
fn an_arc_of_radius_zero_outside_a_slot_is_no_collapsed_side() {
    let mut sketch = Sketch2D::default();
    for number in 1..=3 {
        sketch.add_point(id(number), [2.0, 2.0]).unwrap();
    }
    sketch.add_arc(id(4), id(1), [id(2), id(3)], true).unwrap();
    assert!(!sketch.is_collapsed_slot_side(id(4)));
}

#[test]
fn the_smaller_arc_is_the_inner_side() {
    let sketch = slot(0.5, TURNS[0]);
    let arc = SketchArc2D {
        id: INNER,
        center: id(1),
        start: id(4),
        end: id(5),
        counter_clockwise: false,
    };
    let cap_centers = [id(7), id(6)];
    assert_eq!(
        sketch.slot_inner_sides(),
        [SlotInnerSide { arc, cap_centers }]
    );
}

/// A wider second curve changed the solved places of an open tangency in older files.
#[test]
fn the_first_curve_gives_the_direction_of_a_joint() {
    // Two centers, two radii, and the shared point, with a small error.
    let values = [0.0, 0.0, -1.0, 0.001, 1.0, 2.0, 1.0, 0.0];
    let variables = tangent::constants(&values).unwrap();
    let error = |values: &[_]| {
        let contact = CircleContact::SecondContainsFirst;
        tangent_residual::pinned_circular_tangent(values, contact).unwrap()[0].value()
    };
    assert!((error(&variables) - 0.001).abs() < 1.0e-12); // tol:test
}

/// Files from before #4430 have no inner side: the two caps end in the center itself.
#[test]
fn a_full_width_slot_of_an_older_file_still_solves() {
    let mut sketch = Sketch2D::default();
    let places = [[1.0, 1.0], [3.0, 1.0], [1.0, 3.0], [2.0, 1.0], [1.0, 2.0]];
    for (number, place) in (1..).zip(places) {
        sketch.add_point(id(number), place).unwrap();
    }
    let arcs = [
        (11, 1, [2, 3]),
        (12, 5, [3, 1]),
        (14, 4, [1, 2]),
        (15, 1, [4, 5]),
    ];
    for (arc, center, ends) in arcs {
        let ends = ends.map(id);
        sketch.add_arc(id(arc), id(center), ends, true).unwrap();
    }
    sketch.set_curve_construction(&[id(15)], true).unwrap();
    for (number, curves) in (1..).zip([[11, 12], [11, 14]]) {
        let relation = SketchConstraintId(number);
        let added = sketch.add_circular_tangent(relation, curves.map(id));
        added.unwrap();
    }
    let width = PlanarConstraint::Diameter {
        curve: id(14),
        parameter: WIDTH,
    };
    sketch.add_constraint(SketchConstraintId(5), width).unwrap();
    let solved = with_width(&sketch, 1.5);
    assert!((solved.arc_radius(id(14)).unwrap() - 0.75).abs() < 1e-8);
    assert!(solved.coincident_point_pairs().is_empty());
}
