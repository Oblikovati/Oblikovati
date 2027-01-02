// SPDX-License-Identifier: GPL-2.0-only
//! Read the rows of the tree from the window, and click them.

use crate::{
    a11y::A11yNode,
    steps::shell::live_controls::{
        await_absent, await_menu_row, click, click_menu_row, escape_until, eventually, menu_row,
        nodes,
    },
    world::BddWorld,
};
pub(crate) use oblikovati_bdd_core::steps::shell::browser_tree::tree::{
    choose, choose_in_menu, click_arrow, count_rows, expect_rows, names, open_menu, row, rows,
    set_open,
};

pub(super) const PLANES: [&str; 3] = ["YZ Plane", "XZ Plane", "XY Plane"];
pub(super) const AXES: [&str; 3] = ["X Axis", "Y Axis", "Z Axis"];
pub(super) const POINT: &str = "Center Point";

const FIRST_MENU_ROW: &str = "Expand All";

/// All rows of the Origin branch.
pub(super) fn origin_rows() -> Vec<&'static str> {
    PLANES.into_iter().chain(AXES).chain([POINT]).collect()
}

/// The row of the document is the first one of the tree.
pub(super) fn root(world: &BddWorld) -> A11yNode {
    eventually("row of the document", || {
        let first = rows(world).into_iter().next();
        first.ok_or_else(|| "expected a row in the browser, got none".to_owned())
    })
}

/// Wait until the window shows no tree.
pub(super) fn expect_none(world: &BddWorld) {
    eventually("closed browser", || {
        let names = names(world);
        let message = || format!("expected no rows, got {names:?}");
        names.is_empty().then_some(()).ok_or_else(message)
    });
}

/// Wait until the open menu has each of these rows.
pub(super) fn expect_menu(world: &BddWorld, rows: &[&str]) {
    for row in rows {
        let _ = await_menu_row(world, row);
    }
}

pub(super) fn expect_chosen(world: &BddWorld, start: &str, chosen: bool) {
    eventually("chosen row", || {
        let row = row(world, start);
        let message = || {
            let mut marked = rows(world);
            marked.retain(|it| it.checked);
            let marked: Vec<_> = marked.into_iter().map(|it| it.name).collect();
            format!("expected chosen = {chosen}, got {row:?}; chosen rows: {marked:?}")
        };
        (row.checked == chosen).then_some(()).ok_or_else(message)
    });
}

/// The last row that the browser marks as chosen.
///
/// # Example
/// `tree::chosen_row(world).name` is "UCS1" after a right-click on that row.
pub(crate) fn chosen_row(world: &BddWorld) -> A11yNode {
    eventually("chosen row", || {
        let chosen = rows(world).into_iter().rfind(|it| it.checked);
        chosen.ok_or_else(|| format!("expected one, got none of {:?}", names(world)))
    })
}

pub(crate) fn open_browser_menu(world: &mut BddWorld) {
    click(world, "button", "Model Browser menu");
    let _ = await_menu_row(world, FIRST_MENU_ROW);
}

pub(super) fn open_preferences(world: &mut BddWorld) {
    open_browser_menu(world);
    click_menu_row(world, "Display Preferences");
    let _ = await_menu_row(world, "Show Extended Names");
}

/// Choose a row of the display preferences, which open first when they are closed.
pub(super) fn choose_preference(world: &mut BddWorld, name: &str) {
    if menu_row(world, name).is_err() {
        close_menus(world);
        open_preferences(world);
    }
    click_menu_row(world, name);
}

/// Close the menu of the browser, if a step before left it open.
pub(super) fn close_menus(world: &mut BddWorld) {
    escape_until(world, |world| {
        !nodes(world).iter().any(|it| it.role == "menu")
    });
    await_absent(world, "menu", "Menu");
}
