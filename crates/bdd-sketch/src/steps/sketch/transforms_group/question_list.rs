// SPDX-License-Identifier: GPL-2.0-only
//! The list on the question pages of Scale and Stretch that tells how often a question comes back
//! (#4430).

use super::super::{shared::click_ui, shared::tap_key, widget_state};
use crate::steps::expect;
use crate::world::BddWorld;

pub(super) const ALWAYS: &str = "Always show this message";
const THIS_SESSION: &str = "Suppress for this session";
/// A question page does not permit these choices.
const GRAY: [&str; 2] = ["Show once per operation", "Suppress permanently"];

/// The open question comes back without a choice, and its list is closed.
///
/// # Example
/// `question_list::shows_always(world)`
pub(super) fn shows_always(world: &BddWorld) {
    expect::text_shown(world, &[ALWAYS]);
    expect::text_absent(world, &[THIS_SESSION, GRAY[0], GRAY[1]]);
}

/// Open the list of the question.
///
/// # Example
/// `question_list::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    shows_always(world);
    click_ui(world, ALWAYS);
    offers_all(world);
}

/// The open list has its four choices, and the first one is the current one.
///
/// # Example
/// `question_list::offers_all(world)`
pub(super) fn offers_all(world: &BddWorld) {
    expect::text_shown(world, &[ALWAYS, THIS_SESSION, GRAY[0], GRAY[1]]);
    expect::widget_enabled(world, &[THIS_SESSION], true);
}

/// The choices for one operation and for ever are gray.
///
/// # Example
/// `question_list::has_gray_choices(world)`
pub(super) fn has_gray_choices(world: &BddWorld) {
    expect::widget_enabled(world, &GRAY, false);
}

/// Choose the current choice again, which closes the list.
///
/// # Example
/// `question_list::keep_always(world)`
pub(super) fn keep_always(world: &mut BddWorld) {
    offers_all(world);
    click_ui(world, ALWAYS);
    shows_always(world);
}

/// Open the list, and suppress the question for this session. The question stays open.
///
/// # Example
/// `question_list::suppress(world)`
pub(super) fn suppress(world: &mut BddWorld) {
    open(world);
    click_ui(world, THIS_SESSION);
    expect::text_shown(world, &[THIS_SESSION]);
    expect::text_absent(world, &[ALWAYS]);
}

/// Click the gray choice for one operation.
///
/// # Example
/// `question_list::click_gray(world)`
pub(super) fn click_gray(world: &mut BddWorld) {
    open(world);
    click_ui(world, GRAY[0]);
}

/// Press an arrow key in the open list.
///
/// # Example
/// `question_list::press(world, "Down")`
pub(super) fn press(world: &mut BddWorld, key: &str) {
    offers_all(world);
    tap_key(world, key);
}

/// The keyboard focus is on the choice for this session, or on the first choice.
///
/// # Example
/// `question_list::has_focus(world, true)`
pub(super) fn has_focus(world: &BddWorld, on_session: bool) {
    let row = if on_session { THIS_SESSION } else { ALWAYS };
    widget_state::has_focus(world, row);
}
