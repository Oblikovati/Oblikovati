// SPDX-License-Identifier: GPL-2.0-only
//! Read the rows of the tree from the window, and click them.

use crate::a11y::A11yNode;
use crate::steps::shell::live_controls::{
    await_control, center, click_menu_row, eventually, nodes,
};
use crate::world::BddWorld;

pub const ROLE: &str = "tree item";

/// The distance from the left side of a branch to the middle of its arrow.
pub const ARROW: i16 = 8;

pub fn rows(world: &BddWorld) -> Vec<A11yNode> {
    let mut rows = nodes(world);
    rows.retain(|it| it.role == ROLE);
    rows
}

pub fn names(world: &BddWorld) -> Vec<String> {
    rows(world).into_iter().map(|it| it.name).collect()
}

/// The last row whose name starts with these words and continues, if at all, with a number.
///
/// # Example
/// `tree::row(world, "Extrusion")` finds "Extrusion1", and "Sketch" does not find "Sketches".
pub fn row(world: &BddWorld, start: &str) -> A11yNode {
    eventually("browser row", || {
        let mut all = rows(world);
        let found = all.iter().rposition(|it| is_named(&it.name, start));
        let message = || format!("expected {start:?}, got {:?}", names(world));
        found.map(|it| all.swap_remove(it)).ok_or_else(message)
    })
}

/// One part of the scenarios has an "Extrusion1" of "Sketch1", the other an "Extrude1" of "Profile".
pub fn is_named(name: &str, start: &str) -> bool {
    let has = |start: &str| name.strip_prefix(start).is_some_and(ends_name);
    let other = match start {
        "Extrusion" => "Extrude",
        "Sketch" => "Profile",
        same => same,
    };
    has(start) || has(other)
}

/// A number or a remark can follow a name, but a word makes another name: "Solid Bodies".
pub fn ends_name(rest: &str) -> bool {
    !rest.trim_start().starts_with(char::is_alphabetic)
}

/// Wait until the tree shows each of these rows, or none of them.
pub fn expect_rows(world: &BddWorld, wanted: &[&str], shown: bool) {
    eventually("browser rows", || {
        let names = names(world);
        let has = |start: &&&str| names.iter().any(|it| is_named(it, start));
        let wrong = wanted.iter().find(|it| has(it) != shown);
        let message = |it| format!("{it:?}: expected shown = {shown}, got {names:?}");
        wrong.map_or(Ok(()), |it| Err(message(it)))
    });
}

/// Open or fold a branch, if it is not yet so; the child tells its state.
///
/// # Example
/// `tree::set_open(world, ["Origin", "YZ Plane"], false)`
pub fn set_open(world: &mut BddWorld, [branch, child]: [&str; 2], open: bool) {
    expect_rows(world, &[branch], true);
    if (count_rows(world, child) > 0) != open {
        click_arrow(world, branch);
    }
    expect_rows(world, &[child], open);
}

/// How many rows have this start: a feature is below its body and below Features.
pub fn count_rows(world: &BddWorld, start: &str) -> usize {
    let names = names(world);
    names.iter().filter(|it| is_named(it, start)).count()
}

pub fn choose(world: &mut BddWorld, start: &str) {
    let place = center(&row(world, start));
    world.click_at(place).expect("click the row");
}

pub fn click_arrow(world: &mut BddWorld, start: &str) {
    let row = row(world, start);
    let [x, y, _, height] = row.bounds.expect("a row on the screen");
    let arrow = [x + ARROW, y + height / 2];
    world.click_at(arrow).expect("click the arrow");
}

/// Open the menu of a row and wait for it.
pub fn open_menu(world: &mut BddWorld, start: &str) {
    let place = center(&row(world, start));
    world.right_click_at(place).expect("right-click the row");
    let _ = await_control(world, "menu", "Menu");
}

pub fn choose_in_menu(world: &mut BddWorld, start: &str, choice: &str) {
    open_menu(world, start);
    click_menu_row(world, choice);
}
