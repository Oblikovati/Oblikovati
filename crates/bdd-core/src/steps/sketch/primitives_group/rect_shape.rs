// SPDX-License-Identifier: GPL-2.0-only
//! The shape of a rectangle in the active sketch: its sides, its diagonals, and what an edit
//! moved (#4430).

use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

pub type Place = [f64; 2];

pub type Ends = [Place; 2];

pub const CHANGE_TIME: Duration = Duration::from_millis(3000);

/// The place in the scenario state for the number of lines before the command.
pub const LINES_BEFORE: &str = "lines_before";

/// The place in the scenario state for the lines before an edit.
pub const RECTANGLE_BEFORE: &str = "rectangle_before";

pub fn lines(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let rows = active_sketch_entities(world).into_iter();
    rows.filter(|row| row.kind == "line").collect()
}

pub fn note_lines(world: &mut BddWorld) {
    let count = lines(world).len().to_string();
    world.sketch.kv.insert(LINES_BEFORE.into(), count);
}

pub fn ends_of(line: &SketchEntityInfo) -> Ends {
    let points = line.points.iter().flatten().flatten();
    let pairs: Vec<Place> = points
        .filter_map(|point| Place::try_from(point.as_slice()).ok())
        .collect();
    <Ends>::try_from(pairs).unwrap_or_else(|found| panic!("ends of a line: got {found:?}"))
}

/// Keep the sides and the center, to compare them after an edit.
///
/// # Example
/// `rect_shape::note_shape(world); rect_shape::middle_moved(world)`
pub fn note_shape(world: &mut BddWorld) {
    annotation::note_shape(world);
    let ends: Vec<Ends> = lines(world).iter().map(ends_of).collect();
    let ends = serde_json::to_string(&ends).expect("lines as JSON");
    world.sketch.kv.insert(RECTANGLE_BEFORE.into(), ends);
}
