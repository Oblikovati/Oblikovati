// SPDX-License-Identifier: GPL-2.0-only
//! The color of a place of the sketch in the picture of the window (#4430).

use super::super::{
    format_text_group::curve_format::drawn_share,
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use super::{Target, locate, pixel_at};
use crate::{steps::drawing::frame_probe::colors_at, wait::wait_for, world::BddWorld};
use oblikovati_api::types::TOKEN_SKETCH_SELECTED;
use std::time::Duration;

/// The line can be this many screen pixels beside the calculated place.
const REACH: i16 = 2;
/// The edge of a line is a mix with the background, thus its color is only near the full one.
const SAME: i32 = 40;
/// The arms of a cross are longer than this, and a dot is smaller, in pixels.
const ARM: i16 = 6;
/// The first point of each sketch is its origin.
const ORIGIN: u64 = 1;
const INK_TIME: Duration = Duration::from_secs(3);
const LOOK_TIME: Duration = Duration::from_millis(600);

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

/// The view shows the curve or the point `target` in the color of the selection, or in another one.
/// The pointer goes to an empty place first, because it changes the color below it.
///
/// # Example
/// `pick::target_has_selection_color(world, Target::Edge(Side::Top), true)`
pub(in crate::steps::sketch) fn target_has_selection_color(
    world: &mut BddWorld,
    target: Target,
    chosen: bool,
) {
    let at = locate(world, target);
    super::hover(world, Target::Empty);
    pixel_has_selection_color(world, at, chosen);
}

/// The view shows the curve `target` in green. The pointer stays, because it makes this color.
///
/// # Example
/// `pick::target_is_green(world, Target::Edge(Side::Top))`
pub(in crate::steps::sketch) fn target_is_green(world: &mut BddWorld, target: Target) {
    let at = locate(world, target);
    pixel_is_green(world, at);
}

/// The view shows the pixel `at` of the window in green, the color of the item below the pointer.
///
/// # Example
/// `pick::pixel_is_green(world, [400, 300])`
pub(crate) fn pixel_is_green(world: &mut BddWorld, at: [i16; 2]) {
    let mut seen = Vec::new();
    let settled = wait_for(INK_TIME, || {
        seen = colors_at(world, around(at));
        seen.iter().any(|color| is_green(*color)).then_some(())
    });
    assert!(
        settled.is_some(),
        "pixel {at:?}: expected green, got {seen:?}"
    );
}

fn is_green([red, green, blue]: [u8; 3]) -> bool {
    i32::from(green) - i32::from(red.max(blue)) > SAME
}

/// The view shows the last point of the sketch as a cross, or as a dot.
///
/// # Example
/// `pick::newest_point_is_cross(world, true)`
pub(in crate::steps::sketch) fn newest_point_is_cross(world: &mut BddWorld, cross: bool) {
    let rows = active_sketch_entities(world);
    let point = rows
        .iter()
        .rev()
        .find(|row| row.kind == "point" && row.id != ORIGIN);
    let at = point.and_then(|row| entity_points_cm(row).first().copied());
    point_is_cross(world, at.expect("a point in the sketch"), cross);
}

/// The view shows the point at `at`, in centimeters, as a cross, or as a dot.
///
/// # Example
/// `pick::point_is_cross(world, [1.0, 2.0], true)`
pub(in crate::steps::sketch) fn point_is_cross(world: &mut BddWorld, at: [f64; 2], cross: bool) {
    let [x, y] = pixel_at(world, at);
    super::hover(world, Target::Empty);
    let arms = [[x - ARM, y], [x + ARM, y], [x, y - ARM], [x, y + ARM]];
    let mut drawn = 0.0;
    let settled = wait_for(INK_TIME, || {
        drawn = drawn_share(world, &arms);
        // A curve can go through one arm of a dot.
        ((drawn > 0.9) == cross && (cross || drawn < 0.6)).then_some(())
    });
    assert!(
        settled.is_some(),
        "point at {at:?}: expected a cross = {cross}, but {drawn:.2} of the arms are drawn"
    );
}

fn around([x, y]: [i16; 2]) -> [i16; 4] {
    [x - REACH, y - REACH, 2 * REACH + 1, 2 * REACH + 1]
}

/// The view shows the pixel `at` of the window in the color of the selection, or in another one.
///
/// # Example
/// `pick::pixel_has_selection_color(world, [400, 300], true)`
pub(crate) fn pixel_has_selection_color(world: &mut BddWorld, at: [i16; 2], chosen: bool) {
    area_has_selection_color(world, around(at), chosen);
}

/// True when the view shows the pixel `at` in the color of the selection in a short time. A step
/// that must choose between two items uses it.
///
/// # Example
/// `if !pick::pixel_is_selected(world, at) { /* choose the other item */ }`
pub(in crate::steps::sketch) fn pixel_is_selected(world: &mut BddWorld, at: [i16; 2]) -> bool {
    let wanted = selection_color(world);
    let has_it = || {
        let seen = colors_at(world, around(at));
        seen.iter()
            .any(|color| is_near(*color, wanted))
            .then_some(())
    };
    wait_for(LOOK_TIME, has_it).is_some()
}

/// The part `place` of the window has a pixel in the color of the selection, or it has none.
///
/// # Example
/// `pick::area_has_selection_color(world, [400, 300, 40, 12], true)`
pub(in crate::steps::sketch) fn area_has_selection_color(
    world: &mut BddWorld,
    place: [i16; 4],
    chosen: bool,
) {
    let wanted = selection_color(world);
    let mut seen = Vec::new();
    let settled = wait_for(INK_TIME, || {
        seen = colors_at(world, place);
        let has_it = seen.iter().any(|color| is_near(*color, wanted));
        (has_it == chosen).then_some(())
    });
    assert!(
        settled.is_some(),
        "area {place:?}: expected selection color {wanted:?} = {chosen}, got {seen:?}"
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
