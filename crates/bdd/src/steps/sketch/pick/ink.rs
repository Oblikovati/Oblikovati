// SPDX-License-Identifier: GPL-2.0-only
//! The color of a place of the sketch in the picture of the window (#4430).

use super::pixel_at;
use crate::{steps::drawing::frame_probe::colors_at, wait::wait_for, world::BddWorld};
use oblikovati_api::types::TOKEN_SKETCH_SELECTED;
use std::time::Duration;

/// The line can be this many screen pixels beside the calculated place.
const REACH: i16 = 2;
/// The edge of a line is a mix with the background, thus its color is only near the full one.
const SAME: i32 = 40;
const INK_TIME: Duration = Duration::from_secs(3);

/// The view shows the place `at` of the sketch, in centimeters, in the color of the selection.
/// With `chosen` false, the place has a different color. The pointer must not be on the curve,
/// because the curve below the pointer has the same color.
///
/// # Example
/// `pick::has_selection_color(world, [1.0, 0.0], true)`
pub(in crate::steps::sketch) fn has_selection_color(
    world: &mut BddWorld,
    at: [f64; 2],
    chosen: bool,
) {
    let pixel = pixel_at(world, at);
    pixel_has_selection_color(world, pixel, chosen);
}

/// The view shows the pixel `at` of the window in the color of the selection, or in another one.
///
/// # Example
/// `pick::pixel_has_selection_color(world, [400, 300], true)`
pub(crate) fn pixel_has_selection_color(world: &mut BddWorld, at: [i16; 2], chosen: bool) {
    let wanted = selection_color(world);
    let [x, y] = at;
    let place = [x - REACH, y - REACH, 2 * REACH + 1, 2 * REACH + 1];
    let mut seen = Vec::new();
    let settled = wait_for(INK_TIME, || {
        seen = colors_at(world, place);
        let has_it = seen.iter().any(|color| is_near(*color, wanted));
        (has_it == chosen).then_some(())
    });
    assert!(
        settled.is_some(),
        "pixel {at:?}: expected selection color {wanted:?} = {chosen}, got {seen:?}"
    );
}

fn is_near(color: [u8; 3], wanted: [u8; 3]) -> bool {
    (0..3).all(|channel| (i32::from(color[channel]) - i32::from(wanted[channel])).abs() <= SAME)
}

/// The color of the active theme for selected sketch geometry.
pub(super) fn selection_color(world: &BddWorld) -> [u8; 3] {
    let client = world.client().expect("wire client");
    let theme = client.theme().active().expect("theme.active");
    let colors = theme.colors.unwrap_or_default();
    let name = TOKEN_SKETCH_SELECTED.0.as_ref();
    let text = colors.get(name);
    let text = text.unwrap_or_else(|| panic!("theme color {name:?}: expected in {colors:?}"));
    parse_color(text).unwrap_or_else(|| panic!("theme color {text:?}: expected \"#RRGGBB\""))
}

pub(super) fn parse_color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}
