// SPDX-License-Identifier: GPL-2.0-only
//! Tests of a changed equation curve (#4430).

use super::*;
use crate::sketch::{SketchEquationCoordinateSystem as C, SketchEquationRepresentation as R};
use oblikovati_solve::diagnostics::ConstraintStatus;

const TOLERANCE: f64 = 1.0e-9; // tol:test

fn polar(radius: &str, high: &str) -> SketchEquationCurveInput {
    SketchEquationCurveInput {
        representation: R::Explicit,
        coordinate_system: C::Polar,
        expr_a: radius.into(),
        expr_b: None,
        min_expr: "0".into(),
        max_expr: high.into(),
        offset: [0.0; 2],
        rotation_deg: 0.0,
    }
}

struct Drawn {
    sketch: Sketch2D,
    sheet: ParameterCollection<u64>,
    next: u64,
}

impl Drawn {
    fn new(input: SketchEquationCurveInput) -> (Self, SketchEntityId) {
        let mut drawn = Self {
            sketch: Sketch2D::default(),
            sheet: ParameterCollection::new(Default::default()),
            next: 0,
        };
        let next = &mut drawn.next;
        let made = drawn
            .sketch
            .insert_equation_input(input, false, &drawn.sheet, || count(next));
        let id = made.expect("a curve").0;
        (drawn, id)
    }

    fn change(
        &mut self,
        id: SketchEntityId,
        input: SketchEquationCurveInput,
    ) -> Result<(), SketchError> {
        let next = &mut self.next;
        self.sketch
            .redefine_equation_curve(id, input, &self.sheet, || count(next))
    }
}

fn count(next: &mut u64) -> Result<SketchEntityId, SketchError> {
    *next += 1;
    Ok(SketchEntityId(*next))
}

#[test]
fn an_open_curve_keeps_its_ends_at_new_places() {
    let (mut drawn, id) = Drawn::new(polar("5", "90"));
    let ends = drawn.sketch.equation_curve(id).unwrap().endpoints;
    drawn.change(id, polar("6", "90")).unwrap();
    let curve = drawn.sketch.equation_curve(id).unwrap();
    assert_eq!((curve.endpoints, curve.ordinal), (ends, 1));
    let start = drawn.sketch.point(ends.unwrap()[0]).unwrap().position;
    assert!((start[0] - 0.6).abs() < TOLERANCE, "{start:?}");
}

#[test]
fn a_curve_gets_or_loses_its_ends_when_it_opens_or_closes() {
    let (mut drawn, id) = Drawn::new(polar("5", "360"));
    assert!(drawn.sketch.points().is_empty());
    drawn.change(id, polar("5", "180")).unwrap();
    assert_eq!(drawn.sketch.points().len(), 2);
    drawn.change(id, polar("5", "360")).unwrap();
    assert!(drawn.sketch.points().is_empty());
    assert!(drawn.sketch.equation_curve(id).unwrap().is_closed());
}

#[test]
fn an_end_that_a_line_uses_stays_when_the_curve_closes() {
    let (mut drawn, id) = Drawn::new(polar("5", "180"));
    let ends = drawn.sketch.equation_curve(id).unwrap().endpoints.unwrap();
    drawn.sketch.add_line(SketchEntityId(40), ends).unwrap();
    drawn.change(id, polar("5", "360")).unwrap();
    assert_eq!(drawn.sketch.points().len(), 2);
}

#[test]
fn equations_without_a_curve_change_nothing() {
    let (mut drawn, id) = Drawn::new(polar("5", "90"));
    let before = drawn.sketch.clone();
    assert!(drawn.change(id, polar("5*", "90")).is_err());
    assert!(drawn.change(SketchEntityId(99), polar("5", "90")).is_err());
    assert_eq!(drawn.sketch.recipe(), before.recipe());
}

/// A closed curve has no point, but it can move in two directions and turn.
#[test]
fn a_closed_curve_has_a_free_place_and_a_free_rotation() {
    let (drawn, _) = Drawn::new(polar("5", "360"));
    let found = drawn.sketch.analyze(&drawn.sheet, TOLERANCE);
    let found = found.expect("the free sizes");
    assert_eq!(found.degrees_of_freedom, 3);
    assert_eq!(found.status, ConstraintStatus::UnderConstrained);
    let solved = drawn
        .sketch
        .solve(&drawn.sheet, Default::default(), || false);
    let solved = solved.expect("a solution");
    assert_eq!(solved.numerical().structure, found);
}
