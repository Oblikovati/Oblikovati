// SPDX-License-Identifier: GPL-2.0-only
//! Open a list or a menu, read its rows, and choose one.

use super::{
    form, pictures,
    windows::{self, EDITOR},
};
use crate::{
    a11y::A11yNode,
    steps::shell::live_controls::{click_node, eventually, nodes},
    world::BddWorld,
};

/// Wait until the list or the image slot shows a value.
pub(super) fn check(world: &BddWorld, label: &str, wanted: &str) {
    eventually("list of an editor", || {
        let shown = form::find(world, label)?.value;
        let message = || format!("{label}: expected {wanted:?}, got {shown:?}");
        (shown == wanted).then_some(()).ok_or_else(message)
    });
}

/// Open the list of a field. The rows follow the field in the tree.
pub(super) fn open(world: &mut BddWorld, label: &str) {
    let node = form::show(world, label);
    click_node(world, &node);
    world.shell.appearance.list = Some(node.name);
    eventually("rows of a list", || {
        let has_rows = !rows(world).is_empty();
        let message = || format!("{label}: expected rows after a click");
        has_rows.then_some(()).ok_or_else(message)
    });
}

/// Open the menu of an image slot, for example "Generic Image".
pub(super) fn open_image_menu(world: &mut BddWorld, slot: &str) {
    let node = form::show(world, &format!("{slot} Menu"));
    click_node(world, &node);
    world.shell.appearance.list = Some("Menu".into());
    eventually("rows of the image menu", || {
        let has_rows = !rows(world).is_empty();
        has_rows.then_some(()).ok_or("expected an open menu".into())
    });
}

/// The rows of the open list or of the last open menu.
pub(super) fn rows(world: &BddWorld) -> Vec<A11yNode> {
    let list = world.shell.appearance.list.as_deref();
    let list = list.expect("a step before this one opens a list or a menu");
    let nodes = nodes(world);
    let start = nodes.iter().rposition(|node| node.name == list);
    let after = start.map_or(&[][..], |start| &nodes[start + 1..]);
    let left = after
        .first()
        .and_then(|node| node.bounds)
        .map(|area| area[0]);
    // The rows of a menu below another menu continue with the rows of that menu.
    let is_row =
        |node: &&A11yNode| node.role == "list item" && node.bounds.map(|area| area[0]) == left;
    after.iter().take_while(is_row).cloned().collect()
}

pub(super) fn pick(world: &mut BddWorld, row: &str) {
    pictures::remember(world);
    let node = eventually("row of a list", || {
        let rows = rows(world);
        let names: Vec<_> = rows.iter().map(|node| node.name.clone()).collect();
        let found = rows.into_iter().find(|node| node.name == row);
        found.ok_or_else(|| format!("row {row:?}: expected it in {names:?}"))
    });
    click_node(world, &node);
    world.shell.appearance.list = None;
}

pub(super) fn choose(world: &mut BddWorld, label: &str, row: &str) {
    open(world, label);
    pick(world, row);
    check(world, label, row);
}

/// The open list or menu has exactly these rows; the commands of an image are not a choice.
pub(super) fn offers(world: &BddWorld, wanted: &[&str]) {
    let is_command = |name: &String| name.starts_with("Edit ") || name.starts_with("Remove ");
    eventually("rows of the open list or menu", || {
        let rows = rows(world).into_iter().map(|node| node.name);
        let shown: Vec<_> = rows.filter(|name| !is_command(name)).collect();
        let message = || format!("expected {wanted:?}, got {shown:?}");
        (shown == wanted).then_some(()).ok_or_else(message)
    });
}

/// Close the open list or menu with a click on an empty place, if there is one.
pub(super) fn dismiss(world: &mut BddWorld) {
    if world.shell.appearance.list.is_none() {
        return;
    }
    let [x, y] = windows::blank_place(world, EDITOR);
    world.click_at([x, y]).expect("click beside the list");
    eventually("closed list", || {
        let is_closed = rows(world).is_empty();
        is_closed
            .then_some(())
            .ok_or("expected the list closed".into())
    });
    world.shell.appearance.list = None;
}
