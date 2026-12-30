// SPDX-License-Identifier: GPL-2.0-only
//! The user holds a dock panel above a drop target, sees the target, and then releases it (#4429).

use super::ops;
use crate::{
    steps::{
        expect,
        shell::{
            appearance::Picture,
            browser_tree::{
                docking,
                layout::{self, Place},
                panels,
            },
            live_controls::{await_control, control, eventually},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const LOG: &str = "Log";
const MODEL: &str = "Model";
const TARGET: &str = "drop target";
/// The mean change of a color channel that a target with a tint makes.
const TINT: f64 = 4.;
const STEPS: usize = 40;

/// Press the button on `from`, go to `to`, and keep the button down.
#[cfg(target_os = "linux")]
fn hold(from: [i16; 2], to: [i16; 2]) -> Result<(), String> {
    use crate::input::{x11_connect, xtest_move};
    let (connection, screen) = x11_connect()?;
    let root = x11rb::connection::Connection::setup(&connection).roots[screen].root;
    xtest_move(&connection, root, from)?;
    button(x11rb::protocol::xproto::BUTTON_PRESS_EVENT)?;
    let mut way = crate::interpolate_drag_points(from, to, STEPS).into_iter();
    way.try_for_each(|point| xtest_move(&connection, root, point))
}

#[cfg(target_os = "linux")]
fn release() -> Result<(), String> {
    button(x11rb::protocol::xproto::BUTTON_RELEASE_EVENT)
}

#[cfg(target_os = "linux")]
fn button(event: u8) -> Result<(), String> {
    use x11rb::protocol::xtest::ConnectionExt as _;
    let (connection, _) = crate::input::x11_connect()?;
    let sent = connection.xtest_fake_input(event, 1, 0, x11rb::NONE, 0, 0, 0);
    let sent = sent.map_err(|cause| format!("pointer button {event}: {cause}"))?;
    let done = sent.check();
    done.map_err(|cause| format!("pointer button {event} reply: {cause}"))
}

#[cfg(not(target_os = "linux"))]
fn hold(from: [i16; 2], to: [i16; 2]) -> Result<(), String> {
    Err(format!(
        "hold from {from:?} to {to:?}: expected an X11 display"
    ))
}

#[cfg(not(target_os = "linux"))]
fn release() -> Result<(), String> {
    Err("release: expected an X11 display".into())
}

/// The name of the tab. The active tab has its close button at the right.
fn grip(world: &BddWorld, tab: &str) -> [i16; 2] {
    let [x, y, width, height] = layout::place(&await_control(world, "tab", tab));
    [x + (width / 4).max(6), y + height / 2]
}

/// Hold the tab above the target. `seen` is a part of the target that the panel does not cover.
fn hold_tab(world: &mut BddWorld, tab: &str, to: [i16; 2], seen: Place) {
    let from = grip(world, tab);
    let before = Picture::of(world, seen);
    world.shell.appearance.keep(TARGET, before);
    world.shell.places_before.insert(TARGET.into(), seen);
    hold(from, to).expect("hold the tab above the target");
    let channel = crate::input::InputChannelProvenance::NativeOsX11XTest;
    let noted = world.record_input(format!("x11_hold({from:?})->({to:?})"), channel);
    noted.expect("note the native input");
}

/// The tint of the target, while the button is down. A failure releases the button first,
/// because the next scenario uses the same pointer.
fn expect_target(world: &mut BddWorld) {
    let seen = world.shell.places_before[TARGET];
    let before = world.shell.appearance.kept(TARGET);
    let limit = std::time::Duration::from_secs(4);
    let change = |world: &mut BddWorld| Picture::of(world, seen).difference(&before);
    let change = crate::wait::wait_until_or_last(limit, || change(world), |it| *it >= TINT);
    if change < TINT {
        release().expect("release the tab");
    }
    assert!(
        change >= TINT,
        "target {seen:?}: expected a tint of {TINT}, got {change:.2}"
    );
}

/// The column of a panel, from below its tab to the end of the dock.
fn dock_region(world: &BddWorld, tab: &str) -> Place {
    let [_, top, _, height] = layout::place(&await_control(world, "tab", tab));
    let [x, _, width, _] = layout::browser(world);
    let top = top + height;
    [x, top, width, layout::status(world)[1] - top]
}

fn tab_place(world: &BddWorld, name: &str) -> Result<Place, String> {
    let tab = control(world, "tab", name)?;
    let place = tab.bounds;
    place.ok_or_else(|| format!("tab {name:?}: expected it on the screen, got {tab:?}"))
}

/// The left side and the top of the tabs, when each panel has its own region.
fn are_apart(model: Place, log: Place) -> bool {
    model[1].abs_diff(log[1]) > 14 || model[0].abs_diff(log[0]) > 300
}

/// Wait until the two panels have one row of tabs, or two regions.
pub(super) fn await_regions(world: &BddWorld, apart: bool) {
    eventually("regions of the panels", || {
        let places = (tab_place(world, MODEL)?, tab_place(world, LOG)?);
        let message = || format!("expected apart={apart}, got Model and Log at {places:?}");
        let is_right = are_apart(places.0, places.1) == apart;
        is_right.then_some(()).ok_or_else(message)
    });
}

#[given("two dockable panels are open in separate workspace regions")]
fn open_two_regions(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    panels::browser_starts_left(world);
    panels::add_log(world);
    let from = grip(world, LOG);
    let to = docking::right_target(world);
    let moved = world.drag_between(from, to, STEPS);
    moved.expect("drag the Log tab to the right side");
    await_regions(world, true);
}

#[when("the user drags one panel onto the center of the other panel's dock region")]
fn hold_above_panel(world: &mut BddWorld) {
    let [x, y, width, height] = dock_region(world, MODEL);
    let to = [x + width / 2, y + height / 2];
    // The panel hangs below the pointer, thus the quarter above it at the left stays free.
    hold_tab(world, LOG, to, [x, y, width / 3, height / 3]);
}

#[then("the destination region indicates a tab insertion target")]
#[then("the left docking target is indicated before the panel is released")]
fn target_is_shown(world: &mut BddWorld) {
    expect_target(world);
}

#[when("the user releases the panel over that target")]
fn release_panel(world: &mut BddWorld) {
    release().expect("release the tab");
    let channel = crate::input::InputChannelProvenance::NativeOsX11XTest;
    let noted = world.record_input("x11_release", channel);
    noted.expect("note the native input");
}

#[then("both panels occupy the same dock region as tabs")]
fn panels_share_region(world: &mut BddWorld) {
    await_regions(world, false);
}

#[given("a dockable panel is floating over the workspace")]
fn panel_floats(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    docking::float(world);
    docking::is_floating(world);
}

#[when("the user drags the panel title bar toward the left workspace edge")]
fn hold_above_left_edge(world: &mut BddWorld) {
    let to = docking::left_target(world);
    let top = layout::ribbon_end(world);
    let height = (to[1] - top) / 2;
    hold_tab(world, MODEL, to, [to[0], top + height / 2, 40, height]);
}

#[then("the panel docks along the left edge of the workspace")]
fn panel_is_left(world: &mut BddWorld) {
    docking::is_left(world);
    expect::browser_rows(world, &["Origin"], true);
}
