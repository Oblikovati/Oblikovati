// SPDX-License-Identifier: GPL-2.0-only
//! Actions of the user that need more than the name of one control (#4404).

use super::live_controls::{center, click_node, control, eventually, nodes};
use crate::{a11y::A11yNode, world::BddWorld};

/// The box above the list of recent documents.
pub(crate) const ALL_RECENT: &str = "Select all recent documents";
const RECENT_ROW: &str = "Select ";

/// Click the tab of an open document. A tab does not show the file extension at all times.
pub(crate) fn activate_document_tab(world: &mut BddWorld, file: &str) {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let tab = eventually("tab of the document", || {
        control(world, "tab", file).or_else(|_| control(world, "tab", stem))
    });
    click_node(world, &tab);
}

/// The boxes of the rows, from the top to the bottom.
fn recent_boxes(world: &BddWorld) -> Vec<A11yNode> {
    let mut boxes = nodes(world);
    boxes.retain(|it| {
        it.role.contains("check") && it.name.starts_with(RECENT_ROW) && it.name != ALL_RECENT
    });
    boxes.sort_by_key(|it| it.bounds.map(|place| place[1]));
    boxes
}

/// Click the box of one row, counted from the top, when it does not have this state.
pub(crate) fn check_recent_row(world: &mut BddWorld, row: usize, checked: bool) {
    let found = eventually("box of the recent row", || {
        let mut boxes = recent_boxes(world);
        let count = boxes.len();
        let message = || format!("expected a row {row}, got {count} rows");
        (row < count)
            .then(|| boxes.swap_remove(row))
            .ok_or_else(message)
    });
    assert_ne!(
        found.checked, checked,
        "{}: expected another state before the click",
        found.name
    );
    click_node(world, &found);
}

/// Click the box above the list.
pub(crate) fn click_recent_header(world: &mut BddWorld) {
    let header = eventually("box above the recent rows", || {
        control(world, "check box", ALL_RECENT)
    });
    click_node(world, &header);
}

/// The command in the quick access toolbar. The ribbon can show the same command below it.
pub(crate) fn quick_access_icon(world: &BddWorld, command: &str) -> A11yNode {
    eventually("quick access icon", || {
        let undo = control(world, "button", "Undo")?.bounds;
        let [_, top, _, height] = undo.ok_or("Undo: expected a place on the screen")?;
        let in_row = |it: &A11yNode| {
            let place = it.bounds.map(|place| place[1]);
            it.name == command && place.is_some_and(|y| (y - top).abs() < height)
        };
        let found = nodes(world).into_iter().find(in_row);
        found.ok_or_else(|| format!("expected {command:?} in the row of Undo"))
    })
}

/// Open the menu of a command in the quick access toolbar.
pub(crate) fn open_quick_access_menu(world: &mut BddWorld, command: &str) {
    let icon = center(&quick_access_icon(world, command));
    world.right_click_at(icon).expect("right-click the icon");
}
