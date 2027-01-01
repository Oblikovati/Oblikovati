// SPDX-License-Identifier: GPL-2.0-only
//! What a user does with the rows of the layers and the folders in the Model Browser (#4405).

use super::{
    tool_windows::fill_tool,
    tree_rows::{assert_in_one_folder, assert_no_row, assert_only_chosen},
};
use crate::{
    a11y::A11yNode,
    steps::shell::{
        browser_tree::tree::rows,
        live_controls::{await_control, center, click_menu_row, eventually},
    },
    world::BddWorld,
};
use oblikovati_bdd_core::{HeldDrag, KEYSYM_CONTROL_L};

/// The row with exactly this name, after it stopped to move.
fn still_row(world: &BddWorld, name: &str) -> A11yNode {
    let mut before = None;
    eventually("row of a layer", || {
        let row = rows(world).into_iter().find(|row| row.name == name);
        let row = row.ok_or_else(|| format!("expected the row {name:?}"))?;
        let is_still = before == Some(row.bounds);
        before = Some(row.bounds);
        is_still
            .then_some(row)
            .ok_or_else(|| format!("{name:?} moves"))
    })
}

/// The Model Browser has a row with exactly the name `name`.
///
/// # Example
/// `assert_row(world, "A");`
pub(crate) fn assert_row(world: &BddWorld, name: &str) {
    still_row(world, name);
}

fn place_of(world: &mut BddWorld, name: &str) -> [i16; 2] {
    let row = still_row(world, name);
    let row = world.scroll_into_view(row);
    center(&row.unwrap_or_else(|e| panic!("show the row {name:?}: {e}")))
}

/// Click the first row, and the other ones with the Ctrl key: these rows are then selected.
///
/// # Example
/// `select_layers(world, &["A", "B"]);`
pub(crate) fn select_layers(world: &mut BddWorld, names: &[&str]) {
    for (at, name) in names.iter().enumerate() {
        let place = place_of(world, name);
        let keys: &[u32] = if at == 0 { &[] } else { &[KEYSYM_CONTROL_L] };
        // A drag without a distance is a click.
        let clicked = world.drag_with(HeldDrag { button: 1, keys }, place, place);
        clicked.unwrap_or_else(|e| panic!("select {name:?} at {place:?}: {e}"));
    }
    let listed: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    assert_only_chosen(world, &listed, names);
}

/// Put the `layers` in this order into the new folder `folder`, which is then selected.
///
/// # Example
/// `folder_of(world, "Body", &["B", "A"]);`
pub(crate) fn folder_of(world: &mut BddWorld, folder: &str, layers: &[&str]) {
    select_layers(world, layers);
    fill_tool(world, "New Layer Folder", &[("Name", folder)]);
    assert_row(world, folder);
    if !layers.is_empty() {
        assert_in_one_folder(world, layers, &[]);
    }
}

/// Choose `choice` in the menu of the row `name`.
///
/// # Example
/// `choose_in_row_menu(world, "Folder1", "Move Selected Layers Here");`
pub(crate) fn choose_in_row_menu(world: &mut BddWorld, name: &str, choice: &str) {
    let place = place_of(world, name);
    world.right_click_at(place).expect("right-click the row");
    let _ = await_control(world, "menu", "Menu");
    click_menu_row(world, choice);
}

/// The Model Browser has no row with one of the `names`.
///
/// # Example
/// `assert_no_rows(world, &["Empty1", "Empty2"]);`
pub(crate) fn assert_no_rows(world: &BddWorld, names: &[&str]) {
    for name in names {
        assert_no_row(world, name);
    }
}
