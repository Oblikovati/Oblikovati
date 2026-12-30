// SPDX-License-Identifier: GPL-2.0-only
//! A view at right angles to the open sketch, as a user has after "Edit Sketch" (#4430).

use super::{super::shared_asserts::active_sketch_entities, active_sketch_index};
use crate::{
    steps::camera_view::{cross, dot, unit},
    world::BddWorld,
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::{CameraView, SetCameraArgs, SketchCoordinateFrameArgs, SketchEntityInfo},
};

/// The sketch fills this many pixels, thus the panels at the left do not cover it.
const SKETCH_PIXELS: f64 = 380.0;
/// The middle of the free part of the view, as parts of the window.
const FREE_CENTER: [f64; 2] = [0.70, 0.56];
/// The view of one round curve is this many times larger than its radius.
const ROUND_VIEW: f64 = 6.0;
/// The part of the usual distance for a look at the curves: a menu of the window must not cover a
/// complete curve.
const CLOSE: f64 = 0.65;
/// The part of the sketch size that the view goes down, for a menu below the sketch.
const MENU_ROOM: f64 = 0.4;
/// The part of the usual size for a look at a line below a menu.
const MENU_ZOOM: f64 = 0.8;
/// Two directions with this cosine are the same for a view.
const SAME_DIRECTION: f64 = 0.999;
type Space = [f64; 3];
const MODEL_Y: Space = [0.0, 1.0, 0.0];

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

/// Look at the open sketch with its geometry in the upper part of the view. The menu of a click then
/// opens below the item, and does not cover it.
///
/// # Example
/// `pick::look_above_menu(world)`
pub(in crate::steps::sketch) fn look_above_menu(world: &BddWorld) {
    if let Some(([x, y], size)) = extent(&active_sketch_entities(world)) {
        // The menu is wider than the sketch in the usual view.
        let size = size * MENU_ZOOM;
        look_at(world, ([x, y - size * MENU_ROOM], size));
    }
}

/// Look at the curves of the open sketch, without the points that no curve uses. The points of a
/// fixture can be far from the curves, and then each curve is only some pixels long.
///
/// # Example
/// `pick::look_at_curves(world)`
pub(in crate::steps::sketch) fn look_at_curves(world: &BddWorld) {
    let mut rows = active_sketch_entities(world);
    rows.retain(|row| row.kind != "point");
    if let Some((middle, size)) = extent(&rows) {
        look_at(world, (middle, size * CLOSE));
    }
}

/// Look at right angles at `size` centimeters around `middle`, also in an empty sketch.
///
/// # Example
/// `pick::look_at_area(world, [0.0, 0.0], 4.0)`
pub(in crate::steps::sketch) fn look_at_area(world: &BddWorld, middle: [f64; 2], size: f64) {
    look_at(world, (middle, size));
}

/// Look at right angles at `middle`, in centimeters, with `pixels` for each millimeter.
///
/// # Example
/// `pick::look_at_scale(world, [0.0, 0.0], 200.0)`
pub(in crate::steps::sketch) fn look_at_scale(world: &BddWorld, middle: [f64; 2], pixels: f64) {
    look_at(world, (middle, SKETCH_PIXELS / (pixels * 10.0)));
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

/// The place on the sketch plane, in centimeters, that is `to_right` millimeters to the right and
/// `up` millimeters above the sketch origin in the view. The sketch axes must be along the screen.
///
/// # Example
/// `pick::from_view(world, [-4.0, -6.0])`
pub(in crate::steps::sketch) fn from_view(world: &BddWorld, [to_right, up]: [f64; 2]) -> [f64; 2] {
    let (_, view) = super::screen_sketch(world);
    let pixel = |at| view.pixel(at).expect("the sketch origin in the view");
    let origin = pixel([0.0, 0.0]);
    [[1.0, 0.0], [0.0, 1.0]].map(|axis| {
        let [x, y] = pixel(axis);
        let (right, above) = (x - origin[0], origin[1] - y);
        let millimeters = match right.abs() > above.abs() {
            true => to_right * right.signum(),
            false => up * above.signum(),
        };
        millimeters / 10.0
    })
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
    let camera = client.view().camera().expect("view.getCamera");
    let camera = camera_for(axes, (middle, size), window, &camera);
    client.view().set_camera(&camera).expect("view.setCamera");
}

fn camera_for(
    [origin, x, y]: [Space; 3],
    (middle, size): ([f64; 2], f64),
    [width, height]: [f64; 2],
    now: &CameraView,
) -> SetCameraArgs {
    let per_pixel = size / SKETCH_PIXELS;
    let to_left = (FREE_CENTER[0] - 0.5) * width * per_pixel;
    let to_top = (FREE_CENTER[1] - 0.5) * height * per_pixel;
    let [right, up, back] = screen_axes([x, y], now);
    let target: Space = std::array::from_fn(|i| {
        let middle = origin[i] + x[i] * middle[0] + y[i] * middle[1];
        middle - right[i] * to_left + up[i] * to_top
    });
    let distance = per_pixel * height * 0.5 / (now.fov * 0.5).tan();
    let eye: Space = std::array::from_fn(|i| target[i] + back[i] * distance);
    let point = |[x, y, z]: Space| Point { x, y, z };
    let [x, y, z] = up;
    SetCameraArgs {
        eye: point(eye),
        target: point(target),
        up: Vector { x, y, z },
        fov: now.fov,
        ..Default::default()
    }
}

/// The directions to the right, up, and to the user. A view that already looks at the sketch at
/// right angles keeps its directions. Each other view gets the directions that the application
/// gives to a sketch that the user opens: model Y stays up, thus a YZ sketch has the Right view.
fn screen_axes([x, y]: [Space; 2], now: &CameraView) -> [Space; 3] {
    let away = [
        now.eye.x - now.target.x,
        now.eye.y - now.target.y,
        now.eye.z - now.target.z,
    ];
    let back = unit(away, "direction of the view").expect("a camera with a target");
    let normal = cross(x, y);
    if dot(back, normal).abs() < SAME_DIRECTION {
        return match dot(x, MODEL_Y) > SAME_DIRECTION {
            true => [cross(x, normal), x, normal],
            false => [x, y, normal],
        };
    }
    let right = unit(
        cross([now.up.x, now.up.y, now.up.z], back),
        "right side of the view",
    );
    let right = right.expect("a camera with an up direction");
    [right, cross(back, right), back]
}

/// The distance `along` in the sketch, in centimeters, as millimeters to the right and up in the
/// view.
///
/// # Example
/// `to_view(world, [1.0, 0.0])`
pub(in crate::steps::sketch) fn to_view(world: &BddWorld, along: [f64; 2]) -> [f64; 2] {
    let (_, view) = super::screen_sketch(world);
    let pixel = |at| view.pixel(at).expect("the sketch origin in the view");
    let origin = pixel([0.0, 0.0]);
    let axes = [[1.0, 0.0], [0.0, 1.0]].map(|axis| {
        let [x, y] = pixel(axis);
        let (right, up) = (x - origin[0], origin[1] - y);
        let pixels = right.hypot(up);
        [right / pixels, up / pixels]
    });
    std::array::from_fn(|i| (axes[0][i] * along[0] + axes[1][i] * along[1]) * 10.0)
}
