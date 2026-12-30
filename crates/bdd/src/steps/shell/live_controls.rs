// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input on accessible controls, with waits that follow the live window (#4308).

use crate::{
    a11y::A11yNode, wait::wait_until_or_last, world::BddWorld, world_widgets::widget_center,
};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(4);
const POLL: Duration = Duration::from_millis(60);
/// The time that a click or a key has for its effect.
const EFFECT: Duration = Duration::from_millis(400);

/// Repeat `probe` until it gives a value; the last refusal becomes the failure text.
///
/// # Example
/// `eventually("the menu opens", || menu_row(world, "Close"))`
pub(crate) fn eventually<T>(what: &str, mut probe: impl FnMut() -> Result<T, String>) -> T {
    let last = wait_until_or_last(PATIENCE, &mut probe, Result::is_ok);
    last.unwrap_or_else(|cause| panic!("{what}: {cause}"))
}

/// Press Escape until `is_done`, three times at most; each key has time for its effect.
///
/// # Example
/// `escape_until(world, |world| !has_menu(world))`
pub(crate) fn escape_until(world: &mut BddWorld, is_done: impl Fn(&BddWorld) -> bool) {
    for _ in 0..3 {
        if is_done(world) {
            return;
        }
        world.tap_key("Escape").expect("press Escape");
        wait_until_or_last(EFFECT, || is_done(world), |done| *done);
    }
}

/// Click the places one after the other until a click has its effect; the last refusal
/// becomes the failure text.
///
/// # Example
/// `click_until(world, "face", &places, |world| selected_face(world))`
pub(crate) fn click_until(
    world: &mut BddWorld,
    what: &str,
    places: &[[i16; 2]],
    effect: impl Fn(&BddWorld) -> Result<(), String>,
) {
    let mut cause = "expected a place to click".to_owned();
    for place in places {
        world.click_at(*place).expect("click the place");
        match wait_until_or_last(EFFECT, || effect(world), Result::is_ok) {
            Ok(()) => return,
            Err(refusal) => cause = refusal,
        }
    }
    panic!("{what}: {cause} after a click at each of {places:?}")
}

/// The refusal says what the host has when no entity of the model is selected.
///
/// # Example
/// `click_until(world, "a selected face", &places, has_selection)`
pub(crate) fn has_selection(world: &BddWorld) -> Result<(), String> {
    let client = world.client()?;
    let selection = client.model().selection();
    let selection = selection.map_err(|cause| format!("model.selection: {cause:?}"))?;
    let message = || format!("expected a selected entity, got {selection:?}");
    (selection.count > 0).then_some(()).ok_or_else(message)
}

pub(crate) fn nodes(world: &BddWorld) -> Vec<A11yNode> {
    world.query_widgets().expect("query accessible widgets")
}

/// Every node of `role`, for a failure text that shows what the window really has.
pub(crate) fn names_with_role(nodes: &[A11yNode], role: &str) -> Vec<String> {
    let same = nodes.iter().filter(|node| node.role.contains(role));
    same.map(|node| node.name.clone()).collect()
}

/// The node with exactly this name and role.
pub(crate) fn control(world: &BddWorld, role: &str, name: &str) -> Result<A11yNode, String> {
    let nodes = nodes(world);
    let found = nodes
        .iter()
        .rfind(|node| node.role.contains(role) && node.name == name);
    found.cloned().ok_or_else(|| {
        let shown = names_with_role(&nodes, role);
        format!("{role} {name:?}: expected it in the window, got {shown:?}")
    })
}

pub(crate) fn await_control(world: &BddWorld, role: &str, name: &str) -> A11yNode {
    eventually("accessible control", || control(world, role, name))
}

pub(crate) fn await_absent(world: &BddWorld, role: &str, name: &str) {
    eventually("closed control", || match control(world, role, name) {
        Ok(node) => Err(format!("expected {role} {name:?} to be gone, got {node:?}")),
        Err(_) => Ok(()),
    });
}

/// A row of the open menu; a row with a mark is a check box for a screen reader.
///
/// # Example
/// `menu_row(world, "Autoscroll")`
pub(crate) fn menu_row(world: &BddWorld, name: &str) -> Result<A11yNode, String> {
    control(world, "list item", name).or_else(|cause| {
        let mark = control(world, "check box", name);
        mark.map_err(|other| format!("{cause}; {other}"))
    })
}

/// Wait for a row of the open menu, with or without a mark.
///
/// # Example
/// `await_menu_row(world, "Expand All")`
pub(crate) fn await_menu_row(world: &BddWorld, name: &str) -> A11yNode {
    eventually("row of the menu", || menu_row(world, name))
}

/// Wait until a row of the open menu has a check mark, or has none.
///
/// # Example
/// `expect_mark(world, "Visibility", true)`
pub(crate) fn expect_mark(world: &BddWorld, name: &str, on: bool) {
    eventually("mark in the menu", || {
        let row = menu_row(world, name)?;
        let message = || format!("expected checked = {on}, got {row:?}");
        (row.checked == on).then_some(()).ok_or_else(message)
    });
}

pub(crate) fn center(node: &A11yNode) -> [i16; 2] {
    widget_center(node, &node.name).expect("a control with an area")
}

pub(crate) fn click_node(world: &mut BddWorld, node: &A11yNode) {
    let node = world.scroll_into_view(node.clone());
    let place = center(&node.expect("show the control"));
    world.click_at(place).expect("click the control");
    std::thread::sleep(POLL);
}

/// The control after a layout change: Home, for example, moves the tab strip to the left edge.
pub(crate) fn still_control(world: &BddWorld, role: &str, name: &str) -> A11yNode {
    let mut before = None;
    eventually("control at rest", || {
        let node = control(world, role, name)?;
        let place = Some(node.bounds);
        if before == place {
            return Ok(node);
        }
        Err(format!(
            "{role} {name:?}: expected it at {:?}, got {place:?}",
            std::mem::replace(&mut before, place)
        ))
    })
}

/// Click a row of the open menu, also when it has a mark.
///
/// # Example
/// `click_menu_row(world, "Status Bar")`
pub(crate) fn click_menu_row(world: &mut BddWorld, name: &str) {
    let row = await_menu_row(world, name);
    click(world, &row.role, name);
}

pub(crate) fn click(world: &mut BddWorld, role: &str, name: &str) {
    let node = still_control(world, role, name);
    click_node(world, &node);
}
