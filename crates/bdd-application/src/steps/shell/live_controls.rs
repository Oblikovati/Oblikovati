// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input on accessible controls, with waits that follow the live window (#4308).

use crate::{wait::wait_until_or_last, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::shell::live_controls::{
    await_absent, await_control, await_menu_row, center, click, click_menu_row, click_node,
    control, eventually, expect_mark, menu_row, names_with_role, nodes, still_control,
};
use std::time::Duration;

/// The time that a click or a key has for its effect.
const EFFECT: Duration = Duration::from_millis(400);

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
