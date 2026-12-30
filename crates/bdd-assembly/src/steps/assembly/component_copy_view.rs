// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows during Copy Components and Mirror Components, and clicks there (#4433).

use super::{
    component_copy_window::{PATIENCE, ROW, dialog_bounds, expand_browser_row, node_center},
    helpers::{find_occ, refresh_assembly_state},
    occurrence_selection::point_inside_bounds,
};
use crate::{
    steps::{
        camera_view::ScreenCamera,
        drawing::frame_probe::{RgbaImage, capture_framebuffer, client_bounds_from_nodes},
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use std::{ops::Range, time::Duration};

/// Wheel steps that make the model smaller.
const ZOOM_OUT: i16 = -2;
/// Half the side in pixels of the square around a component in which its outline is.
const NEAR: i16 = 70;
/// The free space in pixels between a click and the window.
const EDGE: i16 = 20;

/// Each step takes 5 ms. A drag in one frame of the software display moves no window, because the
/// window sees the press and the release together.
const DRAG_STEPS: usize = 80;

/// The color of a selected item that is no face.
const SELECTED: [u8; 3] = [45, 212, 191];
pub(super) const BLUE: [u8; 3] = [64, 128, 255];
pub(super) const TURQUOISE: [u8; 3] = [51, 217, 217];
pub(super) const PREVIEW: [u8; 3] = [89, 204, 242];
pub(super) const GREEN: [u8; 3] = [51, 217, 77];
/// The lines of an envelope of Simplify.
const ENVELOPE: [u8; 3] = [51, 204, 77];
/// How much one color of a solid is different from the background.
const SOLID_CONTRAST: u8 = 12;

/// The row of the plane is the selected one, and the view shows the border of the plane.
pub(super) fn plane_is_highlighted(world: &mut BddWorld, name: &str) {
    if world
        .find_widget(name)
        .is_ok_and(|node| node.role != "tree item")
    {
        expand_browser_row(world, "Origin");
    }
    let is_selected = || {
        let nodes = world.query_widgets().ok()?;
        let mut rows = nodes.iter().filter(|node| node.role == "tree item");
        rows.find(|node| node.name == name && node.checked)
            .map(drop)
    };
    let found = wait_for(PATIENCE, is_selected);
    assert!(
        found.is_some(),
        "browser row {name:?}: expected the selected row"
    );
    let origin = pixel_of(world, [0.0; 3]);
    uncover(world, origin);
    let picture = capture_framebuffer(world);
    let window = world.shell.os_window.as_ref().expect("main window").bounds;
    let count = close_pixels(world, &picture, window, SELECTED);
    assert!(
        count > NEAR as usize,
        "border of {name:?}: got {count} pixels in the view"
    );
}

/// The place in the view of a corner region of the top face of a component of the fixtures.
fn solid_place(world: &BddWorld, name: &str) -> [i16; 2] {
    // Component:1 is 0.8 cm high; the block of Component:2 is 2 cm high.
    let height = if name == "Component:1" { 0.8 } else { 2.0 };
    let cells = find_occ(world, name).transform.cells;
    let local = [0.6, 0.6, height];
    let at = std::array::from_fn(|row| {
        let turned = (0..3).map(|column| cells[row * 4 + column] * local[column]);
        turned.sum::<f64>() + cells[row * 4 + 3]
    });
    pixel_of(world, at)
}

/// The solid is in the view at a point of the model, or the view shows its background there.
pub(super) fn solid_is_shown(world: &mut BddWorld, at: [f64; 3], expected: bool) {
    let place = pixel_of(world, at);
    uncover(world, place);
    let free = free_place(world);
    world.hover_at(free).expect("move the pointer away");
    let beside = background_beside(world, place, free);
    let is_reached = |world: &mut BddWorld| {
        let picture = capture_framebuffer(world);
        let background = mean_color(world, &picture, beside);
        let shown = mean_color(world, &picture, place);
        let mut change = shown.iter().zip(background);
        change.any(|(a, b)| a.abs_diff(b) > SOLID_CONTRAST) == expected
    };
    let settled = wait_for(Duration::from_secs(2), || is_reached(world).then_some(()));
    assert!(
        settled.is_some(),
        "solid at {at:?}: expected shown = {expected}"
    );
}

/// The background changes from the top to the bottom, thus the height is the same as of `place`.
/// A tall window can be above the free place, and the strip beside the browser is free then.
fn background_beside(world: &BddWorld, place: [i16; 2], free: [i16; 2]) -> [i16; 2] {
    let window = world.shell.os_window.as_ref();
    let [left, _, width, _] = window.expect("a live window").bounds;
    let columns = [free[0], left + width / 100 * 28];
    let mut rows = columns.map(|column| [column, place[1]]).into_iter();
    let found = rows.find(|at| covering_dialog(world, *at).is_none());
    found.unwrap_or_else(|| panic!("beside {place:?}: expected a free place of the background"))
}

/// The mean color of a small square, because a thin line of the grid can go through it.
fn mean_color(world: &BddWorld, picture: &RgbaImage, [x, y]: [i16; 2]) -> [u8; 3] {
    let [columns, rows] = picture_area(world, picture, [x - 6, y - 6, 12, 12]);
    let pixels = rows.flat_map(|row| columns.clone().map(move |column| [column, row]));
    let (mut sum, mut count) = ([0_u32; 3], 0);
    for [column, row] in pixels {
        let index = 4 * (row * picture.width + column) as usize;
        for (sum, value) in sum.iter_mut().zip(&picture.pixels[index..]) {
            *sum += u32::from(*value);
        }
        count += 1;
    }
    assert!(count > 0, "({x}, {y}): expected a place in the picture");
    sum.map(|sum| (sum / count) as u8)
}

/// The view has the green lines of an envelope.
pub(super) fn envelope_is_shown(world: &mut BddWorld, expected: bool) {
    let window = world.shell.os_window.as_ref();
    let area = window.expect("a live window").bounds;
    area_has_color(world, area, ENVELOPE, expected);
}

/// The place on the screen of a point of the model, in cm.
pub(super) fn pixel_of(world: &BddWorld, at: [f64; 3]) -> [i16; 2] {
    let window = world.shell.os_window.as_ref();
    let window = window.expect("a live window").bounds;
    let camera = world.client().expect("wire client").view().camera();
    let camera = ScreenCamera::new(&camera.expect("view.getCamera"), window);
    let pixel = camera.expect("a camera").pixel(at);
    let pixel = pixel.unwrap_or_else(|| panic!("{at:?}: expected it in front of the camera"));
    pixel.map(|value| value.round() as i16)
}

/// Move the window to the other side of the view when it hides `place`, as a user does.
pub(super) fn uncover(world: &mut BddWorld, place: [i16; 2]) {
    let window = world.shell.os_window.as_ref();
    let [left, _, width, _] = window.expect("a live window").bounds;
    // The Model Browser is at the left border.
    let is_right = place[0] > left + width * 6 / 10;
    // The first drag has no effect while the window arranges a new dialog.
    for _ in 0..4 {
        let Some([from, top, dialog, _]) = covering_dialog(world, place) else {
            return;
        };
        let goal = match is_right {
            true => left + width / 4 + 10,
            false => left + width - dialog - 10,
        };
        let grip = [from + 80, top + 11];
        let moved = world.drag_between(grip, [goal + 80, grip[1]], DRAG_STEPS);
        moved.expect("drag the title of the window");
        let is_free = || covering_dialog(world, place).is_none().then_some(());
        let _ = wait_for(Duration::from_secs(1), is_free);
    }
    panic!("the window hides {place:?}: expected it at the other side");
}

/// The bounds of the open window when it is above `place` or near to it.
fn covering_dialog(world: &BddWorld, place: [i16; 2]) -> Option<[i16; 4]> {
    let nodes = world.query_widgets().expect("accessible widgets");
    let title = world.assembly.active_dialog.as_deref().unwrap_or_default();
    let bounds = dialog_bounds(&nodes, title)?;
    let [left, top, width, height] = bounds;
    let grown = [left - EDGE, top - EDGE, width + 2 * EDGE, height + 2 * EDGE];
    point_inside_bounds(place, Some(grown)).then_some(bounds)
}

/// Turn the wheel until the component is in the view.
fn zoom_out_to(world: &mut BddWorld, name: &str) {
    let window = world.shell.os_window.as_ref();
    let [left, top, width, height] = window.expect("a live window").bounds;
    // The Model Browser is at the left border, and the window is at the right one.
    let area = [
        left + width * 3 / 10,
        top + height / 4,
        width * 3 / 10,
        height * 6 / 10,
    ];
    let is_in_view = |world: &BddWorld| point_inside_bounds(solid_place(world, name), Some(area));
    let shown = wait_for(PATIENCE, || {
        if is_in_view(world) {
            return Some(());
        }
        zoom_out(world);
        None
    });
    assert!(
        shown.is_some(),
        "{name}: expected it in the view after a zoom"
    );
}

/// Turn the wheel at a free place to make the model smaller. The model moves to the pointer.
///
/// # Example
/// `zoom_out(world)`
pub(super) fn zoom_out(world: &mut BddWorld) {
    let window = world.shell.os_window.as_ref().expect("a live window");
    let [left, top, width, height] = window.bounds;
    let free = [left + width * 4 / 10, top + height * 4 / 10];
    uncover(world, free);
    world
        .scroll_at(free[0], free[1], ZOOM_OUT)
        .expect("turn the wheel");
}

/// Click the visible solid of a component in the view.
pub(super) fn click_solid(world: &mut BddWorld, name: &str) {
    zoom_out_to(world, name);
    let place = solid_place(world, name);
    uncover(world, place);
    world.click_at(place).expect("click the solid");
    let _ = node_center(world, ROW, name);
}

/// Click a point of the model in the view.
pub(super) fn click_place(world: &mut BddWorld, at: [f64; 3]) {
    let place = pixel_of(world, at);
    uncover(world, place);
    world.click_at(place).expect("click in the view");
}

/// The outline of a component has this color, or no pixel of it.
pub(super) fn solid_has_color(world: &mut BddWorld, name: &str, color: [u8; 3], expected: bool) {
    let place = solid_place(world, name);
    uncover(world, place);
    // The component under the pointer has the color of the pointer.
    let free = free_place(world);
    world.hover_at(free).expect("move the pointer away");
    place_has_color(world, place, color, expected);
}

pub(super) fn place_has_color(
    world: &mut BddWorld,
    [x, y]: [i16; 2],
    color: [u8; 3],
    expected: bool,
) {
    let area = [x - NEAR, y - NEAR, 2 * NEAR, 2 * NEAR];
    area_has_color(world, area, color, expected);
}

fn area_has_color(world: &mut BddWorld, area: [i16; 4], color: [u8; 3], expected: bool) {
    let mut count = 0;
    let settled = wait_for(Duration::from_secs(2), || {
        let picture = capture_framebuffer(world);
        count = close_pixels(world, &picture, area, color);
        ((count > 0) == expected).then_some(())
    });
    assert!(
        settled.is_some(),
        "view in {area:?}: expected color {color:?} is {expected}, got {count} pixels"
    );
}

/// The columns and the rows of the picture for an area of the screen.
pub(super) fn picture_area(
    world: &BddWorld,
    picture: &RgbaImage,
    area: [i16; 4],
) -> [Range<u32>; 2] {
    let nodes = world.query_widgets().unwrap_or_default();
    let window = world.shell.os_window.as_ref().map(|window| window.bounds);
    let client = client_bounds_from_nodes(&nodes, window);
    let sizes = [picture.width, picture.height];
    std::array::from_fn(|axis| {
        let scale = sizes[axis] as f32 / f32::from(client[axis + 2]);
        let pixel = |at: i16| (f32::from(at - client[axis]) * scale).max(0.0) as u32;
        let end = area[axis].saturating_add(area[axis + 2]);
        pixel(area[axis]).min(sizes[axis])..pixel(end).min(sizes[axis])
    })
}

/// How many pixels in the area of the screen have nearly this color.
fn close_pixels(world: &BddWorld, picture: &RgbaImage, area: [i16; 4], color: [u8; 3]) -> usize {
    let [columns, rows] = picture_area(world, picture, area);
    let is_close = |column: u32, row: u32| {
        let index = 4 * (row * picture.width + column) as usize;
        let shown = &picture.pixels[index..index + 3];
        shown.iter().zip(color).all(|(a, b)| a.abs_diff(b) < 25)
    };
    let in_row = |row| {
        columns
            .clone()
            .filter(move |column| is_close(*column, row))
            .count()
    };
    rows.map(in_row).sum()
}

/// A place in the view that is beside the fixture and beside the window.
pub(super) fn free_place(world: &BddWorld) -> [i16; 2] {
    super::occurrence_selection::empty_viewport_point(world)
}

/// Move the pointer to a free place, and see the preview of the copy there.
pub(super) fn preview_at_pointer(world: &mut BddWorld) {
    expect::status(world, &["Place components"]);
    let place = free_place(world);
    world.hover_at(place).expect("move the pointer");
    place_has_color(world, place, PREVIEW, true);
}

pub(super) fn place_copy(world: &mut BddWorld) {
    expect::status(world, &["Place components"]);
    let place = free_place(world);
    world
        .click_at(place)
        .expect("click a free place of the view");
    expect::status(world, &["Ready"]);
    refresh_assembly_state(world);
    world.assembly.active_dialog = None;
}
