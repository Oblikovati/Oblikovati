// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::slices::test_pattern_support::sketch;
use serde_json::{Value, json};

/// The rectangle of the test sketch, and one of its lines.
const FRAME: [u64; 4] = [11, 12, 13, 14];

/// The first copy has the entity 101 with the center 201.
fn sketch_with_copies(count: usize) -> Sketch2D {
    let mut sketch = sketch();
    for copy in (1..).take(count) {
        let [circle, center] = [100 + copy, 200 + copy].map(SketchEntityId);
        sketch.add_point(center, [9.0, copy as f64]).unwrap();
        sketch.add_circle(circle, center, 0.5).unwrap();
    }
    sketch
}

/// The circle 7 at (4, 0), 1 cm to the right and 0.5 cm up, with these fields and copies.
fn upgraded(fields: Value, copies: &[[u32; 2]]) -> Result<SketchRectangularPattern, String> {
    let mut definition = json!({
        "seed": [7], "counts": [3, 2], "directions": [[1.0, 0.0], [0.0, 1.0]],
        "spacing": [1, 2], "fitted": false, "suppressed": [],
    });
    for (field, value) in fields.as_object().unwrap() {
        definition[field] = value.clone();
    }
    let member = |(entity, index)| json!({"index": index, "entities": [entity]});
    let members: Vec<_> = (101..).zip(copies).map(member).collect();
    let record = json!({"id": 50, "definition": definition, "members": members});
    let earlier: EarlierRectangularPattern = serde_json::from_value(record).unwrap();
    let length_of = |id| [None, Some(1.0), Some(0.5)].get(id as usize).copied()?;
    earlier.upgraded(&sketch_with_copies(copies.len()), length_of)
}

const GRID: [[u32; 2]; 5] = [[0, 1], [1, 0], [1, 1], [2, 0], [2, 1]];

fn offsets(pattern: &SketchRectangularPattern) -> Vec<[f64; 2]> {
    let places = pattern.definition.places().into_iter();
    places
        .map(|(_, place)| place.copy_of_point([0.0; 2]))
        .collect()
}

#[test]
fn a_plain_grid_keeps_its_copies_and_its_parameters() {
    let pattern = upgraded(json!({}), &GRID).unwrap();
    assert_eq!(pattern.id, SketchEntityId(50));
    let ids: Vec<_> = pattern.members.iter().map(|it| it.entities[0].0).collect();
    assert_eq!(ids, [101, 102, 103, 104, 105]);
    let directions = &pattern.definition.directions;
    let distances = directions.iter().map(|it| (it.spacing, it.parameter));
    assert!(distances.eq([(1.0, Some(1)), (0.5, Some(2))]));
    let wanted = [[0.0, 0.5], [1.0, 0.0], [1.0, 0.5], [2.0, 0.0], [2.0, 0.5]];
    assert_eq!(offsets(&pattern), wanted);
}

/// A second direction with one row is there only when the user had selected it.
#[test]
fn the_second_direction_needs_its_switch_or_a_second_row() {
    let columns = [[1, 0], [2, 0]];
    for (is_on, wanted) in [(false, 1), (true, 2)] {
        let options = json!({"direction2_enabled": is_on});
        let fields = json!({"counts": [3, 1], "options": options});
        let pattern = upgraded(fields, &columns).unwrap();
        assert_eq!(pattern.definition.directions.len(), wanted);
    }
}

#[test]
fn a_reversed_fitted_and_symmetric_grid_has_the_same_places() {
    let options = json!({"symmetric": [true, false]});
    let fields = json!({
        "directions": [[-1.0, 0.0], [0.0, -1.0]], "fitted": true, "options": options,
    });
    let pattern = upgraded(fields, &GRID).unwrap();
    let first = pattern.definition.directions[0];
    assert_eq!((first.vector, first.reverse), ([1.0, 0.0], true));
    assert!(first.symmetric && !pattern.definition.directions[1].symmetric);
    let wanted = [
        [0.0, -0.5],
        [-0.5, 0.0],
        [-0.5, -0.5],
        [0.5, 0.0],
        [0.5, -0.5],
    ];
    assert_eq!(offsets(&pattern), wanted);
}

