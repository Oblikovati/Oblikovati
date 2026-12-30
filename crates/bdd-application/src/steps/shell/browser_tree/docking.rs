// SPDX-License-Identifier: GPL-2.0-only
//! The user drags the Model tab: the browser floats over the view, or docks at a side.

use super::layout::{
    Place, assert_near, browser, change_layout, home_tab, place, ribbon_end, status, window,
};
use super::tree;
use crate::{
    steps::shell::live_controls::{await_control, center, eventually},
    world::BddWorld,
};
use cucumber::{then, when};

/// The drop target at a side of the workspace starts at the side itself.
const IN_TARGET: i16 = 14;
/// A floating panel leaves the side of the window by more than this.
const FREE: i16 = 60;
const STEPS: usize = 24;

fn drag_tab_to(world: &mut BddWorld, to: [i16; 2]) {
    change_layout(world);
    let from = center(&await_control(world, "tab", "Model"));
    world
        .drag_between(from, to, STEPS)
        .expect("drag the Model tab");
}

/// The middle between the ribbon and the status area, where the side targets are.
fn middle_row(world: &BddWorld) -> i16 {
    let [_, y, _, height] = place(&await_control(world, "tool bar", "Ribbon"));
    (y + height + status(world)[1]) / 2
}

#[when("I drag the Model tab into the viewport and release it")]
#[when("the user drags the Model tab into the viewport and release it")]
#[when("the user drags the model browser by its header into the viewport")]
#[when("I drag the model browser by its header into the viewport")]
pub(crate) fn float(world: &mut BddWorld) {
    let [left, _, width, _] = window(world);
    // Not the center: there is the target that makes a tab beside the document.
    let to = [left + width * 2 / 5, middle_row(world) - 120];
    drag_tab_to(world, to);
}

#[when("I drag the Model tab to the left edge and release it")]
#[when("the user drags the floating Model tab to the left edge and release it")]
#[when("I drag the floating Model tab to the left edge and release it")]
#[when("the user drags the Model tab to the left edge and release it")]
#[when("the user drags the floating browser by its header to the left edge of the workspace")]
#[when("the user drags its header to the left edge of the workspace")]
#[when("I drag the floating browser by its header to the left edge of the workspace")]
#[when("I drag its header to the left edge of the workspace")]
#[when("I drag the floating browser header to the left edge of the workspace")]
#[when("the user drags the floating browser header to the left edge of the workspace")]
pub(crate) fn dock_left(world: &mut BddWorld) {
    drag_tab_to(world, left_target(world));
}

/// The drop target that docks a panel at the left side of the workspace.
///
/// # Example
/// `world.drag_between(title, left_target(world), 24)`
pub(in crate::steps::shell) fn left_target(world: &BddWorld) -> [i16; 2] {
    [window(world)[0] + IN_TARGET, middle_row(world)]
}

#[when("I drag the Model tab to the right edge and release it")]
#[when("the user drags the Model tab to the right edge and release it")]
#[when("the user drags its header to the right edge of the workspace")]
#[when("I drag its header to the right edge of the workspace")]
pub(crate) fn dock_right(world: &mut BddWorld) {
    drag_tab_to(world, right_target(world));
}

/// The drop target that docks a panel at the right side of the workspace.
///
/// # Example
/// `world.drag_between(title, right_target(world), 24)`
pub(in crate::steps::shell) fn right_target(world: &BddWorld) -> [i16; 2] {
    let [left, _, width, _] = window(world);
    [left + width - IN_TARGET, middle_row(world)]
}

pub(crate) fn dock_top(world: &mut BddWorld) {
    let [left, _, width, _] = window(world);
    let to = [left + width / 2, ribbon_end(world) + IN_TARGET];
    drag_tab_to(world, to);
}

pub(crate) fn dock_bottom(world: &mut BddWorld) {
    let [left, _, width, _] = window(world);
    let to = [left + width / 2, status(world)[1] - IN_TARGET];
    drag_tab_to(world, to);
}

/// Wait until the browser and the view are in the places that the rule gives.
fn await_places(world: &BddWorld, what: &str, is_right: impl Fn(Place, i16) -> bool) {
    eventually(what, || {
        let (tree, view) = (browser(world), home_tab(world)[0]);
        let message = || format!("expected another place, got tree {tree:?} and view {view}");
        is_right(tree, view).then_some(()).ok_or_else(message)
    });
}

