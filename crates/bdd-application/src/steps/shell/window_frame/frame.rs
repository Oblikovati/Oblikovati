// SPDX-License-Identifier: GPL-2.0-only
//! What the steps of the main window share: its place, its buttons, and what it showed before.

use crate::{
    steps::shell::{
        live_controls::{await_control, control, eventually, nodes},
        live_window::expect_maximized,
        shared as ops,
    },
    world::BddWorld,
};

const WINDOW: &str = "main window";
/// A window manager can round a place.
pub(super) const ROUNDING: i16 = 4;
/// A window that has room to grow on each side.
const RESTORED: [u32; 2] = [1000, 700];
const START: [i16; 2] = [120, 80];
/// The bar is one row: its controls start within this distance from the top of the window.
pub(super) const BAR: i16 = 48;
/// A user needs about this number of pointer steps. The window manager takes the pointer after the
/// first ones, and it moves the window only with the steps after that.
pub(super) const DRAG_STEPS: usize = 80;

pub(super) fn bounds(world: &BddWorld) -> [i16; 4] {
    world.window_bounds().expect("main window")
}

/// The left, top, right, and bottom side.
pub(super) fn sides([x, y, width, height]: [i16; 4]) -> [i16; 4] {
    [x, y, x + width, y + height]
}

pub(super) fn is_near(one: [i16; 4], other: [i16; 4]) -> bool {
    let mut pairs = one.into_iter().zip(other);
    pairs.all(|(a, b)| (a - b).abs() <= ROUNDING)
}

pub(super) fn place_before(world: &BddWorld) -> [i16; 4] {
    let place = world.shell.places_before.get(WINDOW);
    *place.expect("a place of the main window from a step before")
}

/// The tabs in front: the document and the ribbon.
fn front_tabs(world: &BddWorld) -> Vec<String> {
    let front = |it: &crate::a11y::A11yNode| it.role == "tab" && it.checked;
    let shown = nodes(world).into_iter().filter(front);
    shown.map(|it| it.name).collect()
}

/// Keep the place of the window, the tabs in front, and the view, to compare them later.
pub(super) fn remember(world: &mut BddWorld) {
    let place = bounds(world);
    world.shell.places_before.insert(WINDOW.into(), place);
    world.shell.rows_in_hand = front_tabs(world);
    let client = world.client().expect("wire client");
    // Home has no view.
    let camera = client.view().camera().ok();
    world.shell.cameras_before_navigation = camera.into_iter().collect();
}

pub(super) fn expect_same_tabs(world: &BddWorld) {
    let before = &world.shell.rows_in_hand;
    assert!(!before.is_empty(), "tabs: expected a tab in front before");
    eventually("tabs in front", || {
        let now = front_tabs(world);
        let message = || format!("expected {before:?}, got {now:?}");
        (now == *before).then_some(()).ok_or_else(message)
    });
}

/// Wait until the place of the window is right.
pub(super) fn await_place(world: &BddWorld, what: &str, is_right: impl Fn([i16; 4]) -> bool) {
    eventually(what, || {
        let place = world.window_bounds()?;
        let message = || format!("expected another place, got {place:?}");
        is_right(place).then_some(()).ok_or_else(message)
    });
}

/// Make the window smaller than the screen, with free room on each side.
pub(super) fn restore_with_room(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    if control(world, "button", "Restore").is_ok() {
        click_corner(world, "Restore");
        expect_maximized(world, false);
    }
    world.resize_window(RESTORED).expect("size of the window");
    let [width, height] = RESTORED.map(|side| side as i16);
    await_place(world, "size of the window", |[_, _, w, h]| {
        (w - width).abs() <= ROUNDING && (h - height).abs() <= ROUNDING
    });
    drag_bar_to(world, START);
    remember(world);
}

/// Drag the empty part of the application bar until the window starts at this point.
pub(super) fn drag_bar_to(world: &mut BddWorld, start: [i16; 2]) {
    let from = crate::steps::shell::live_window::empty_bar(world);
    let [x, y, ..] = bounds(world);
    let to = [from[0] + start[0] - x, from[1] + start[1] - y];
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the bar");
    await_place(world, "place of the window", |[x, y, ..]| {
        (x - start[0]).abs() <= 2 * ROUNDING && (y - start[1]).abs() <= 2 * ROUNDING
    });
}

/// The place of a button in the corner: another control can have the same name. A narrow window has
/// no search button, thus the place in the bar decides.
pub(super) fn corner_button(world: &BddWorld, name: &str) -> [i16; 4] {
    let [_, top, ..] = bounds(world);
    let _ = await_control(world, "button", name);
    let mut all = nodes(world);
    all.retain(|it| it.role.contains("button") && it.name == name);
    let places = all.into_iter().filter_map(|it| it.bounds);
    let place = places.filter(|it| it[1] < top + BAR).max_by_key(|it| it[0]);
    place.unwrap_or_else(|| panic!("button {name:?}: expected it in the bar at {top}"))
}

pub(super) fn click_corner(world: &mut BddWorld, name: &str) {
    let [x, y, width, height] = corner_button(world, name);
    let middle = [x + width / 2, y + height / 2];
    world.click_at(middle).expect("click the button");
}

/// The bar, the ribbon, and the buttons in the corner are inside the window.
pub(super) fn expect_layout_inside(world: &BddWorld) {
    let [left, top, right, bottom] = sides(bounds(world));
    eventually("layout in the window", || {
        let ribbon = control(world, "tool bar", "Ribbon")?.bounds;
        let [x, y, width, height] = ribbon.ok_or("ribbon: expected a place")?;
        let inside = x >= left - ROUNDING
            && y >= top
            && x + width <= right + ROUNDING
            && y + height < bottom;
        // A ribbon that keeps the old width is not laid out again.
        let is_wide = width >= (right - left) / 2;
        let message = || format!("expected it to fill {left}..{right}, got {ribbon:?}");
        (inside && is_wide).then_some(()).ok_or_else(message)
    });
    let view = sides(crate::steps::shell::browser_tree::view_place(world));
    let is_open = view[2] - view[0] > ROUNDING && view[3] - view[1] > ROUNDING;
    let is_inside = view[0] >= left && view[1] > top && view[2] <= right && view[3] < bottom;
    assert!(
        is_open && is_inside,
        "view {view:?}: expected an area in {left}..{right}, {top}..{bottom}"
    );
}

pub(super) fn expect_corner_inside(world: &BddWorld) {
    let [left, top, right, bottom] = sides(bounds(world));
    let second = if control(world, "button", "Restore").is_ok() {
        "Restore"
    } else {
        "Maximize"
    };
    for name in ["Minimize", second, "Close"] {
        let [x, y, width, height] = corner_button(world, name);
        let inside = x >= left && y >= top && x + width <= right && y + height <= bottom;
        assert!(
            inside && width > 0 && height > 0,
            "{name}: expected it in the window {left}..{right}, got {x} + {width}"
        );
    }
}
