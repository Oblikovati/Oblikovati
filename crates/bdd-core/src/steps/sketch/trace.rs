// SPDX-License-Identifier: GPL-2.0-only
//! The geometry of the sketch at the last start of a command and at the last Undo or Redo (#4430).
//! A check compares the live geometry with these states, thus no step holds a coordinate.

use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::world::BddWorld;
use serde::{Deserialize, Serialize};

/// The state of the scenario has the trace under this name.
pub const TRACE: &str = "sketch_trace";

/// Two places nearer than this, in centimeters, are one place.
pub const SAME_CM: f64 = 1.0e-6;

/// One entity of the sketch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub kind: String,
    pub points: Vec<[f64; 2]>,
    pub radius: f64,
    pub construction: bool,
}

impl Shape {
    pub fn is_same(&self, other: &Self) -> bool {
        let mut pairs = self.points.iter().zip(&other.points);
        self.kind == other.kind
            && self.construction == other.construction
            && self.points.len() == other.points.len()
            && (self.radius - other.radius).abs() < SAME_CM
            && pairs.all(|(a, b)| distance(*a, *b) < SAME_CM)
    }
}

/// The noted states of the sketch.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Trace {
    /// At the last start of a command, or when the document opened.
    pub start: Option<Vec<Shape>>,
    /// Before the last Undo or Redo.
    pub before: Option<Vec<Shape>>,
    /// What each Redo must bring back; Undo adds a state, and Redo removes it.
    pub undone: Vec<Vec<Shape>>,
    /// What the last Redo must bring back.
    pub redone: Option<Vec<Shape>>,
}

pub fn shapes(world: &BddWorld) -> Vec<Shape> {
    let rows = active_sketch_entities(world).into_iter();
    let shape = |row: oblikovati_api::wire::SketchEntityInfo| Shape {
        points: entity_points_cm(&row),
        radius: row.radius,
        construction: row.construction,
        kind: row.kind,
    };
    rows.map(shape).collect()
}

pub fn trace(world: &BddWorld) -> Trace {
    let text = world.sketch.kv.get(TRACE);
    text.map(|text| serde_json::from_str(text).expect("trace as JSON"))
        .unwrap_or_default()
}

pub fn keep(world: &mut BddWorld, trace: &Trace) {
    let text = serde_json::to_string(trace).expect("trace as JSON");
    world.sketch.kv.insert(TRACE.into(), text);
}

/// Note the geometry before a command changes it. A note needs a sketch in edit.
///
/// # Example
/// `trace::note_start(world)`
pub fn note_start(world: &mut BddWorld) {
    if world.sketch.active_sketch_index.is_none() {
        return;
    }
    let noted = Trace {
        start: Some(shapes(world)),
        ..Trace::default()
    };
    keep(world, &noted);
}

pub fn start(world: &BddWorld) -> Vec<Shape> {
    let start = trace(world).start;
    start.expect("sketch: expected an earlier step that opens the sketch or starts a command")
}

pub fn before(world: &BddWorld) -> Vec<Shape> {
    let before = trace(world).before;
    before.expect("sketch: expected an earlier step that presses Undo or Redo")
}
