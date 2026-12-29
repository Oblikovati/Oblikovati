// SPDX-License-Identifier: GPL-2.0-only
//! The user changes the size of the main window with its edges and its corners.

use super::frame::{
    DRAG_STEPS, ROUNDING, await_place, bounds, expect_corner_inside, expect_layout_inside, is_near,
    place_before, remember, restore_with_room, sides,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The edge takes the pointer in this distance from the side of the window.
const IN_EDGE: i16 = 2;
const GROWTH: i16 = 60;
/// The smallest size that the application gives to the window manager.
pub(in crate::steps::shell) const LEAST: [i16; 2] = [480, 480];
const FAR_IN: i16 = 700;

/// The side that a handle moves: -1 for left or top, 1 for right or bottom, else 0.
fn direction(handle: &str) -> [i16; 2] {
    let along = |low: &str, high: &str| match (handle.contains(low), handle.contains(high)) {
        (true, _) => -1,
        (_, true) => 1,
        _ => 0,
    };
    [along("left", "right"), along("top", "bottom")]
}

fn point_on(place: [i16; 4], [across, down]: [i16; 2]) -> [i16; 2] {
    let [x, y, width, height] = place;
    let at = |start: i16, size: i16, side: i16| match side {
        -1 => start + IN_EDGE,
        1 => start + size - 1 - IN_EDGE,
        _ => start + size / 2,
    };
    [at(x, width, across), at(y, height, down)]
}

#[given("the main window is restored with space to grow within the desktop work area")]
fn window_has_room(world: &mut BddWorld) {
    restore_with_room(world);
}

#[when(regex = r"^the user moves the pointer onto the (.+) of the main window$")]
fn hover_handle(world: &mut BddWorld, handle: String) {
    let place = bounds(world);
    let [x, y, width, height] = place;
    let middle = [x + width / 2, y + height * 2 / 3];
    world.hover_at(middle).expect("move over the view");
    std::thread::sleep(std::time::Duration::from_millis(300));
    let normal = world.pointer_shape().expect("shape of the pointer");
    world.shell.pointer_before = Some(normal);
    let handle_at = point_on(place, direction(&handle));
    world.hover_at(handle_at).expect("move onto the handle");
    world.shell.rows_in_hand = vec![handle];
}

fn handle(world: &BddWorld) -> [i16; 2] {
    let name = world.shell.rows_in_hand.first();
    direction(name.expect("a handle from a step before"))
}

/// X11 gives no name for a shape. The new shape shows that the edge has the pointer, and the next
/// steps show its direction.
#[then(regex = r"^the pointer shows a (horizontal|vertical|\S+-\S+) resize cursor$")]
fn pointer_is_changed(world: &mut BddWorld, _direction: String) {
    let normal = world.shell.pointer_before.expect("a shape from before");
    eventually("shape of the pointer", || {
        let now = world.pointer_shape()?;
        let message = || format!("expected another shape than {normal}, got the same");
        (now != normal).then_some(()).ok_or_else(message)
    });
}

#[when("the user drags that resize handle outward and releases it")]
fn drag_handle_out(world: &mut BddWorld) {
    let side = handle(world);
    let from = point_on(place_before(world), side);
    let to = [0, 1].map(|axis| from[axis] + side[axis] * GROWTH);
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the handle");
}

fn axes(name: &str) -> [bool; 2] {
    match name {
        "horizontal" => [true, false],
        "vertical" => [false, true],
        "northwest-southeast" | "northeast-southwest" => [true, true],
        other => panic!("direction {other:?}: expected horizontal, vertical, or a diagonal"),
    }
}

#[then(regex = r"^the window grows along the (.+) axes of that handle$")]
fn window_grew(world: &mut BddWorld, name: String) {
    let [_, _, width, height] = place_before(world);
    let grows = axes(&name);
    await_place(world, "larger window", |[_, _, w, h]| {
        growth_is([w - width, h - height], grows)
    });
}

fn growth_is(growth: [i16; 2], grows: [bool; 2]) -> bool {
    let mut pairs = growth.into_iter().zip(grows);
    pairs.all(|(more, grows)| {
        let wanted = if grows { GROWTH } else { 0 };
        (more - wanted).abs() <= 2 * ROUNDING
    })
}

#[then("the opposite boundary stays fixed")]
fn other_side_stays(world: &mut BddWorld) {
    let (before, now) = (sides(place_before(world)), sides(bounds(world)));
    for (axis, side) in handle(world).into_iter().enumerate() {
        // A handle that does not move along an axis keeps both sides.
        let fixed: &[usize] = match side {
            -1 => &[2],
            1 => &[0],
            _ => &[0, 2],
        };
        for at in fixed.iter().map(|low| low + axis) {
            assert!(
                (before[at] - now[at]).abs() <= ROUNDING,
                "side {at}: expected {before:?}, got {now:?}"
            );
        }
    }
}

#[then("the viewport and visible ribbon fit within the resized window")]
fn layout_fits(world: &mut BddWorld) {
    expect_layout_inside(world);
}

#[then("all application window controls remain reachable")]
#[then("Minimize, Maximize and Close remain fully visible and usable")]
fn corner_is_reachable(world: &mut BddWorld) {
    expect_corner_inside(world);
}

#[given("the MCAD Software is open in a restored window with an active part")]
fn part_in_restored_window(world: &mut BddWorld) {
    ops::ensure_live_part(world);
    restore_with_room(world);
}

#[when("the user drags the bottom right corner inward past the supported minimum size")]
fn drag_corner_far_in(world: &mut BddWorld) {
    let from = point_on(bounds(world), [1, 1]);
    let to = from.map(|at| (at - FAR_IN).max(1));
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the corner");
}

#[then("the window stops shrinking at its minimum size")]
fn window_is_least(world: &mut BddWorld) {
    await_place(world, "smallest window", |[_, _, width, height]| {
        (width - LEAST[0]).abs() <= ROUNDING && (height - LEAST[1]).abs() <= ROUNDING
    });
}

#[then("the active part remains displayed in the resized viewport")]
fn part_stays_displayed(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::solid_visible(world);
    expect_layout_inside(world);
}

#[given("the main window of the MCAD Software is maximized")]
fn window_is_maximized(world: &mut BddWorld) {
    super::states::show_maximized(world);
    remember(world);
}

#[when("the user attempts to resize it from the left boundary")]
fn drag_left_edge(world: &mut BddWorld) {
    let from = point_on(bounds(world), [-1, 0]);
    let to = [from[0] + 2 * GROWTH, from[1]];
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the left edge");
}

#[then("the window retains its maximized bounds")]
fn window_stays_maximized(world: &mut BddWorld) {
    let before = place_before(world);
    // A window manager answers later; a wrong size would come in this time.
    std::thread::sleep(std::time::Duration::from_millis(500));
    await_place(world, "maximized window", |now| is_near(now, before));
}

#[then("Restore remains available in the application bar")]
fn restore_is_there(world: &mut BddWorld) {
    let restore = control(world, "button", "Restore").expect("button in the application bar");
    assert!(
        restore.enabled,
        "expected an enabled button, got {restore:?}"
    );
}
