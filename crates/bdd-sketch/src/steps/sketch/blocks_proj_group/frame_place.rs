// SPDX-License-Identifier: GPL-2.0-only
//! Where Sketch3 and the solid are in the model, for `edit-coordinate-system` (#4430).
//!
//! The geometry keeps its positions in the sketch when the frame changes. Thus a check of the
//! sketch alone cannot see a move, and these functions give positions in the model.

use super::ops;
use crate::{steps::sketch::trace, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{
    BodyRangeBoxArgs, SketchAxisAlignment, SketchCoordinateFrameArgs, SketchCoordinateFrameEdit,
};
use std::time::Duration;

pub(super) type Space = [f64; 3];
const SAME_CM: f64 = 1.0e-6; // tol:test
const SETTLE_TIME: Duration = Duration::from_secs(5);
const SOLID: &str = "edit frame: the box of the solid";

/// The frame of Sketch3 and the points of its curves, in centimeters of the model.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Placement {
    pub origin: Space,
    pub axes: [Space; 2],
    pub curves: Vec<(String, f64, Vec<Space>)>,
}

impl Placement {
    pub(super) fn is_same(&self, other: &Self) -> bool {
        let points = |it: &Self| -> Vec<Space> {
            let curves = it.curves.iter().flat_map(|curve| curve.2.clone());
            [it.origin, it.axes[0], it.axes[1]]
                .into_iter()
                .chain(curves)
                .collect()
        };
        let (own, others) = (points(self), points(other));
        own.len() == others.len() && own.iter().zip(&others).all(|(a, b)| is_near(*a, *b))
    }

    /// The rectangle: the lines that join each other from the line at the sketch origin.
    ///
    /// # Example
    /// `placement(world).rectangle()`
    pub(super) fn rectangle(&self) -> Vec<Space> {
        let lines = self.curves.iter().filter(|curve| curve.0 == "line");
        let lines: Vec<&Vec<Space>> = lines.map(|curve| &curve.2).collect();
        let mut corners = vec![self.origin];
        for _ in 0..lines.len() {
            for line in &lines {
                let has = |at: &Space| corners.iter().any(|corner| is_near(*corner, *at));
                if line.iter().any(has) {
                    let new: Vec<Space> = line.iter().filter(|at| !has(at)).copied().collect();
                    corners.extend(new);
                }
            }
        }
        assert_eq!(corners.len(), 4, "corners of the rectangle: {corners:?}");
        corners
    }

    /// The centers of the two arcs that have the same radius: the slot.
    pub(super) fn slot(&self) -> [Space; 2] {
        let arcs = self.curves.iter().filter(|curve| curve.0 == "arc");
        let centers: Vec<Space> = arcs.filter_map(|arc| arc.2.first().copied()).collect();
        let [first, second, ..] = centers[..] else {
            panic!("slot: expected two arcs, got {:?}", self.curves);
        };
        [first, second]
    }

    /// The center of the circle with this diameter, in millimeters.
    pub(super) fn circle(&self, diameter: f64) -> Space {
        let is_it = |it: &&(String, f64, Vec<Space>)| {
            it.0 == "circle" && (it.1 * 20.0 - diameter).abs() < SAME_CM
        };
        let found = self.curves.iter().find(is_it);
        let found = found.unwrap_or_else(|| panic!("a {diameter} mm circle: {:?}", self.curves));
        found.2[0]
    }
}

pub(super) fn is_near(a: Space, b: Space) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < SAME_CM)
}

/// The size of the smallest box around these points, along each axis of the model.
pub(super) fn extent(points: &[Space]) -> Space {
    [0, 1, 2].map(|axis| {
        let values = points.iter().map(|at| at[axis]);
        values.clone().fold(f64::MIN, f64::max) - values.fold(f64::MAX, f64::min)
    })
}

fn space(values: Option<Vec<f64>>) -> Space {
    let values = values.expect("a position");
    <Space>::try_from(values).unwrap_or_else(|got| panic!("expected 3 numbers, got {got:?}"))
}

pub(super) fn placement(world: &BddWorld) -> Placement {
    let sketch_index = ops::active_sketch_index(world);
    let client = world.client().expect("wire client");
    let args = SketchCoordinateFrameArgs { sketch_index };
    let frame = client.sketch().coordinate_frame(&args);
    let frame = frame.expect("sketch.getCoordinateFrame");
    let (origin, x, y) = (
        space(frame.origin),
        space(frame.x_axis),
        space(frame.y_axis),
    );
    let place = |[u, v]: [f64; 2]| [0, 1, 2].map(|i| origin[i] + x[i] * u + y[i] * v);
    let curves = trace::shapes(world).into_iter().map(|shape| {
        let points = shape.points.into_iter().map(place).collect();
        (shape.kind, shape.radius, points)
    });
    Placement {
        origin,
        axes: [x, y],
        curves: curves.collect(),
    }
}

pub(super) fn keep(world: &mut BddWorld, name: &str) {
    let now = serde_json::to_string(&placement(world)).expect("placement as text");
    world.sketch.kv.insert(name.into(), now);
}

pub(super) fn kept(world: &BddWorld, name: &str) -> Placement {
    let text = world.sketch.kv.get(name);
    let text = text.unwrap_or_else(|| panic!("{name}: expected an earlier step to keep it"));
    serde_json::from_str(text).expect("placement from text")
}

/// Wait until Sketch3 is at the kept placement, or is not there.
pub(super) fn settles(world: &BddWorld, name: &str, same: bool) {
    let wanted = kept(world, name);
    let found = wait_for(SETTLE_TIME, || {
        (placement(world).is_same(&wanted) == same).then_some(())
    });
    assert!(
        found.is_some(),
        "Sketch3: expected same = {same} as {name} {wanted:?}, got {:?}",
        placement(world)
    );
}

fn solid_box(world: &BddWorld) -> [Space; 2] {
    let client = world.client().expect("wire client");
    let range = client.body().range_box(&BodyRangeBoxArgs::default());
    let range = range.expect("body.rangeBox");
    [space(range.min), space(range.max)]
}

pub(super) fn keep_solid(world: &mut BddWorld) {
    let now = format!("{:?}", solid_box(world));
    world.sketch.kv.insert(SOLID.into(), now);
}

pub(super) fn solid_is_still(world: &BddWorld) {
    let now = format!("{:?}", solid_box(world));
    assert_eq!(world.sketch.kv.get(SOLID), Some(&now), "box of the solid");
}

/// The center and the radius of the round face that the RIGHT view shows.
pub(super) fn round_face(world: &BddWorld) -> (Space, f64) {
    let [low, high] = solid_box(world);
    let middle = |axis: usize| (low[axis] + high[axis]) / 2.0;
    ([high[0], middle(1), middle(2)], (high[1] - low[1]) / 2.0)
}

/// Give Sketch3 the axes that the scenario starts from. The fixture has other axes.
///
/// # Example
/// `frame_place::align_x(world, "origin/axis/y")`
pub(super) fn align_x(world: &BddWorld, axis: &str) {
    let edit = SketchCoordinateFrameEdit {
        sketch_index: ops::active_sketch_index(world),
        alignment: Some(Box::new(SketchAxisAlignment {
            axis: axis.into(),
            axis_is_x: true,
            reverse: false,
        })),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let set = client.sketch().set_coordinate_frame(&edit);
    set.expect("sketch.setCoordinateFrame");
}
