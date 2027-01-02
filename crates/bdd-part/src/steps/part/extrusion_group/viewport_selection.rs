// SPDX-License-Identifier: GPL-2.0-only
//! What the window shows for a face or an edge that the user clicks without a command (#4432).

use crate::{
    a11y::A11yNode,
    steps::{
        part::{
            patterns_work_group::ops::{PlanarFace, dot, planar_faces},
            preview_view, solid_pick,
        },
        shell::live_controls::{await_absent, await_control, center, eventually, nodes},
        shell::verify,
    },
    world::BddWorld,
};

const TOOLBAR: &str = "Selection toolbar";
/// The camera of a new view looks from this side, with Y up.
pub(super) const UPPER_FRONT: [f64; 3] = [0.0, 1.0, 1.0];
pub(super) const LOWER_FRONT: [f64; 3] = [0.0, -1.0, 1.0];

/// Keep the picture of the model without a selection, then click the item in the view.
pub(super) fn click_edge(world: &mut BddWorld, side: [f64; 3]) {
    let edge = solid_pick::edge_toward(world, 0, side);
    verify::selection_count(world, 0);
    preview_view::keep_picture(world);
    solid_pick::click_edge(world, 0, &edge);
}

/// Click the flat face that is the farthest one of the first body toward `side`. The origin can
/// be on this face, thus the sign of its distance does not tell the side.
pub(super) fn click_face(world: &mut BddWorld, side: [f64; 3]) {
    let along = |face: &PlanarFace| dot(face.normal, side);
    let faces = planar_faces(world, 0).into_iter();
    let level = faces.filter(|face| along(face).abs() > 0.999); // tol:pick
    let far = |face: &PlanarFace| along(face) * face.offset;
    let face = level.max_by(|a, b| far(a).total_cmp(&far(b)));
    let face = face.unwrap_or_else(|| panic!("side {side:?}: expected a flat face"));
    verify::selection_count(world, 0);
    preview_view::keep_picture(world);
    solid_pick::click_face(world, 0, &face.key);
}

/// The selection is one item of `kind`, "face" or "edge", and the view shows it.
pub(super) fn is_selected(world: &mut BddWorld, kind: &str) {
    eventually("the selected item", || {
        let client = world.client()?;
        let selected = client.model().selection();
        let selected = selected.map_err(|cause| format!("model.selection: {cause}"))?;
        let refs = selected.refs.clone().unwrap_or_default();
        let is_kind = refs.len() == 1 && refs[0].contains(kind);
        let message = || format!("model.selection: expected one {kind}, got {selected:?}");
        is_kind.then_some(()).ok_or_else(message)
    });
    preview_view::picture_changes(world, true);
}

/// Nothing is selected, and the view is as it was before the click.
pub(super) fn is_neutral(world: &mut BddWorld) {
    verify::selection_count(world, 0);
    if preview_view::has_picture(world) {
        preview_view::picture_changes(world, false);
    }
}

/// The cue beside the pointer names the first selected item, such as "1. Face".
pub(super) fn has_cue(world: &BddWorld, name: &str) {
    eventually("the cue of the selected item", || {
        let nodes = nodes(world);
        let found = nodes.iter().any(|node| node.name == name);
        found
            .then_some(())
            .ok_or_else(|| format!("cue {name:?}: expected on the screen"))
    });
}

pub(super) fn has_toolbar(world: &BddWorld) {
    await_control(world, "tool bar", TOOLBAR);
}

pub(super) fn has_no_toolbar(world: &BddWorld) {
    await_absent(world, "tool bar", TOOLBAR);
}

/// The open menu has these commands: buttons around the pointer, or rows of the list.
pub(super) fn menu_offers(world: &BddWorld, role: &str, commands: &[&str]) {
    for command in commands {
        menu_command(world, role, command);
    }
}

/// Click a command of the open menu. The ribbon can have a button with the same name.
pub(super) fn choose_in_menu(world: &mut BddWorld, command: &str) {
    let place = menu_command(world, "button", command);
    world.click_at(place).expect("click the menu command");
}

fn menu_command(world: &BddWorld, role: &str, command: &str) -> [i16; 2] {
    eventually("a command of the menu", || {
        let nodes = nodes(world);
        let menu = nodes.iter().rfind(|node| node.role == "menu");
        let area = menu.and_then(|menu| menu.bounds);
        let area = area.ok_or("expected an open menu")?;
        let mut inside = nodes.iter().filter(|node| is_inside(area, node));
        let found = inside.find(|node| node.role == role && node.name.starts_with(command));
        found
            .map(center)
            .ok_or_else(|| format!("menu: expected the {role} {command:?}"))
    })
}

fn is_inside([left, top, width, height]: [i16; 4], node: &A11yNode) -> bool {
    let within =
        |[x, y]: [i16; 2]| (left..=left + width).contains(&x) && (top..=top + height).contains(&y);
    node.center().is_some_and(within)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_control_in_the_area_of_the_menu_is_a_command() {
        let at = |bounds| A11yNode {
            name: "Fillet".into(),
            role: "button".into(),
            bounds: Some(bounds),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        };
        assert!(is_inside([10, 10, 100, 50], &at([20, 20, 10, 10])));
        assert!(!is_inside([10, 10, 100, 50], &at([200, 20, 10, 10])));
    }
}
