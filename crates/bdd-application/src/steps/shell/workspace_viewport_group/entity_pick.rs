// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on the front face of a solid and on the items of a 3D sketch, and what the view
//! shows for the selected item (#4429).

use super::{
    common::{open_fixture, set_view_orientation},
    spatial_pick::pixel_of,
};
use crate::{
    a11y::A11yNode,
    steps::{
        camera_view::Space,
        drawing::frame_probe::pictures_at,
        shell::live_controls::{await_absent, await_control, eventually, nodes},
    },
    world::BddWorld,
};
use oblikovati_api::types::FRONT_VIEW_ORIENTATION;

pub(super) const SOLID: &str = "fixtures/cad/docking-visible-solid-current.opd";
/// The toolbar that the window shows for the selected items.
const TOOLBAR: &str = "Selection toolbar";
/// The place of the last click on an item.
const CLICK: &str = "click on an item of the model";
/// A place on the front face in centimeters, away from its sketch lines and its dimensions.
const ON_FACE: Space = [2.1, 1.2, 0.];
/// The farthest distance in pixels from the pointer to a toolbar beside it.
const BESIDE: i16 = 40;
/// Half the side of the square on the face that shows its color, and its distance to the click.
/// The cue and the toolbar are above the click.
const PATCH: i16 = 8;
const PATCH_BELOW: i16 = 30;
/// The two teal colors for selected geometry in the default color scheme on a dark background: one
/// for the edges of a face, and Crisp Teal for the other items.
const SELECTED_EDGES: [[u8; 3]; 2] = [[94, 234, 212], [45, 212, 191]];
/// The border of the face crosses at least this number of the probes in the view.
const BORDER_PROBES: usize = 100;

/// Open the solid and look straight at its front face; nothing is selected.
pub(super) fn open_front_face(world: &mut BddWorld) {
    open_fixture(world, SOLID);
    set_view_orientation(world, FRONT_VIEW_ORIENTATION);
    crate::steps::shell::verify::selection_count(world, 0);
}

/// The place of the click on the front face, on the screen.
pub(super) fn face_place(world: &BddWorld) -> [i16; 2] {
    pixel_of(world, ON_FACE)
}

pub(super) fn click_face(world: &mut BddWorld) {
    let place = face_place(world);
    click_item(world, place);
}

/// Click an item of the model and keep the place for the check of what appears beside it.
pub(super) fn click_item(world: &mut BddWorld, [x, y]: [i16; 2]) {
    let places = &mut world.shell.places_before;
    places.insert(CLICK.into(), [x, y, 0, 0]);
    world.click_at([x, y]).expect("click an item of the model");
}

/// A place of the view beside the model, the browser, the view cube, and the navigation bar.
pub(super) fn click_empty_space(world: &mut BddWorld) {
    let [x, y, width, height] = world.window_bounds().expect("bounds of the window");
    let place = [x + width - 120, y + height - 160];
    world.click_at(place).expect("click beside the model");
}

/// The selected items are one face.
pub(super) fn expect_face_selected(world: &BddWorld) {
    eventually("selected face", || {
        let client = world.client()?;
        let selected = client.model().selection();
        let selected = selected.map_err(|cause| format!("model.selection: {cause}"))?;
        let refs = selected.refs.clone().unwrap_or_default();
        let is_face = refs.len() == 1 && refs[0].contains("face");
        let message = || format!("model.selection: expected one face, got {selected:?}");
        is_face.then_some(()).ok_or_else(message)
    });
}

/// The surface of the front face is teal, or it has the color of the material.
pub(super) fn expect_tint(world: &mut BddWorld, tinted: bool) {
    let [x, y] = face_place(world);
    let patch = [x - PATCH, y + PATCH_BELOW, 2 * PATCH, 2 * PATCH];
    eventually("color of the front face", || {
        let colors = pictures_at(world, &[patch], 8).remove(0);
        let teal = colors.iter().filter(|it| is_teal(**it)).count();
        let message = || format!("expected teal = {tinted}, got {:?}", colors[0]);
        let is_tinted = teal * 2 > colors.len();
        (is_tinted == tinted).then_some(()).ok_or_else(message)
    });
}

/// The front face has a border in the color of selected geometry, or it has none.
pub(super) fn expect_border(world: &mut BddWorld, selected: bool) {
    let [left, top, width, height] = world.window_bounds().expect("bounds of the window");
    let view = [
        left + width / 4,
        top + height / 6,
        width * 3 / 5,
        height / 2,
    ];
    eventually("border of the front face", || {
        let colors = pictures_at(world, &[view], 450).remove(0);
        let border = colors.iter().filter(|it| is_edge(**it)).count();
        let message = || format!("expected selected = {selected}, got {border} teal points");
        let is_right = if selected {
            border > BORDER_PROBES
        } else {
            border == 0
        };
        is_right.then_some(()).ok_or_else(message)
    });
}

