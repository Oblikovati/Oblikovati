// SPDX-License-Identifier: GPL-2.0-only
//! The Spline Tension dialog of an interpolation spline in the live window (#4430).

use super::{common, spline_draw};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const TITLE: &str = "Spline Tension";
const DIALOG_TIME: Duration = Duration::from_secs(3);
/// The range of the slider, and how far from a value the pointer can put its thumb.
const RANGE: f64 = 100.0;
const NEAR: f64 = 5.0;
const DRAG_STEPS: usize = 12;

/// Choose Spline Tension in the menu of the curve and see its dialog.
///
/// # Example
/// `spline_tension::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, TITLE);
    expect::panel_open(world, &[TITLE], true);
}

/// The dialog is not open.
///
/// # Example
/// `spline_tension::closed(world)`
pub(super) fn closed(world: &BddWorld) {
    expect::panel_open(world, &[TITLE], false);
}

fn slider(world: &BddWorld) -> A11yNode {
    let find = || {
        let nodes = world.query_widgets().ok()?;
        nodes.into_iter().find(|node| node.role == "slider")
    };
    wait_for(DIALOG_TIME, find).unwrap_or_else(|| panic!("{TITLE}: expected a slider"))
}

fn value(world: &BddWorld) -> f64 {
    let shown = slider(world).value;
    shown
        .parse()
        .unwrap_or_else(|_| panic!("{TITLE}: expected a number in the slider, got {shown:?}"))
}

/// The pixel of the slider for `tension`, from 0 to 100.
fn place(world: &BddWorld, tension: f64) -> [i16; 2] {
    let bounds = slider(world).bounds;
    let [left, top, width, height] = bounds.expect("bounds of the slider");
    let along = f64::from(width - 1) * tension / RANGE;
    [left + along.round() as i16, top + height / 2]
}

/// The thumb is at `tension`, as near as the pointer can put it.
///
/// # Example
/// `spline_tension::thumb_is_at(world, 50.0)`
pub(super) fn thumb_is_at(world: &BddWorld, tension: f64) {
    let near = || ((value(world) - tension).abs() <= NEAR).then_some(());
    assert!(
        wait_for(DIALOG_TIME, near).is_some(),
        "{TITLE}: expected the thumb at {tension}, got {}",
        value(world)
    );
}

/// Drag the thumb to `tension` with the pointer.
///
/// # Example
/// `spline_tension::drag_to(world, 50.0)`
pub(super) fn drag_to(world: &mut BddWorld, tension: f64) {
    let from = place(world, value(world));
    let to = place(world, tension);
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the thumb");
    thumb_is_at(world, tension);
}

/// Click the track of the slider at `tension`.
///
/// # Example
/// `spline_tension::click_track(world, 10.0)`
pub(super) fn click_track(world: &mut BddWorld, tension: f64) {
    let at = place(world, tension);
    world.click_at(at).expect("click the track");
}

/// Accept the value with the green check, and see the dialog close.
///
/// # Example
/// `spline_tension::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    common::click_ui(world, "OK");
    closed(world);
}
