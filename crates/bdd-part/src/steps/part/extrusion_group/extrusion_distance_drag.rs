// SPDX-License-Identifier: GPL-2.0-only
//! The arrow at the end of an extrusion and its size in the view (#4432).

use super::extrude_ops::{keep_preview, open_rectangle, preview_changed};
use crate::{
    a11y::A11yNode,
    steps::{
        part::{panel, preview_view, solid_pick, widget_wait::wait_for_widgets},
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::ISO_TOP_RIGHT_VIEW_ORIENTATION;

/// The text is this far to the right of the end of the arrow and below it.
const LABEL_GAP: i16 = 8;
/// The distance before the drag, and how far the pointer moves the end (cm).
const START_CM: f64 = 0.8;
const DRAG_CM: f64 = 0.4;
/// The drag goes in steps of one pixel or more, and the pointer has whole pixels (mm).
const DRAG_ERROR_MM: f64 = 0.5; // tol:display

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with a distance preview")]
fn given_open_preview(world: &mut BddWorld) {
    open_rectangle(world);
    panel::enter(world, "Distance", "8 mm");
    set_view_orientation(world, ISO_TOP_RIGHT_VIEW_ORIENTATION);
    size_in_view(world, "8 mm");
    keep_preview(world);
}

#[when("the user drags the distance manipulator along the extrusion direction")]
fn when_drag_distance_a(world: &mut BddWorld) {
    let [x, y, ..] = size_in_view(world, "8 mm");
    let end = [x - LABEL_GAP, y - LABEL_GAP];
    let ends = [START_CM, START_CM + DRAG_CM].map(|height| [0.0, 0.0, height]);
    let [right, down] = pixels_between(world, ends);
    let goal = [end[0] + right, end[1] + down];
    world.drag_between(end, goal, 8).expect("drag the arrow");
}

#[then("Distance A changes with the viewport dimension and the preview depth")]
fn then_distance_follows_drag(world: &mut BddWorld) {
    let size = wait_for_widgets(world, "a new Distance", |nodes| {
        let field = nodes.iter().find(|node| node.name == "Distance");
        let text = field.map(|node| node.value.clone());
        text.filter(|text| !text.is_empty() && text != "8 mm")
    });
    let number = size.strip_suffix(" mm").and_then(|text| text.parse().ok());
    let number: f64 = number.unwrap_or_else(|| panic!("Distance {size:?}: expected mm"));
    let expected = (START_CM + DRAG_CM) * 10.0;
    assert!(
        (number - expected).abs() < DRAG_ERROR_MM,
        "Distance {number} mm: expected {expected} mm"
    );
    size_in_view(world, &size);
    preview_changed(world);
}

#[when("the user enters 8 mm in Distance A")]
fn when_set_distance_a_from_panel(world: &mut BddWorld) {
    panel::enter(world, "Distance", "8 mm");
}

#[then("the viewport dimension reads 8 mm and the preview returns to that depth")]
fn then_arrow_follows_typed_distance(world: &mut BddWorld) {
    size_in_view(world, "8 mm");
    let before = world.part.last_preview.expect("the preview before");
    preview_view::wait_until(world, "the preview of 8 mm", |now| now.numbers() == before);
}

#[then("the lower preview displays a 6 mm dimension")]
fn then_lower_side_has_its_size(world: &mut BddWorld) {
    let [upper, lower] = ["8 mm", "6 mm"].map(|size| size_in_view(world, size));
    let up = pixels_between(world, [[0.0; 3], [0.0, 0.0, 1.0]]);
    let along = [0, 1].map(|axis| i32::from(lower[axis] - upper[axis]) * i32::from(up[axis]));
    assert!(
        along[0] + along[1] < 0,
        "6 mm at {lower:?}, 8 mm at {upper:?}: expected 6 mm on the lower side, up is {up:?}"
    );
    preview_changed(world);
}

/// The pixels to the right and down from the first place (cm) to the second.
fn pixels_between(world: &BddWorld, ends: [[f64; 3]; 2]) -> [i16; 2] {
    let camera = solid_pick::view_camera(world);
    let [from, to] = ends.map(|at| camera.pixel(at).expect("a place before the camera"));
    [0, 1].map(|axis| (to[axis] - from[axis]).round() as i16)
}

/// The place of a size in the view. A field has its size as its value and not as its name.
fn size_in_view(world: &BddWorld, size: &str) -> [i16; 4] {
    let expected = format!("the size {size:?} in the view");
    wait_for_widgets(world, &expected, |nodes: &[A11yNode]| {
        nodes.iter().find(|node| node.name == size)?.bounds
    })
}
