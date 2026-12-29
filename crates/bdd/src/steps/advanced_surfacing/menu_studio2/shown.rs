// SPDX-License-Identifier: GPL-2.0-only
//! What the view and the browser show before and after a command (review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::body_box,
                drawn_panels::{area_at, look_down_at},
                notes::{recall, remember},
            },
            geometry_probe::Point3,
        },
        drawing::frame_probe::pictures_at,
        shell::live_controls::eventually,
    },
    world::BddWorld,
};
use std::time::Duration;

/// Smallest difference in one colour channel that a user can see.
const VISIBLE: f64 = 12.0;
/// The picture follows a change of the model with a delay.
const DRAWN: Duration = Duration::from_millis(500);

/// The colours near the lower left corner of the surface `name` when the camera looks down at it.
fn colours_of(world: &mut BddWorld, name: &str) -> Vec<f64> {
    let [low, high] = body_box(world, name);
    let centre: Point3 = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    look_down_at(world, centre);
    std::thread::sleep(DRAWN);
    // The small toolbar of a picked face is beside the click in the middle.
    let beside = std::array::from_fn(|axis| low[axis] + (high[axis] - low[axis]) / 5.0);
    let area = area_at(world, beside);
    let picture = pictures_at(world, &[area], 2).remove(0);
    picture.concat().into_iter().map(f64::from).collect()
}

/// Keep the colours of the surface `name` for `assert_new_colour` or `assert_same_colour`.
///
/// # Example
/// `remember_colour(world, "Srf1");`
pub(super) fn remember_colour(world: &mut BddWorld, name: &str) {
    let colours = colours_of(world, name);
    remember(world, &format!("colour-{name}"), &colours);
}

/// The view draws the surface `name` with a colour that is not the remembered one.
///
/// # Example
/// `assert_new_colour(world, "Srf1");`
pub(super) fn assert_new_colour(world: &mut BddWorld, name: &str) {
    expect_colour(world, name, true);
}

/// The view draws the surface `name` with the remembered colour.
///
/// # Example
/// `assert_same_colour(world, "Srf1");`
pub(super) fn assert_same_colour(world: &mut BddWorld, name: &str) {
    expect_colour(world, name, false);
}

fn expect_colour(world: &mut BddWorld, name: &str, is_new: bool) {
    let before = recall(world, &format!("colour-{name}"));
    eventually("colour of a surface", || {
        let after = colours_of(world, name);
        let message = || format!("{name:?}: expected new = {is_new}, got {before:?}, {after:?}");
        (differs(&before, &after) == is_new)
            .then_some(())
            .ok_or_else(message)
    });
}

fn differs(before: &[f64], after: &[f64]) -> bool {
    let mut pairs = before.iter().zip(after);
    pairs.any(|(a, b)| (a - b).abs() >= VISIBLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_change_of_one_channel_is_no_new_colour() {
        assert!(!differs(&[40.0, 60.0, 80.0], &[45.0, 60.0, 80.0]));
        assert!(differs(&[40.0, 60.0, 80.0], &[40.0, 60.0, 120.0]));
    }
}
