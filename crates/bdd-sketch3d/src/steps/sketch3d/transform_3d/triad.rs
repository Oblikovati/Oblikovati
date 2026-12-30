// SPDX-License-Identifier: GPL-2.0-only
//! The triad, the fields, and the geometry of 3D Transform, as the window shows them (#4430).

use crate::{
    a11y::A11yNode,
    steps::sketch3d::{
        constraint_ops::set_camera_view,
        pick_colour,
        shared_live::{active_sketch3d_index, sketch3d_entities, viewport_offset},
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

pub(super) const TRIAD: &str = "Transform Triad";
const SHOW_TIME: Duration = Duration::from_secs(5);
/// A mark on a point is at most this far from it, in pixels.
const NEAR: i16 = 3;
const FIRST_VALUES: &str = "3D Transform: values before the drag";
const GEOMETRY: &str = "3D Transform: geometry before the command";
/// The middle of the first segment, in centimeters.
const MIDDLE: [f64; 3] = [-1.0, 0.0, 0.0];
/// The places on the first segment to the left and to the right of its middle.
const SIDES: [[f64; 3]; 2] = [[-1.7, 0.0, 0.0], [-0.3, 0.0, 0.0]];

/// The visible control that has exactly this name.
pub(super) fn shown(world: &BddWorld, name: &str) -> A11yNode {
    let found = wait_for(SHOW_TIME, || {
        let nodes = world.query_widgets().ok()?;
        on_screen(&nodes, name).cloned()
    });
    found.unwrap_or_else(|| panic!("{name:?}: expected it on the screen, found none"))
}

fn on_screen<'a>(nodes: &'a [A11yNode], name: &str) -> Option<&'a A11yNode> {
    let is_it = |node: &&A11yNode| node.name == name && node.center().is_some();
    nodes.iter().rfind(is_it)
}

pub(super) fn assert_absent(world: &BddWorld, name: &str) {
    let gone = wait_for(SHOW_TIME, || {
        let nodes = world.query_widgets().ok()?;
        on_screen(&nodes, name).is_none().then_some(())
    });
    assert!(gone.is_some(), "{name:?}: expected it to close");
}

pub(super) fn place(world: &BddWorld, name: &str) -> [i16; 2] {
    let node = shown(world, name);
    let center = node.center();
    center.unwrap_or_else(|| panic!("{name:?}: expected a place on the screen, got {node:?}"))
}

/// The triad is at the point that the camera looks at.
pub(super) fn assert_at_target(world: &BddWorld) {
    let ([x, y], [cx, cy]) = (place(world, TRIAD), viewport_offset(world, 0, 0));
    let is_near = (x - cx).abs() <= NEAR && (y - cy).abs() <= NEAR;
    assert!(is_near, "triad: expected at {cx},{cy}, got {x},{y}");
}

/// Look at the middle of the first segment from the front, or from a direction that shows the
/// three axes.
pub(super) fn aim_front(world: &mut BddWorld) {
    let [x, y, z] = MIDDLE;
    set_camera_view(world, [x, y, z + 15.0], MIDDLE, "transform-front");
}

pub(super) fn aim_oblique(world: &mut BddWorld) {
    let [x, y, z] = MIDDLE;
    let eye = [x + 8.0, y + 6.0, z + 10.0];
    set_camera_view(world, eye, MIDDLE, "transform-oblique");
}

/// The arm of an axis from the center of the triad, in pixels.
pub(super) fn arm(world: &BddWorld, name: &str) -> [i16; 2] {
    let ([x, y], [cx, cy]) = (place(world, name), place(world, TRIAD));
    [x - cx, y - cy]
}

/// Drag a handle. Its fields open at the press, thus a click first shows their first values.
pub(super) fn drag_handle(world: &mut BddWorld, handle: &str, fields: &[&str], way: [i16; 2]) {
    let from = place(world, handle);
    world.click_at(from).expect("press the handle");
    let first = values(world, fields);
    world.sketch.kv.insert(FIRST_VALUES.into(), first.join(" "));
    let to = [from[0] + way[0], from[1] + way[1]];
    world.drag_between(from, to, 8).expect("drag the handle");
    let now = values(world, fields);
    let all_differ = first.iter().zip(&now).all(|(a, b)| a != b);
    assert!(
        all_differ,
        "drag of {handle}: expected new values, got {now:?}"
    );
}

fn values(world: &BddWorld, fields: &[&str]) -> Vec<String> {
    let value = |name: &&str| shown(world, name).value;
    fields.iter().map(value).collect()
}

pub(super) fn assert_first_values(world: &BddWorld, wanted: &str) {
    let first = world.sketch.kv.get(FIRST_VALUES).map(String::as_str);
    assert_eq!(first, Some(wanted), "values when the fields opened");
}

/// The view shows the first segment in the color of a selected item. An arm of the triad can be
/// in front of one half of the segment, thus the check looks at the other half.
pub(super) fn assert_segment_highlighted(world: &mut BddWorld) {
    aim_front(world);
    let is_left_hidden = ["Move X", "Move Y"]
        .iter()
        .any(|name| arm(world, name)[0] < -NEAR);
    let at = SIDES[usize::from(is_left_hidden)];
    let [x, y, z] = at;
    set_camera_view(world, [x, y, z + 15.0], at, "transform-selected");
    pick_colour::is_highlighted(world);
}

pub(super) fn assert_segment_plain(world: &mut BddWorld) {
    aim_front(world);
    pick_colour::is_plain(world);
}

pub(super) fn note_geometry(world: &mut BddWorld) {
    let now = geometry(world);
    world.sketch.kv.insert(GEOMETRY.into(), now);
}

pub(super) fn assert_same_geometry(world: &BddWorld) {
    let before = world.sketch.kv.get(GEOMETRY);
    assert_eq!(before, Some(&geometry(world)), "3D sketch geometry");
}

fn geometry(world: &BddWorld) -> String {
    let entities = sketch3d_entities(world, active_sketch3d_index(world));
    let places = entities.iter().map(|it| (it.id, &it.kind, &it.points));
    format!("{:?}", places.collect::<Vec<_>>())
}
