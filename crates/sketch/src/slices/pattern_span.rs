// SPDX-License-Identifier: GPL-2.0-only
//! The angle that a circular pattern fills, as a label beside its copies (#4430).

use super::SketchToolSlice;
use crate::sketch::{Sketch2D, SketchCircularPatternDefinition, rotate_point};
use oblikovati_command_core::SketchDimensionLabel;

/// The label is between the axis and the copies, at this part of their distance.
const SHARE: f64 = 0.6;
/// The number of straight parts of the curved line.
const PARTS: u32 = 32;

impl SketchToolSlice {
    /// The labels with the angles of the circular patterns, in sketch coordinates.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolSlice};
    /// assert!(SketchToolSlice::pattern_labels(&Sketch2D::default()).is_empty());
    /// ```
    pub fn pattern_labels(sketch: &Sketch2D) -> Vec<SketchDimensionLabel> {
        let patterns = sketch.circular_patterns().iter();
        let labels = patterns.filter_map(|pattern| span_label(sketch, &pattern.definition));
        labels.collect()
    }
}

fn span_label(
    sketch: &Sketch2D,
    pattern: &SketchCircularPatternDefinition,
) -> Option<SketchDimensionLabel> {
    let seed = pattern.seed_center(sketch)?;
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
