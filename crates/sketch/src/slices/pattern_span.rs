// SPDX-License-Identifier: GPL-2.0-only
//! The angle that a circular pattern fills, and the distances of a rectangular pattern, as labels
//! beside the copies (#4430).

use super::{SketchToolSlice, pattern_shape::rounded};
use crate::sketch::{
    Sketch2D, SketchCircularPatternDefinition, SketchPatternDirection,
    SketchRectangularPatternDefinition, rotate_point, seed_centroid,
};
use oblikovati_command_core::SketchDimensionLabel;

/// The label is between the axis and the copies, at this part of their distance.
const SHARE: f64 = 0.6;
/// The number of straight parts of the curved line.
const PARTS: u32 = 32;
/// The distance label is beside the copies, at this part of the distance.
const BESIDE: f64 = 0.4;
const MM_PER_CM: f64 = 10.0;

impl SketchToolSlice {
    /// The labels with the angles of the circular patterns and the distances of the rectangular
    /// patterns, in sketch coordinates.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolSlice};
    /// assert!(SketchToolSlice::pattern_labels(&Sketch2D::default()).is_empty());
    /// ```
    pub fn pattern_labels(sketch: &Sketch2D) -> Vec<SketchDimensionLabel> {
        let patterns = sketch.circular_patterns().iter();
        let labels = patterns.filter_map(|pattern| span_label(sketch, &pattern.definition));
        let grids = sketch.rectangular_patterns().iter();
        labels
            .chain(grids.flat_map(|pattern| distance_labels(sketch, &pattern.definition)))
            .collect()
    }
}

fn distance_labels(
    sketch: &Sketch2D,
    pattern: &SketchRectangularPatternDefinition,
) -> Vec<SketchDimensionLabel> {
    let Some(seed) = seed_centroid(sketch, &pattern.seed) else {
        return Vec::new();
    };
    let used = pattern.directions.iter().enumerate();
    let used = used.filter(|(_, direction)| direction.whole_count() > 1);
    let label = |(number, direction): (usize, &SketchPatternDirection)| {
        let other = pattern.directions.get(1 - number);
        distance_label(seed, direction, (pattern.fitted, other))
    };
    used.map(label).collect()
}

/// The line goes from the seed over the distance of the user, on the side without copies.
fn distance_label(
    seed: [f64; 2],
    direction: &SketchPatternDirection,
    (fitted, other): (bool, Option<&SketchPatternDirection>),
) -> SketchDimensionLabel {
    let last = [1, direction.whole_count() - 1][usize::from(fitted)];
    let [dx, dy] = direction.offset(last, fitted);
    let toward = other.map_or([0.0; 2], |it| it.offset(1, fitted));
    let is_left = dx * toward[1] - dy * toward[0] > 0.0;
    let side = if is_left { -BESIDE } else { BESIDE };
    let start = [seed[0] - dy * side, seed[1] + dx * side];
    let at = |share: f64| [start[0] + dx * share, start[1] + dy * share, 0.0];
    SketchDimensionLabel {
        at: at(0.5),
        line: Some([at(0.0), at(1.0)]),
        unit: "mm".into(),
        ..angle_label(rounded(direction.spacing * MM_PER_CM).to_string())
    }
}

fn span_label(
    sketch: &Sketch2D,
    pattern: &SketchCircularPatternDefinition,
) -> Option<SketchDimensionLabel> {
    let seed = seed_centroid(sketch, &pattern.seed)?;
    let center = pattern.center;
    let start = [0, 1].map(|axis| center[axis] + (seed[axis] - center[axis]) * SHARE);
    let [low, high] = turn_range(pattern);
    let at = |part: u32| {
        let turn = low + (high - low) * f64::from(part) / f64::from(PARTS);
        let [x, y] = rotate_point(start, center, turn);
        [x, y, 0.0]
    };
    Some(SketchDimensionLabel {
        at: at(PARTS / 2),
        line: Some([at(0), at(PARTS)]),
        bend: (1..PARTS).map(at).collect(),
        ..angle_label(degrees_text(pattern.sweep_radians))
    })
}

/// The smallest and the largest turn of a copy. The seed has the turn zero.
fn turn_range(pattern: &SketchCircularPatternDefinition) -> [f64; 2] {
    let turns = pattern.occurrence_angles().into_iter();
    turns.fold([0.0_f64; 2], |[low, high], (_, turn)| {
        [low.min(turn), high.max(turn)]
    })
}

/// A label that only shows its text, without a place.
fn angle_label(text: String) -> SketchDimensionLabel {
    SketchDimensionLabel {
        sketch: 0,
        constraint: 0,
        at: [0.0; 3],
        line: None,
        bend: Vec::new(),
        witnesses: None,
        text,
        unit: "deg".into(),
        basic_box: false,
        driven: true,
        parameter: String::new(),
        expression: String::new(),
    }
}

/// The angle with at most two decimals.
fn degrees_text(radians: f64) -> String {
    let hundredths = (radians.to_degrees() * 100.0).round();
    (hundredths / 100.0).to_string()
}

#[cfg(test)]
#[path = "pattern_span_tests.rs"]
mod tests;
