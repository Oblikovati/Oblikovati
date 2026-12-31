// SPDX-License-Identifier: GPL-2.0-only
//! Edit Coordinate System in the live window: the triad, its menu, and the browser (#4430).

use super::{
    frame_place::{self, round_face},
    new_sketch_tool::{model_pixel, show_origin},
    ops,
};
use crate::{
    steps::{
        expect,
        shell::{
            browser_tree::tree,
            live_controls::{click_menu_row, eventually, nodes},
        },
    },
    world::BddWorld,
};

const COMMAND: &str = "Edit Coordinate System";
const SKETCH: &str = "Sketch3";
const TRIAD: &str = "Transform Triad";
pub(super) const ORIGIN: &str = "Sketch Origin";
pub(super) const X_AXIS: &str = "Sketch X Axis";
pub(super) const Y_AXIS: &str = "Sketch Y Axis";
const PARTS: [&str; 4] = [TRIAD, ORIGIN, X_AXIS, Y_AXIS];
pub(super) const START: &str = "edit frame: Sketch3 before the command";
const TRIAD_START: &str = "edit frame: the triad before a change";
/// A mark on a point is at most this far from it, in pixels.
const NEAR: i16 = 3;
/// The shortest arm that shows a direction, in pixels.
const ARM: i16 = 20;

/// Choose the command in the menu of the sketch row.
///
/// # Example
/// `frame_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    frame_place::keep(world, START);
    frame_place::keep_solid(world);
    tree::choose_in_menu(world, SKETCH, COMMAND);
    is_shown(world);
}

pub(super) fn open_menu_of_sketch(world: &mut BddWorld) {
    frame_place::keep(world, START);
    frame_place::keep_solid(world);
    tree::open_menu(world, SKETCH);
}

pub(super) fn choose_in_open_menu(world: &mut BddWorld) {
    click_menu_row(world, COMMAND);
}

pub(super) fn is_shown(world: &BddWorld) {
    for part in PARTS {
        let _ = place(world, part);
    }
    expect::status(world, &["Select Origin, X-axis, or Y-axis to align"]);
}

pub(super) fn is_closed(world: &BddWorld) {
    eventually("the end of the command", || {
        let nodes = nodes(world);
        let left = nodes
            .iter()
            .find(|node| PARTS.contains(&node.name.as_str()));
        left.map_or(Ok(()), |node| {
            Err(format!("expected no triad, got {node:?}"))
        })
    });
    expect::panel_open(world, &[COMMAND], false);
}

fn place(world: &BddWorld, name: &str) -> [i16; 2] {
    eventually("part of the triad", || {
        let nodes = nodes(world);
        let found = nodes.iter().rfind(|node| node.name == name);
        let center = found.and_then(|node| node.center());
        center.ok_or_else(|| format!("{name:?}: expected it on the screen, got {found:?}"))
    })
}

pub(super) fn click_part(world: &mut BddWorld, name: &str) {
    let at = place(world, name);
    world.click_at(at).expect("click the part of the triad");
}

/// Click the origin of the triad, then the round edge of the solid.
pub(super) fn relocate_to_round_edge(world: &mut BddWorld) {
    keep_triad(world);
    click_part(world, ORIGIN);
    expect::status(world, &["circular edge"]);
    let (center, radius) = round_face(world);
    let side = radius * std::f64::consts::FRAC_1_SQRT_2;
    let edge = model_pixel(world, [center[0], center[1] + side, center[2] + side]);
    world.click_at(edge).expect("click the round edge");
}

/// The triad is at the center of the round face, and the sketch did not move.
pub(super) fn is_at_round_face(world: &BddWorld) {
    let [x, y] = model_pixel(world, round_face(world).0);
    eventually("place of the triad", || {
        let [tx, ty] = place(world, TRIAD);
        let is_near = (tx - x).abs() <= NEAR && (ty - y).abs() <= NEAR;
        let message = || format!("expected {x},{y}, got {tx},{ty}");
        is_near.then_some(()).ok_or_else(message)
    });
    frame_place::settles(world, START, true);
}

/// Choose an axis of the Origin branch in the browser.
pub(super) fn choose_origin_axis(world: &mut BddWorld, axis: &str) {
    show_origin(world);
    tree::choose(world, axis);
}

/// The way of an arm on the screen: right and up are positive.
fn way(world: &BddWorld, name: &str) -> [i16; 2] {
    let ([x, y], [cx, cy]) = (place(world, name), place(world, TRIAD));
    [x - cx, cy - y].map(|part| if part.abs() < ARM { 0 } else { part.signum() })
}

fn ways(world: &BddWorld) -> [[i16; 2]; 2] {
    [X_AXIS, Y_AXIS].map(|name| way(world, name))
}

/// The arms of X and Y have these directions, and the sketch did not move.
///
/// # Example
/// `frame_tool::preview_has(world, [[-1, 0], [0, -1]])` for X to the left and Y down.
pub(super) fn preview_has(world: &BddWorld, wanted: [[i16; 2]; 2]) {
    eventually("directions of the triad", || {
        let got = ways(world);
        let message = || format!("expected X and Y at {wanted:?}, got {got:?}");
        (got == wanted).then_some(()).ok_or_else(message)
    });
    frame_place::settles(world, START, true);
}

fn triad(world: &BddWorld) -> String {
    format!("{:?}", PARTS.map(|part| place(world, part)))
}

pub(super) fn keep_triad(world: &mut BddWorld) {
    let now = triad(world);
    world.sketch.kv.insert(TRIAD_START.into(), now);
}

pub(super) fn triad_is_kept(world: &BddWorld, same: bool) {
    let before = world.sketch.kv.get(TRIAD_START).cloned();
    let before = before.expect("an earlier step keeps the triad");
    eventually("triad", || {
        let now = triad(world);
        let message = || format!("expected same = {same} as {before}, got {now}");
        ((now == before) == same).then_some(()).ok_or_else(message)
    });
}

/// Right-click beside the triad, then click a command of the menu.
pub(super) fn choose_in_view_menu(world: &mut BddWorld, row: &str) {
    let [x, y] = place(world, TRIAD);
    let beside = [x + 2 * ARM, y + 2 * ARM];
    world
        .right_click_at(beside)
        .expect("right-click in the view");
    let at = eventually("command of the menu", || place_in_menu(world, row));
    world.click_at(at).expect("click the command");
}

/// The panel also has an OK, thus only a control inside the menu is the right one.
fn place_in_menu(world: &BddWorld, row: &str) -> Result<[i16; 2], String> {
    let nodes = nodes(world);
    let menu = nodes.iter().rfind(|node| node.role == "menu");
    let area = menu.and_then(|menu| menu.bounds);
    let [left, top, width, height] = area.ok_or("expected an open menu, got none")?;
    let is_inside =
        |[x, y]: &[i16; 2]| (left..=left + width).contains(x) && (top..=top + height).contains(y);
    let same = nodes.iter().filter(|node| node.name == row && node.enabled);
    let mut places = same.filter_map(|node| node.center());
    let found = places.find(is_inside);
    found.ok_or_else(|| format!("{row:?}: expected it enabled in the menu {area:?}"))
}

pub(super) fn look_right(world: &BddWorld) {
    ops::set_view_orientation(world, "RIGHT");
}