#[test]
fn a_suppressed_copy_stays_suppressed() {
    let fields = json!({"suppressed": [[1, 1]]});
    let copies = [[0, 1], [1, 0], [2, 0], [2, 1]];
    let pattern = upgraded(fields, &copies).unwrap();
    assert!(pattern.definition.suppressed.iter().eq(&[[1, 1]]));
}

/// The old pattern rounded 2.3 to two copies, and the new one makes three.
#[test]
fn a_count_with_a_fraction_stays_when_it_makes_the_same_copies() {
    let counts = |typed: f64| json!({"options": {"count_values": [typed, 2.0]}});
    let pattern = upgraded(counts(2.5), &GRID).unwrap();
    assert_eq!(pattern.definition.directions[0].count, 2.5);
    let mut fields = counts(2.3);
    fields["counts"] = json!([2, 2]);
    let cause = upgraded(fields, &GRID[..3]).unwrap_err();
    assert!(cause.contains("count 2.3"), "{cause}");
}

/// Eight copies to the left. The last one has its center on the frame.
fn bounded(boundary: Value, copies: u32) -> Result<SketchRectangularPattern, String> {
    let left_out: Vec<_> = (copies + 1..9).map(|column| [column, 0]).collect();
    let options = json!({"boundary": boundary, "boundary_excluded": left_out});
    let fields =
        json!({"counts": [9, 1], "directions": [[-1.0, 0.0], [0.0, 1.0]], "options": options});
    let copies: Vec<_> = (1..=copies).map(|column| [column, 0]).collect();
    upgraded(fields, &copies)
}

#[test]
fn each_rule_of_a_boundary_keeps_its_copies() {
    let cases = [
        ("Geometry", 7, SketchPatternBoundaryMode::Geometry),
        ("Centroids", 8, SketchPatternBoundaryMode::Centroids),
        (
            "OccurrenceBasePoints",
            6,
            SketchPatternBoundaryMode::BasePoint,
        ),
    ];
    for (rule, copies, mode) in cases {
        let boundary = json!({
            "regions": [FRAME], "inclusion": rule, "base_point": [2.0, 0.0], "base_point_entity": 6,
        });
        let pattern = bounded(boundary, copies).unwrap();
        let boundary = pattern.definition.boundary.expect("a boundary");
        assert_eq!(
            (boundary.mode, boundary.base_point),
            (mode, Some([2.0, 0.0]))
        );
        let corners = vec![[-4.0, -3.0], [4.0, -3.0], [4.0, 3.0], [-4.0, 3.0]];
        let frame = SketchPatternBoundaryRegion::Polygon(corners);
        assert_eq!(boundary.region, frame);
    }
}

#[test]
fn a_boundary_can_have_a_circle_and_a_second_region_or_none() {
    let regions = json!({"regions": [[7], FRAME], "inclusion": "Centroids"});
    let boundary = bounded(regions, 8).unwrap().definition.boundary.unwrap();
    let circle = SketchPatternBoundaryRegion::Circle {
        center: [4.0, 0.0],
        radius: 0.5,
    };
    assert_eq!(boundary.region, circle);
    assert_eq!(boundary.more_regions.len(), 1);
    let empty = bounded(json!({"regions": []}), 8).unwrap();
    assert_eq!(empty.definition.boundary, None);
}

#[test]
fn settings_that_the_new_record_cannot_have_tell_their_cause() {
    let open_loop = bounded(json!({"regions": [FRAME[..3]]}), 7).unwrap_err();
    assert!(open_loop.contains("closed loop"), "{open_loop}");
    let other_copies = bounded(json!({"regions": [FRAME]}), 5).unwrap_err();
    assert!(other_copies.contains("copies"), "{other_copies}");
    let no_distance = upgraded(json!({"spacing": [1, 0]}), &GRID).unwrap_err();
    assert!(no_distance.contains("parameter 0"), "{no_distance}");
    let unknown_seed = upgraded(json!({"seed": [999]}), &GRID).unwrap_err();
    assert!(unknown_seed.contains("999"), "{unknown_seed}");
}