#[then("the browser becomes a floating panel over the viewport")]
#[then("the model browser becomes a floating panel over the viewport")]
pub(crate) fn is_floating(world: &mut BddWorld) {
    let [left, _, width, _] = window(world);
    await_places(world, "floating browser", |[x, _, wide, _], view| {
        x > left + FREE && x + wide < left + width - FREE && view < x
    });
}

#[then("the viewport occupies the space formerly used by the docked panel")]
pub(crate) fn view_is_wide(world: &mut BddWorld) {
    let left = window(world)[0];
    eventually("left side of the view", || {
        let view = home_tab(world)[0];
        if (view - left).abs() <= FREE {
            Ok(())
        } else {
            Err(format!("expected {left} (+/- {FREE}), got {view}"))
        }
    });
}

/// Whether the browser is docked at the left before the first action.
pub(super) fn starts_left(world: &BddWorld) -> bool {
    let [x, _, wide, _] = browser(world);
    x < window(world)[0] + FREE && home_tab(world)[0] >= x + wide
}

#[then("the browser docks on the left again")]
#[then("the model browser docks at the left edge")]
pub(crate) fn is_left(world: &mut BddWorld) {
    let [left, ..] = window(world);
    await_places(world, "browser at the left", |[x, _, wide, _], view| {
        x < left + FREE && view >= x + wide
    });
}

#[then("the browser docks on the right of the viewport")]
#[then("the model browser docks at the right edge")]
#[then("the viewport occupies the workspace to its left")]
pub(crate) fn is_right(world: &mut BddWorld) {
    let [left, _, width, _] = window(world);
    await_places(world, "browser at the right", |[x, _, wide, _], view| {
        x + wide > left + width - FREE && view < left + FREE
    });
}

#[then("the viewport occupies the remaining workspace")]
pub(crate) fn view_is_beside(world: &mut BddWorld) {
    let ([x, _, wide, _], view) = (browser(world), home_tab(world)[0]);
    assert_near("left side of the view", view, x + wide);
}

pub(crate) fn is_top(world: &BddWorld) {
    let [_, _, width, _] = window(world);
    let top = ribbon_end(world);
    let bottom = status(world)[1];
    let mid = (top + bottom) / 2;
    eventually("browser at the top", || {
        let [_, y, wide, height] = browser(world);
        let spans = wide > width / 2;
        let upper = y >= top && y < mid && y + height < bottom - 100;
        (spans && upper).then_some(()).ok_or_else(|| {
            format!("expected top-docked browser below {top}, got y={y} h={height} w={wide}")
        })
    });
}

pub(crate) fn view_is_below(world: &BddWorld) {
    let [_, y, _, height] = browser(world);
    let tabs_y = home_tab(world)[1];
    assert!(
        tabs_y - (y + height) >= 100,
        "expected usable viewport below top-docked panel: panel bottom {}, tabs top {tabs_y}",
        y + height
    );
}

pub(crate) fn is_bottom(world: &BddWorld) {
    let [_, _, width, _] = window(world);
    let top = ribbon_end(world);
    let bottom = status(world)[1];
    let mid = (top + bottom) / 2;
    eventually("browser at the bottom", || {
        let [_, y, wide, height] = browser(world);
        let spans = wide > width / 2;
        let lower = y > top + 100 && y + height > mid;
        (spans && lower).then_some(()).ok_or_else(|| {
            format!("expected bottom-docked browser above {bottom}, got y={y} h={height} w={wide}")
        })
    });
}

pub(crate) fn view_is_above(world: &BddWorld) {
    let [_, y, _, _] = browser(world);
    let top = ribbon_end(world);
    assert!(
        y - top >= 100,
        "expected usable viewport above bottom-docked panel: ribbon bottom {top}, panel top {y}"
    );
}

#[then("its tree remains visible")]
#[then("the browser tree remains available in the floating panel")]
fn tree_stays(world: &mut BddWorld) {
    tree::expect_rows(world, &["Solid Bodies", "Origin"], true);
}
