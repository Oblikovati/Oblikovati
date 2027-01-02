// SPDX-License-Identifier: GPL-2.0-only
//! The curves of a preview in the view (#4430). A curve is there when most places along it have a
//! color; the panels can cover some of these places.

use super::super::{format_text_group::curve_format::drawn_share, pick};
use super::rotate_state::{Curve, Place};
use crate::{wait::wait_for, world::BddWorld};
use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::ellipse_pick::{
    covered_areas, is_covered,
};
use std::time::Duration;

const PREVIEW_TIME: Duration = Duration::from_millis(3000);
/// Samples along one curve of a preview.
const SAMPLES: usize = 80;
/// The part of the samples that a drawn curve and an absent curve have. Other curves can cross it.
const DRAWN: f64 = 0.9;
const ABSENT: f64 = 0.5;
/// The panels leave at least this part of the samples free, or the check has no meaning.
const FREE: f64 = 0.25;

/// The view shows the lines and circles `curves`, or it does not.
///
/// # Example
/// `drawn_curves::curves_are_drawn(world, &curves, true)`
pub(super) fn curves_are_drawn(world: &mut BddWorld, curves: &[Curve], drawn: bool) {
    let places: Vec<Place> = curves.iter().flat_map(samples).collect();
    places_are_drawn(world, &places, drawn);
}

/// The view shows an ellipse at `center` with these radii along the X and the Y axis, or not.
///
/// # Example
/// `drawn_curves::ellipse_is_drawn(world, [2.0, 1.0], [1.0, 0.5], true)`
pub(super) fn ellipse_is_drawn(world: &mut BddWorld, center: Place, radii: [f64; 2], drawn: bool) {
    let places: Vec<Place> = parts().map(|part| around(center, radii, part)).collect();
    places_are_drawn(world, &places, drawn);
}

fn places_are_drawn(world: &mut BddWorld, places: &[Place], drawn: bool) {
    let mut pixels = pick::pixels_at(world, places);
    let panels = covers_of(world);
    pixels.retain(|at| !is_covered(&panels, *at));
    let free = pixels.len() as f64 / places.len() as f64;
    assert!(
        free >= FREE,
        "preview: panels {panels:?} cover all but {free:.2}"
    );
    let mut share = 0.0;
    let settled = wait_for(PREVIEW_TIME, || {
        share = drawn_share(world, &pixels);
        let fits = if drawn {
            share >= DRAWN
        } else {
            share < ABSENT
        };
        fits.then_some(())
    });
    assert!(
        settled.is_some(),
        "preview from {:?} to {:?}: expected drawn = {drawn}, but {share:.2} of it has a color",
        places.first(),
        places.last()
    );
}

/// The areas of the open panels, of the menus, and of the list of candidates, in pixels.
fn covers_of(world: &BddWorld) -> Vec<[i16; 4]> {
    let nodes = world.query_widgets().expect("query widgets").into_iter();
    let panels = nodes.filter(|node| node.role == "dialog");
    let panels = panels.filter_map(|node| node.bounds);
    panels.chain(covered_areas(world)).collect()
}

fn parts() -> impl Iterator<Item = f64> {
    (0..SAMPLES).map(|index| (index as f64 + 0.5) / SAMPLES as f64)
}

/// Places along a line without its ends, or around a circle.
fn samples(curve: &Curve) -> Vec<Place> {
    let at = |part: f64| match curve.points.as_slice() {
        [from, to] => {
            let part = 0.1 + 0.8 * part;
            [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
        }
        [center] => around(*center, [curve.radius; 2], part),
        points => panic!("preview of {points:?}: expected a line or a circle"),
    };
    parts().map(at).collect()
}

fn around(center: Place, radii: [f64; 2], part: f64) -> Place {
    let (sin, cos) = (part * std::f64::consts::TAU).sin_cos();
    [center[0] + radii[0] * cos, center[1] + radii[1] * sin]
}

#[cfg(test)]
mod tests {
    use super::{SAMPLES, around, samples};
    use crate::steps::sketch::transforms_group::rotate_state::Curve;

    fn curve(points: &str, radius: f64) -> Curve {
        let text = format!(r#"{{"id":1,"kind":"line","points":{points},"radius":{radius}}}"#);
        serde_json::from_str(&text).expect("a curve")
    }

    #[test]
    fn the_samples_of_a_line_do_not_have_its_ends() {
        let places = samples(&curve("[[0.0,0.0],[10.0,0.0]]", 0.0));
        assert_eq!(places.len(), SAMPLES);
        assert!(places.iter().all(|at| (1.0..9.0).contains(&at[0])));
    }

    #[test]
    fn the_samples_of_a_circle_are_on_it() {
        let places = samples(&curve("[[1.0,2.0]]", 3.0));
        let radius = |at: &[f64; 2]| (at[0] - 1.0).hypot(at[1] - 2.0);
        assert!(places.iter().all(|at| (radius(at) - 3.0).abs() < 1.0e-9));
    }

    #[test]
    fn an_ellipse_starts_at_its_large_radius() {
        assert_eq!(around([2.0, 1.0], [1.0, 0.5], 0.0), [3.0, 1.0]);
        assert!((around([2.0, 1.0], [1.0, 0.5], 0.25)[1] - 1.5).abs() < 1.0e-12);
    }
}
