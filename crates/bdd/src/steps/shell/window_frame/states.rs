// SPDX-License-Identifier: GPL-2.0-only
//! The main window goes to the taskbar, fills the screen, moves, and comes back.

use super::frame::{
    ROUNDING, await_place, click_corner, corner_button, drag_bar_to, expect_layout_inside,
    expect_same_tabs, is_near, place_before, remember, restore_with_room,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{control, eventually},
            live_window::expect_maximized,
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const CORNER: &str = "second corner button";
const MOVED_TO: [i16; 2] = [200, 140];
/// A direction of the view that did not change.
const SAME_VIEW: f64 = 1e-9;

pub(super) fn show_maximized(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    if control(world, "button", "Maximize").is_ok() {
        click_corner(world, "Maximize");
    }
    expect_maximized(world, true);
}

#[given("the main window is restored")]
#[given("the main window is restored within the desktop work area")]
#[given("the MCAD Software is open in a restored window")]
fn window_is_restored(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    restore_with_room(world);
}

#[given("the restored main window occupies a known size and position within the desktop work area")]
fn place_is_known(world: &mut BddWorld) {
    restore_with_room(world);
    let place = corner_button(world, "Maximize");
    keep_corner(world, place);
}

/// Keep the distance of the button from the right end of the window.
fn keep_corner(world: &mut BddWorld, place: [i16; 4]) {
    let distance = from_right(world, place);
    world.shell.places_before.insert(CORNER.into(), distance);
}

fn from_right(world: &BddWorld, [x, y, width, height]: [i16; 4]) -> [i16; 4] {
    let [left, top, wide, _] = super::frame::bounds(world);
    [left + wide - x, y - top, width, height]
}

#[given("the main window is maximized")]
fn part_is_maximized(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    show_maximized(world);
    remember(world);
}

#[when("the user selects Minimize in the application bar")]
fn minimize(world: &mut BddWorld) {
    click_corner(world, "Minimize");
}

#[when("the user selects Maximize in the application bar")]
fn maximize(world: &mut BddWorld) {
    click_corner(world, "Maximize");
}

#[when("the user selects Restore in the application bar")]
fn restore(world: &mut BddWorld) {
    click_corner(world, "Restore");
}

fn expect_minimized(world: &BddWorld, minimized: bool) {
    eventually("state of the window in the taskbar", || {
        let now = world.window_is_minimized()?;
        let message = || format!("expected minimized = {minimized}, got {now}");
        (now == minimized).then_some(()).ok_or_else(message)
    });
}

/// A window that is minimized, and not closed, has its entry.
#[then("the main window is minimized and its taskbar entry remains available")]
fn window_is_minimized(world: &mut BddWorld) {
    expect_minimized(world, true);
    let process = world.process.as_mut().expect("application process");
    let exited = process.has_exited().expect("state of the process");
    assert!(!exited, "application: expected it to run, but it closed");
}

#[when("the user activates the application from the taskbar")]
fn activate(world: &mut BddWorld) {
    world.activate_from_taskbar().expect("activate the window");
}

#[then("the main window returns in the restored state")]
fn returns_restored(world: &mut BddWorld) {
    returns(world, false);
}

#[then("the main window returns in the maximized state")]
fn returns_maximized(world: &mut BddWorld) {
    returns(world, true);
}

fn returns(world: &mut BddWorld, maximized: bool) {
    expect_minimized(world, false);
    expect_maximized(world, maximized);
    let before = place_before(world);
    await_place(world, "place of the window", |now| is_near(now, before));
}

#[then("the same part and ribbon tab are active")]
fn same_tabs(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect_same_tabs(world);
}

#[then("the displayed part retains its view orientation")]
fn same_view(world: &mut BddWorld) {
    let before = world.shell.cameras_before_navigation.first();
    let before = before.expect("a view from a step before").clone();
    let client = world.client().expect("wire client");
    let now = client.view().camera().expect("view.getCamera");
    let direction = |it: &oblikovati_api::wire::CameraView| {
        let (eye, target) = (&it.eye, &it.target);
        [eye.x - target.x, eye.y - target.y, eye.z - target.z]
    };
    let mut pairs = direction(&before).into_iter().zip(direction(&now));
    assert!(
        pairs.all(|(a, b)| (a - b).abs() <= SAME_VIEW * a.abs().max(1.)),
        "camera: expected {before:?}, got {now:?}"
    );
}

#[then("the window fills the monitor's work area and respects the taskbar")]
fn window_fills_screen(world: &mut BddWorld) {
    expect_maximized(world, true);
    let [width, height] = world.screen_size().expect("size of the screen");
    // The private display of the test has no taskbar, thus the work area is the full screen.
    await_place(world, "maximized window", |now| {
        is_near(now, [0, 0, width, height])
    });
}

fn same_corner(world: &BddWorld, name: &str) {
    let before = world.shell.places_before[CORNER];
    let now = from_right(world, corner_button(world, name));
    assert!(
        is_near(before, now),
        "{name}: expected it at {before:?} from the right end, got {now:?}"
    );
}

#[then("Restore replaces Maximize in the same position")]
fn restore_is_in_place(world: &mut BddWorld) {
    expect_maximized(world, true);
    same_corner(world, "Restore");
}

#[then("Maximize replaces Restore in the same position")]
fn maximize_is_in_place(world: &mut BddWorld) {
    expect_maximized(world, false);
    same_corner(world, "Maximize");
}

#[then("the ribbon and viewport lay out within the enlarged window")]
fn layout_is_enlarged(world: &mut BddWorld) {
    expect_layout_inside(world);
}

#[then("the window returns to its previous size and position")]
#[then("the main window returns to its previous size and position")]
fn window_is_back(world: &mut BddWorld) {
    let before = place_before(world);
    await_place(world, "place of the window", |now| is_near(now, before));
}

#[when("the user drags an empty region of the application bar within the work area")]
fn drag_bar(world: &mut BddWorld) {
    drag_bar_to(world, MOVED_TO);
}

#[then("the entire window follows the drag without changing size")]
fn window_is_moved(world: &mut BddWorld) {
    let [x, y, width, height] = place_before(world);
    let now = super::frame::bounds(world);
    assert!(
        (now[2] - width).abs() <= ROUNDING && (now[3] - height).abs() <= ROUNDING,
        "size: expected {width} x {height}, got {now:?}"
    );
    assert!([x, y] != [now[0], now[1]], "expected another place");
}

#[then("the same part remains active in the viewport")]
fn part_stays(world: &mut BddWorld) {
    expect_same_tabs(world);
    expect::active_document(world, "part");
    expect::solid_visible(world);
}
