// SPDX-License-Identifier: GPL-2.0-only
//! The copies of a circular pattern in the view (#4430). Before OK the sketch does not have them,
//! thus the pixels of the window show if they are there.

use super::ops::{active_sketch_entities, entity_points_cm};
use crate::steps::drawing::frame_probe::pictures_at;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::format_text_group::curve_format::is_colored;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::view_colors::{RED, is_near};
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

type Place = [f64; 2];

const PREVIEW_TIME: Duration = Duration::from_secs(3);
/// Samples around the outline of one copy.
const SAMPLES: usize = 72;
/// The outline can be dashed, and other curves can cross the place of an absent copy.
const DRAWN: f64 = 0.35;
const ABSENT: f64 = 0.2;
const BRIGHT: u8 = 140;
/// Probes on each side of the area of a sample, which has this many pixels on each side.
const AREA: i16 = 3;

/// What the view shows at the place of a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// The outline of a copy that the pattern makes.
    Copy,
    /// The red outline of a copy that the pattern leaves out.
    LeftOut,
    Nothing,
}

/// The separate point in the rectangle.
///
/// # Example
/// `circular_preview::interior_point(world)`
pub(super) fn interior_point(world: &BddWorld) -> Place {
    match line_tool::free_points(world).first() {
        Some(Target::At(place)) => *place,
        other => panic!("sketch: expected a separate point, got {other:?}"),
    }
}

/// The first circle has a copy with the look `look` at each of the angles, in degrees about
/// `axis`.
///
/// # Example
/// `circular_preview::looks(world, [0.0; 2], &[60.0, 120.0], Look::Copy)`
pub(super) fn looks(world: &mut BddWorld, axis: Place, turns: &[f64], look: Look) {
    let seed = active_sketch_entities(world);
    let seed = seed.into_iter().find(|row| row.kind == "circle");
    let seed = seed.expect("sketch: expected a circle");
    let center = entity_points_cm(&seed)[0];
    for turn in turns {
        let place = turned(center, axis, *turn);
        has_look(world, (place, seed.radius), look);
    }
}

/// The place `center` has the outline of a circle with the look `look`.
///
/// # Example
/// `circular_preview::has_look(world, ([1.0, 0.0], 0.2), Look::Copy)`
pub(super) fn has_look(world: &mut BddWorld, (center, radius): (Place, f64), look: Look) {
    let pixels = pick::pixels_at(world, &outline(center, radius));
    let mut shares = [0.0; 2];
    let settled = wait_for(PREVIEW_TIME, || {
        shares = drawn_and_red(world, &pixels);
        fits(shares, look).then_some(())
    });
    assert!(
        settled.is_some(),
        "circle at {center:?}: expected {look:?}, but the parts with a color and with red are {shares:?}"
    );
}

fn fits([drawn, red]: [f64; 2], look: Look) -> bool {
    match look {
        Look::Copy => drawn >= DRAWN && red < ABSENT,
        Look::LeftOut => red >= DRAWN,
        Look::Nothing => drawn < ABSENT,
    }
}

/// The parts of the samples with a color, and with red. All samples are of one frame.
fn drawn_and_red(world: &mut BddWorld, pixels: &[[i16; 2]]) -> [f64; 2] {
    let area = |[x, y]: &[i16; 2]| [x - AREA / 2, y - AREA / 2, AREA, AREA];
    let areas: Vec<_> = pixels.iter().map(area).collect();
    let pictures = pictures_at(world, &areas, AREA as usize);
    let share = |is_wanted: &dyn Fn(&[u8; 3]) -> bool| {
        let found = pictures.iter().filter(|near| near.iter().any(is_wanted));
        found.count() as f64 / pixels.len() as f64
    };
    [share(&is_curve), share(&|color| is_near(*color, RED))]
}

/// A curve has a color and is bright; the grid has no color, and the fill of the boundary is dark.
fn is_curve(color: &[u8; 3]) -> bool {
    is_colored(color) && color.iter().any(|part| *part >= BRIGHT)
}

fn outline(center: Place, radius: f64) -> Vec<Place> {
    let angles = (0..SAMPLES).map(|index| index as f64 / SAMPLES as f64 * 360.0);
    let right = [center[0] + radius, center[1]];
    angles.map(|angle| turned(right, center, angle)).collect()
}

fn turned(place: Place, axis: Place, degrees: f64) -> Place {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [x, y] = [0, 1].map(|part| place[part] - axis[part]);
    [axis[0] + x * cos - y * sin, axis[1] + x * sin + y * cos]
}

#[cfg(test)]
mod tests {
    use super::{Look, fits, is_curve, turned};

    #[test]
    fn the_fill_of_a_boundary_is_no_curve() {
        assert!(!is_curve(&[41, 69, 122]) && is_curve(&[45, 212, 191]));
    }

    #[test]
    fn a_copy_is_drawn_and_not_red() {
        assert!(fits([0.6, 0.0], Look::Copy) && !fits([0.6, 0.5], Look::Copy));
        assert!(fits([0.6, 0.5], Look::LeftOut) && !fits([0.6, 0.0], Look::LeftOut));
        assert!(fits([0.1, 0.0], Look::Nothing) && !fits([0.6, 0.0], Look::Nothing));
    }

    #[test]
    fn a_quarter_turn_goes_to_the_left() {
        let [x, y] = turned([3.0, 1.0], [1.0, 1.0], 90.0);
        assert!((x - 1.0).abs() < 1.0e-12 && (y - 3.0).abs() < 1.0e-12);
    }
}
