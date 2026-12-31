// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    parameter::ParameterCollection,
    sketch::{SketchConstraintId, SketchRecipe, offset_chain::OffsetChain},
    units::UnitsOfMeasure,
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

const DISTANCE: u64 = 7;
const DIMENSION: SketchConstraintId = SketchConstraintId(900);

/// A fixed rectangle of 6 cm by 4 cm with the lines 10 to 13. The upper line runs the other way,
/// thus its offset is on the other side of its direction.
fn fixed_rectangle() -> (Sketch2D, Vec<SketchEntityId>) {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    let corners = [[0.0, 0.0], [6.0, 0.0], [6.0, 4.0], [0.0, 4.0]];
    for (point, position) in (1..).zip(corners) {
        sketch.add_defining_point(id(point), position).unwrap();
        let fixed = PlanarConstraint::Fix {
            point: id(point),
            position,
        };
        sketch
            .add_constraint(SketchConstraintId(point), fixed)
            .unwrap();
    }
    for (line, ends) in (10..).zip([[1, 2], [2, 3], [4, 3], [4, 1]]) {
        sketch.add_line(id(line), ends.map(id)).unwrap();
    }
    (sketch, (10..14).map(id).collect())
}

/// The rectangle with its offset at `distance` inside, and the one dimension of the loop.
fn offset_loop(distance: f64) -> (Sketch2D, Vec<SketchEntityId>, Vec<SketchEntityId>) {
    let (mut sketch, sources) = fixed_rectangle();
    let chain = OffsetChain::of(&sketch, &sources).unwrap();
    let mut last = 100;
    let mut next = || {
        last += 1;
        Ok(SketchEntityId(last))
    };
    let offset = chain.inward() * distance;
    let made = chain.place(&mut sketch, (offset, true), &mut next).unwrap();
    let start = sketch.line(made[0]).unwrap().endpoints[0];
    sketch
        .add_offset_dimension(DIMENSION, start, sources[0], DISTANCE, false)
        .unwrap();
    (sketch, sources, made)
}

fn sheet(distance: &str) -> ParameterCollection<u64> {
    let mut sheet = ParameterCollection::new(UnitsOfMeasure::default());
    sheet
        .insert_expression(DISTANCE, "offset", USER_PARAM, distance)
        .unwrap();
    sheet
}

fn solved(sketch: &Sketch2D, distance: &str) -> (Sketch2D, usize) {
    let result = sketch
        .solve(&sheet(distance), SolveOptions::default(), || false)
        .unwrap();
    assert_eq!(result.numerical().termination, SolveTermination::Converged);
    let free = result.numerical().structure.degrees_of_freedom;
    (result.into_candidate(), free)
}

/// The place of the two corners of the offset that are opposite to each other.
fn assert_inside(sketch: &Sketch2D, made: &[SketchEntityId], distance: f64) {
    let corners = made.iter().flat_map(|line| {
        let ends = sketch.line(*line).unwrap().endpoints;
        ends.map(|end| sketch.point(end).unwrap().position)
    });
    for [x, y] in corners {
        let gaps = [x.min(6.0 - x), y.min(4.0 - y)];
        let is_there = gaps.iter().all(|gap| (gap - distance).abs() < 1e-7);
        assert!(is_there, "corner [{x}, {y}]: expected {distance} inside");
    }
}

#[test]
fn one_dimension_moves_all_sides_and_leaves_no_free_direction() {
    let (sketch, _, made) = offset_loop(0.5);
    for (text, distance) in [("0.5 cm", 0.5), ("1 cm", 1.0), ("0.2 cm", 0.2)] {
        let (moved, free) = solved(&sketch, text);
        assert_eq!(free, 0, "{text}");
        assert_inside(&moved, &made, distance);
    }
}

#[test]
fn each_side_keeps_its_own_side_of_the_source() {
    let (sketch, sources, made) = offset_loop(0.5);
    let relations = sketch.constraints().iter().map(|row| &row.relation);
    let sides = relations.filter_map(|relation| match relation {
        PlanarConstraint::EqualOffset { pair, opposite, .. } => Some((*pair, *opposite)),
        _ => None,
    });
    let pair = |index: usize| [sources[index], made[index]];
    let expected = [(pair(1), false), (pair(2), true), (pair(3), false)];
    assert_eq!(sides.collect::<Vec<_>>(), expected);
}

