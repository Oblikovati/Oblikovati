// SPDX-License-Identifier: GPL-2.0-only
//! The preview of an equation curve in the picture of the window (#4430).

use super::super::{format_text_group::curve_format::drawn_share, pick};
use crate::world::BddWorld;

type Place = [f64; 2];

/// Places along each preview.
const SAMPLES: usize = 24;
/// A preview can have a gap where other geometry or a panel covers it.
const DRAWN_PART: f64 = 0.7;
/// The last value of the parameter gives 1 mm, in centimeters.
const UNIT: f64 = 0.1;

fn along(place: impl Fn(f64) -> Place) -> Vec<Place> {
    let part = |number: usize| (number as f64 + 0.5) / SAMPLES as f64;
    (0..SAMPLES).map(|number| place(part(number))).collect()
}

/// Places on the line from the origin to `end`, in centimeters.
///
/// # Example
/// `equation_preview::line([0.1, 0.1])`
pub(super) fn line(end: Place) -> Vec<Place> {
    along(|part| [end[0] * part, end[1] * part])
}

/// Places on the arc around the origin from the X axis through `degrees`.
///
/// # Example
/// `equation_preview::arc(0.5, 360.0)` is a full circle.
pub(super) fn arc(radius: f64, degrees: f64) -> Vec<Place> {
    along(|part| {
        let (sin, cos) = (degrees.to_radians() * part).sin_cos();
        [radius * cos, radius * sin]
    })
}

/// Places on y = x*x/1 mm from x = 0 to 1 mm.
///
/// # Example
/// `equation_preview::parabola()`
pub(super) fn parabola() -> Vec<Place> {
    along(|part| [UNIT * part, UNIT * part * part])
}

/// The view shows a curve at most of `places`, in centimeters.
///
/// # Example
/// `equation_preview::is_drawn(world, &equation_preview::line([0.1, 0.1]))`
pub(super) fn is_drawn(world: &mut BddWorld, places: &[Place]) {
    let pixels = pick::pixels_at(world, places);
    let share = drawn_share(world, &pixels);
    assert!(
        share >= DRAWN_PART,
        "preview: expected a curve at {places:?} (cm), got it at {share:.2} of these places"
    );
}

#[cfg(test)]
mod tests {
    use super::{arc, line, parabola};

    #[test]
    fn a_preview_has_places_only_on_its_curve() {
        assert!(
            line([0.1, 0.1])
                .iter()
                .all(|at| (at[0] - at[1]).abs() < 1.0e-12)
        );
        assert!(
            arc(0.5, 90.0)
                .iter()
                .all(|at| (at[0].hypot(at[1]) - 0.5).abs() < 1.0e-12)
        );
        assert!(
            parabola()
                .iter()
                .all(|at| (at[1] - at[0] * at[0] * 10.0).abs() < 1.0e-12)
        );
    }
}
