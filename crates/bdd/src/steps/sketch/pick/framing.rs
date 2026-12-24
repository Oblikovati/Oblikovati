// SPDX-License-Identifier: GPL-2.0-only
//! A view at right angles to the open sketch, as a user has after "Edit Sketch" (#4430).

use super::{super::shared_asserts::active_sketch_entities, active_sketch_index};
use crate::world::BddWorld;
use oblikovati_api::{
    types::{Point, Vector},
    wire::{SetCameraArgs, SketchCoordinateFrameArgs, SketchEntityInfo},
};

/// The sketch fills this many pixels, thus the panels at the left do not cover it.
const SKETCH_PIXELS: f64 = 380.0;
/// The middle of the free part of the view, as parts of the window.
const FREE_CENTER: [f64; 2] = [0.70, 0.56];
/// The view of one round curve is this many times larger than its radius.
const ROUND_VIEW: f64 = 6.0;
type Space = [f64; 3];

/// The middle and the largest size of the entities, in centimeters; `None` for an empty sketch.
///
/// # Example
/// `extent(&entities)` of a circle with the radius 1 at the origin is `Some(([0.0; 2], 2.0))`.
pub(super) fn extent(entities: &[SketchEntityInfo]) -> Option<([f64; 2], f64)> {
    let mut corners: Option<[[f64; 2]; 2]> = None;
    for entity in entities {
        let round = if entity.kind == "circle" {
            entity.radius
        } else {
            0.0
        };
        for point in entity.points.iter().flatten().flatten() {
            let [x, y] = <[f64; 2]>::try_from(point.as_slice()).ok()?;
            let [low, high] = corners.unwrap_or([[x, y]; 2]);
            corners = Some([
                [low[0].min(x - round), low[1].min(y - round)],
                [high[0].max(x + round), high[1].max(y + round)],
            ]);
        }
    }
    let [low, high] = corners?;
    let size = (high[0] - low[0]).max(high[1] - low[1]);
    let middle = [0, 1].map(|axis| (low[axis] + high[axis]) * 0.5);
    (size > 0.0).then_some((middle, size))
}

/// Look at the open sketch at right angles, with all its geometry in the free part of the view.
/// An empty sketch keeps its view.
///
/// # Example
/// `pick::look_at_sketch(world)`
pub(in crate::steps::sketch) fn look_at_sketch(world: &BddWorld) {
    if let Some(area) = extent(&active_sketch_entities(world)) {
        look_at(world, area);
    }
}

/// Look at the first curve of the wire kind `kind`, so that its center and its outline are far
/// apart on the screen. A user turns the mouse wheel for that.
///
/// # Example
/// `look_at_round(world, "circle")`
pub(super) fn look_at_round(world: &BddWorld, kind: &str) {
    let rows = active_sketch_entities(world);
    let round = rows.iter().filter(|row| row.kind == kind).take(1);
    let round = round.filter(|row| row.radius > 0.0).find_map(|row| {
        let center = row.points.as_ref()?.first()?.as_ref()?;
        let center = <[f64; 2]>::try_from(center.as_slice()).ok()?;
        Some((center, row.radius * ROUND_VIEW))
    });
    if let Some(area) = round {
        look_at(world, area);
    }
}

fn look_at(world: &BddWorld, (middle, size): ([f64; 2], f64)) {
    let client = world.client().expect("wire client");
    let args = SketchCoordinateFrameArgs {
        sketch_index: active_sketch_index(world),
    };
    let frame = client.sketch().coordinate_frame(&args);
    let frame = frame.expect("sketch.getCoordinateFrame");
    let axes = [frame.origin, frame.x_axis, frame.y_axis]
        .map(|axis| Space::try_from(axis.unwrap_or_default()).expect("three numbers"));
    let window = world.shell.os_window.as_ref().expect("live OS window");
    let window = [2, 3].map(|side| f64::from(window.bounds[side]));
    let fov = client.view().camera().expect("view.getCamera").fov;
    let camera = camera_for(axes, (middle, size), window, fov);
    client.view().set_camera(&camera).expect("view.setCamera");
}

fn camera_for(
    [origin, x, y]: [Space; 3],
    (middle, size): ([f64; 2], f64),
    [width, height]: [f64; 2],
    fov: f64,
) -> SetCameraArgs {
    let per_pixel = size / SKETCH_PIXELS;
    let at = [
        middle[0] - (FREE_CENTER[0] - 0.5) * width * per_pixel,
        middle[1] + (FREE_CENTER[1] - 0.5) * height * per_pixel,
    ];
    let target: Space = std::array::from_fn(|i| origin[i] + x[i] * at[0] + y[i] * at[1]);
    let distance = per_pixel * height * 0.5 / (fov * 0.5).tan();
    let normal: Space =
        std::array::from_fn(|i| x[(i + 1) % 3] * y[(i + 2) % 3] - x[(i + 2) % 3] * y[(i + 1) % 3]);
    let eye: Space = std::array::from_fn(|i| target[i] + normal[i] * distance);
    let point = |[x, y, z]: Space| Point { x, y, z };
    SetCameraArgs {
        eye: point(eye),
        target: point(target),
        up: Vector {
            x: y[0],
            y: y[1],
            z: y[2],
        },
        fov,
        ..Default::default()
    }
}