#[test]
fn the_loop_stays_uniform_with_one_free_direction_without_its_dimension() {
    let (mut sketch, _, made) = offset_loop(0.5);
    sketch.remove_dimensional_constraint(DIMENSION).unwrap();
    let (kept, free) = solved(&sketch, "2 cm");
    assert_eq!(free, 1);
    assert_inside(&kept, &made, 0.5);
}

/// The source and the offset of each side that follows another side, with the followed side.
fn followed_sides(sketch: &Sketch2D) -> Vec<([SketchEntityId; 2], [SketchEntityId; 2])> {
    let relations = sketch.constraints().iter().map(|row| &row.relation);
    let sides = relations.filter_map(|relation| match relation {
        PlanarConstraint::EqualOffset {
            reference, pair, ..
        } => Some((*reference, *pair)),
        _ => None,
    });
    sides.collect()
}

#[test]
fn a_deleted_first_side_gives_its_distance_to_the_next_side() {
    let (whole, sources, made) = offset_loop(0.5);
    let pair = |index: usize| [sources[index], made[index]];
    for first in [sources[0], made[0]] {
        let mut sketch = whole.clone();
        sketch.delete_entities(&[first]).unwrap();
        assert_eq!(
            followed_sides(&sketch),
            [(pair(1), pair(2)), (pair(1), pair(3))],
            "{first:?}"
        );
        // The corner of a deleted offset line stays with the next line, and with it the dimension.
        let _ = sketch.remove_dimensional_constraint(DIMENSION);
        let start = sketch.line(made[1]).unwrap().endpoints[0];
        sketch
            .add_offset_dimension(DIMENSION, start, sources[1], DISTANCE, false)
            .unwrap();
        let moved = solved(&sketch, "1 cm").0;
        let corners = [1, 2, 3].map(|side| moved.line(made[side]).unwrap().endpoints);
        let places = [corners[0][1], corners[1][0]].map(|end| moved.point(end).unwrap().position);
        for [x, y] in places {
            let right_or_left = (x - 5.0).abs().min((x - 1.0).abs());
            assert!(right_or_left < 1e-7 && (y - 3.0).abs() < 1e-7, "[{x}, {y}]");
        }
    }
}

#[test]
fn a_deleted_side_that_follows_leaves_the_others_as_they_are() {
    let (mut sketch, sources, made) = offset_loop(0.5);
    let pair = |index: usize| [sources[index], made[index]];
    sketch.delete_entities(&[made[2]]).unwrap();
    let expected = [(pair(0), pair(1)), (pair(0), pair(3))];
    assert_eq!(followed_sides(&sketch), expected);
}

#[test]
fn a_saved_loop_still_follows_its_dimension() {
    let (sketch, _, made) = offset_loop(0.5);
    let saved = serde_json::to_vec(&sketch.recipe()).unwrap();
    let recipe: SketchRecipe = serde_json::from_slice(&saved).unwrap();
    let opened = Sketch2D::from_recipe(&recipe).unwrap();
    assert_eq!(opened.constraints(), sketch.constraints());
    assert_inside(&solved(&opened, "1.5 cm").0, &made, 1.5);
}

#[test]
fn a_circle_or_a_line_without_a_direction_has_no_equal_offset() {
    let (mut sketch, _, made) = offset_loop(0.5);
    let id = SketchEntityId;
    sketch.add_circle(id(800), id(1), 1.0).unwrap();
    let first = [id(10), made[0]];
    assert!(
        sketch
            .equal_offset_relation(first, [id(11), id(800)])
            .is_err()
    );
    sketch.add_defining_point(id(801), [9.0; 2]).unwrap();
    sketch.add_defining_point(id(802), [9.0; 2]).unwrap();
    sketch.add_line(id(803), [id(801), id(802)]).unwrap();
    let refused = sketch.equal_offset_relation(first, [id(803), made[1]]);
    assert!(refused.unwrap_err().to_string().contains("803"));
}
