// SPDX-License-Identifier: GPL-2.0-only
//! Read the rows of the tree from the window, and click them.

use crate::{
    a11y::A11yNode,
    steps::shell::live_controls::{
        await_absent, await_control, await_menu_row, center, click, click_menu_row, eventually,
        menu_row, nodes,
    },
    world::BddWorld,
};

pub(super) const PLANES: [&str; 3] = ["YZ Plane", "XZ Plane", "XY Plane"];
pub(super) const AXES: [&str; 3] = ["X Axis", "Y Axis", "Z Axis"];
pub(super) const POINT: &str = "Center Point";
const ROLE: &str = "tree item";
/// The distance from the left side of a branch to the middle of its arrow.
const ARROW: i16 = 8;
const FIRST_MENU_ROW: &str = "Expand All";

/// All rows of the Origin branch.
pub(super) fn origin_rows() -> Vec<&'static str> {
    PLANES.into_iter().chain(AXES).chain([POINT]).collect()
}

fn rows(world: &BddWorld) -> Vec<A11yNode> {
    let mut rows = nodes(world);
    rows.retain(|it| it.role == ROLE);
    rows
}

fn names(world: &BddWorld) -> Vec<String> {
    rows(world).into_iter().map(|it| it.name).collect()
}

/// The last row whose name starts with these words and continues, if at all, with a number.
///
/// # Example
/// `tree::row(world, "Extrusion")` finds "Extrusion1", and "Sketch" does not find "Sketches".
pub(crate) fn row(world: &BddWorld, start: &str) -> A11yNode {
    eventually("browser row", || {
        let mut all = rows(world);
        let found = all.iter().rposition(|it| is_named(&it.name, start));
        let message = || format!("expected {start:?}, got {:?}", names(world));
        found.map(|it| all.swap_remove(it)).ok_or_else(message)
    })
}

/// One part of the scenarios has an "Extrusion1" of "Sketch1", the other an "Extrude1" of "Profile".
fn is_named(name: &str, start: &str) -> bool {
    let has = |start: &str| name.strip_prefix(start).is_some_and(ends_name);
    let other = match start {
        "Extrusion" => "Extrude",
        "Sketch" => "Profile",
        same => same,
    };
    has(start) || has(other)
}

/// A number or a remark can follow a name, but a word makes another name: "Solid Bodies".
fn ends_name(rest: &str) -> bool {
    !rest.trim_start().starts_with(char::is_alphabetic)
}

/// The row of the document is the first one of the tree.
pub(super) fn root(world: &BddWorld) -> A11yNode {
    eventually("row of the document", || {
        let first = rows(world).into_iter().next();
        first.ok_or_else(|| "expected a row in the browser, got none".to_owned())
    })
}

/// Wait until the tree shows each of these rows, or none of them.
pub(super) fn expect_rows(world: &BddWorld, wanted: &[&str], shown: bool) {
    eventually("browser rows", || {
        let names = names(world);
        let has = |start: &&&str| names.iter().any(|it| is_named(it, start));
        let wrong = wanted.iter().find(|it| has(it) != shown);
        let message = |it| format!("{it:?}: expected shown = {shown}, got {names:?}");
        wrong.map_or(Ok(()), |it| Err(message(it)))
    });
}

/// Wait until the window shows no tree.
pub(super) fn expect_none(world: &BddWorld) {
    eventually("closed browser", || {
        let names = names(world);
        let message = || format!("expected no rows, got {names:?}");
        names.is_empty().then_some(()).ok_or_else(message)
    });
}

/// Open or fold a branch, if it is not yet so; the child tells its state.
///
/// # Example
/// `tree::set_open(world, ["Origin", "YZ Plane"], false)`
pub(crate) fn set_open(world: &mut BddWorld, [branch, child]: [&str; 2], open: bool) {
    expect_rows(world, &[branch], true);
    if (count_rows(world, child) > 0) != open {
        click_arrow(world, branch);
    }
    expect_rows(world, &[child], open);
}

/// Wait until the open menu has each of these rows.
pub(super) fn expect_menu(world: &BddWorld, rows: &[&str]) {
    for row in rows {
        let _ = await_menu_row(world, row);
    }
}

/// How many rows have this start: a feature is below its body and below Features.
pub(super) fn count_rows(world: &BddWorld, start: &str) -> usize {
    let names = names(world);
    names.iter().filter(|it| is_named(it, start)).count()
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

pub(crate) fn choose(world: &mut BddWorld, start: &str) {
    let place = center(&row(world, start));
    world.click_at(place).expect("click the row");
}

pub(super) fn click_arrow(world: &mut BddWorld, start: &str) {
    let row = row(world, start);
    let [x, y, _, height] = row.bounds.expect("a row on the screen");
    let arrow = [x + ARROW, y + height / 2];
    world.click_at(arrow).expect("click the arrow");
}

/// Open the menu of a row and wait for it.
pub(crate) fn open_menu(world: &mut BddWorld, start: &str) {
    let place = center(&row(world, start));
    world.right_click_at(place).expect("right-click the row");
    let _ = await_control(world, "menu", "Menu");
}

pub(crate) fn choose_in_menu(world: &mut BddWorld, start: &str, choice: &str) {
    open_menu(world, start);
    click_menu_row(world, choice);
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
    for _ in 0..3 {
        if !nodes(world).iter().any(|it| it.role == "menu") {
            return;
        }
        world.tap_key("Escape").expect("close a menu");
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    await_absent(world, "menu", "Menu");
}
