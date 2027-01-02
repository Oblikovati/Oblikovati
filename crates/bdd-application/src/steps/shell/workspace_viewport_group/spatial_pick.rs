// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on the line and on the point of the 3D sketches of one part (#4429).

use super::{common::open_fixture, entity_pick::click_item};
use crate::{
    steps::{
        camera_view::{ScreenCamera, Space},
        shell::live_controls::eventually,
        sketch3d::shared_live::{edit_sketch3d_by_index, list_sketches3d, sketch3d_entities},
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::Point,
    wire::{SetCameraArgs, Sketch3DEntityInfo, Sketch3DInfo},
};

const PART: &str = "features/application/viewport-entity-selection/spatial-line-and-point.opd";
/// The 3D sketch with one line.
pub(super) const LINE: &str = "3D Sketch1";
/// The 3D sketch with one point.
pub(super) const POINT: &str = "3D Sketch6";

/// Open the part and look at the first item of the 3D sketch `name`, which is visible.
pub(super) fn open_with(world: &mut BddWorld, name: &str) {
    open_fixture(world, PART);
    let sketch = sketch_named(world, name);
    assert!(sketch.visible, "{name}: expected a visible sketch");
    let ends = first_item(world, name);
    look_at(world, middle(&ends));
}

/// Open the part, then edit the 3D sketch `name`.
pub(super) fn edit(world: &mut BddWorld, name: &str) {
    open_with(world, name);
    edit_sketch3d_by_index(world, sketch_named(world, name).index);
    assert!(
        sketch_named(world, name).editing,
        "{name}: expected it open"
    );
}

/// The first end of the line `name` is in the window and away from its border.
pub(super) fn expect_exposed(world: &BddWorld, name: &str) {
    for end in first_item(world, name) {
        let [x, y] = pixel_of(world, end);
        let [left, top, width, height] = world.window_bounds().expect("bounds of the window");
        let is_inside =
            x > left + width / 4 && x < left + width && y > top + height / 4 && y < top + height;
        assert!(
            is_inside,
            "{name}: expected {end:?} in the view, got the pixel [{x}, {y}]"
        );
    }
}

pub(super) fn click_end(world: &mut BddWorld, name: &str) {
    let end = first_item(world, name)[0];
    let place = pixel_of(world, end);
    click_item(world, place);
}

/// Click between the middle and the end of the line. The line is then the only selected item: a
/// click that takes one of its ends is not sufficient.
pub(super) fn click_span(world: &mut BddWorld, name: &str) {
    let line = line_of(world, name);
    let ends = places(&line);
    let span = middle(&[middle(&ends), ends[ends.len() - 1]]);
    // The line is longer than the view, thus the user moves the view to the place of the click.
    look_at(world, span);
    let place = pixel_of(world, span);
    click_item(world, place);
    note_shown_line(world, [middle(&ends), ends[ends.len() - 1]]);
    eventually("selection of the line", || {
        let reply = world.client()?.model().selection();
        let refs = reply.map_err(|cause| format!("model.selection: {cause}"))?;
        let refs = refs.refs.unwrap_or_default();
        let is_line = refs == [format!("entity:{}", line.id)];
        let message = || format!("expected the entity {} only, got {refs:?}", line.id);
        is_line.then_some(()).ok_or_else(message)
    });
}

/// The step for the green color is in the crate of the 3D sketches, and it reads the line from the
/// scenario state. Only the half with the click is in the view.
fn note_shown_line(world: &mut BddWorld, ends: [Space; 2]) {
    let text = serde_json::to_string(&ends).expect("ends as JSON");
    world.sketch.kv.insert("shown_line".into(), text);
}

/// The wire gives the ends of a line as points before the line.
fn line_of(world: &BddWorld, name: &str) -> Sketch3DEntityInfo {
    let items = sketch3d_entities(world, sketch_named(world, name).index);
    let line = items.into_iter().find(|it| it.kind == "line");
    line.unwrap_or_else(|| panic!("{name}: expected a line, got none"))
}

fn sketch_named(world: &BddWorld, name: &str) -> Sketch3DInfo {
    let sketches = list_sketches3d(world);
    let names: Vec<_> = sketches.iter().map(|it| it.name.clone()).collect();
    let found = sketches.into_iter().find(|it| it.name == name);
    found.unwrap_or_else(|| panic!("3D sketch {name:?}: expected it in the part, got {names:?}"))
}

/// The points of the first item of the sketch, in centimeters.
fn first_item(world: &BddWorld, name: &str) -> Vec<Space> {
    let items = sketch3d_entities(world, sketch_named(world, name).index);
    let item = items.into_iter().next();
    let item = item.unwrap_or_else(|| panic!("{name}: expected one item, got none"));
    places(&item)
}

fn places(item: &Sketch3DEntityInfo) -> Vec<Space> {
    let points = item.points.iter().flatten().flatten();
    let points: Vec<Space> = points
        .map(|it| Space::try_from(it.clone()).expect("three numbers"))
        .collect();
    assert!(!points.is_empty(), "{}: expected its points", item.kind);
    points
}

fn middle(points: &[Space]) -> Space {
    std::array::from_fn(|axis| {
        let sum: f64 = points.iter().map(|it| it[axis]).sum();
        sum / points.len() as f64
    })
}

/// Move the camera without a turn until `target` is in the middle of the window.
fn look_at(world: &BddWorld, target: Space) {
    let client = world.client().expect("wire client");
    let view = client.view();
    let now = view.camera().expect("view.getCamera");
    let [x, y, z] = target;
    let eye = Point {
        x: x + now.eye.x - now.target.x,
        y: y + now.eye.y - now.target.y,
        z: z + now.eye.z - now.target.z,
    };
    let args = SetCameraArgs {
        eye,
        target: Point { x, y, z },
        up: now.up,
        fov: now.fov,
        ..Default::default()
    };
    view.set_camera(&args).expect("view.setCamera");
}

/// The pixel of the screen that shows a place of the model, in centimeters.
pub(super) fn pixel_of(world: &BddWorld, at: Space) -> [i16; 2] {
    let window = world.window_bounds().expect("bounds of the window");
    let client = world.client().expect("wire client");
    let view = client.view();
    let camera = view.camera().expect("view.getCamera");
    let camera = ScreenCamera::new(&camera, window).expect("a camera");
    let pixel = camera.pixel(at);
    let pixel = pixel.unwrap_or_else(|| panic!("{at:?}: expected it in front of the camera"));
    pixel.map(|value| value.round() as i16)
}