fn is_teal([red, green, blue]: [u8; 3]) -> bool {
    green > red.saturating_add(20) && blue > red.saturating_add(20)
}

fn is_edge(color: [u8; 3]) -> bool {
    SELECTED_EDGES.iter().any(|edge| {
        let mut parts = color.into_iter().zip(*edge);
        parts.all(|(shown, wanted)| shown.abs_diff(wanted) < 12)
    })
}

/// The cue beside the click names the selected item, or no cue has this name.
pub(super) fn expect_cue(world: &BddWorld, name: &str, shown: bool) {
    eventually("cue of the selected item", || {
        let nodes = nodes(world);
        let found = nodes.iter().find(|it| it.name == name);
        let message = || format!("cue {name:?}: expected shown = {shown}, got {found:?}");
        (found.is_some() == shown).then_some(()).ok_or_else(message)
    });
}

/// The toolbar of the selected items is beside the pointer, or it is closed.
pub(super) fn expect_toolbar(world: &BddWorld, shown: bool) {
    if !shown {
        return await_absent(world, "tool bar", TOOLBAR);
    }
    let toolbar = await_control(world, "tool bar", TOOLBAR);
    let place = toolbar.bounds.expect("a toolbar on the screen");
    let click = world.shell.places_before.get(CLICK);
    let [x, y, ..] = *click.expect("a click on an item of the model");
    let pointer = [x, y];
    let distance = distance_to(place, pointer);
    assert!(
        distance <= BESIDE,
        "toolbar {place:?}: expected it within {BESIDE} points of {pointer:?}, got {distance}"
    );
}

/// The larger of the level and the upright distance from a point to a rectangle.
fn distance_to([left, top, width, height]: [i16; 4], [x, y]: [i16; 2]) -> i16 {
    let outside = |at: i16, low: i16, size: i16| (low - at).max(at - low - size).max(0);
    outside(x, left, width).max(outside(y, top, height))
}

pub(super) fn right_click_face(world: &mut BddWorld) {
    let place = face_place(world);
    world
        .right_click_at(place)
        .expect("right-click the front face");
}

/// The commands around the pointer are buttons; the commands of the list below them are rows.
pub(super) fn expect_radial(world: &BddWorld, commands: &[&str]) {
    expect_in_menu(world, "button", commands);
}

/// The list below the radial commands has these rows.
pub(super) fn expect_menu_rows(world: &BddWorld, rows: &[&str]) {
    expect_in_menu(world, "list item", rows);
}

fn expect_in_menu(world: &BddWorld, role: &str, wanted: &[&str]) {
    eventually("commands of the context menu", || {
        let nodes = nodes(world);
        let names = names_in_menu(&nodes, role)?;
        let missing: Vec<_> = wanted.iter().filter(|it| !names.contains(it)).collect();
        let message = || format!("{role}: expected also {missing:?}, got {names:?}");
        missing.is_empty().then_some(()).ok_or_else(message)
    });
}

/// The names of the controls of `role` in the bounds of the open menu.
fn names_in_menu<'a>(nodes: &'a [A11yNode], role: &str) -> Result<Vec<&'a str>, String> {
    let menu = nodes.iter().rfind(|it| it.role == "menu");
    let area = menu
        .and_then(|it| it.bounds)
        .ok_or("expected an open menu")?;
    let is_inside = |node: &&A11yNode| node.center().is_some_and(|at| distance_to(area, at) == 0);
    let found = nodes.iter().filter(|it| it.role == role).filter(is_inside);
    Ok(found.map(|it| it.name.as_str()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_to_a_rectangle_is_zero_in_it() {
        let place = [10, 20, 30, 40];
        assert_eq!(distance_to(place, [25, 50]), 0);
        assert_eq!(distance_to(place, [4, 50]), 6);
        assert_eq!(distance_to(place, [45, 70]), 10);
    }

    #[test]
    fn only_the_selection_color_is_a_selected_border() {
        assert!(is_edge([94, 234, 212]) && is_edge([45, 212, 191]));
        assert!(!is_edge([200, 200, 200]) && !is_edge([61, 217, 102]));
        assert!(is_teal([80, 130, 128]) && !is_teal([140, 140, 145]));
    }
}
