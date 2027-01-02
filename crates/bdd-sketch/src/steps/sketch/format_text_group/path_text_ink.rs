// SPDX-License-Identifier: GPL-2.0-only
//! Where the view draws the letters of a geometry text (#4430). The API has no layout of such a
//! text, thus these checks read the picture of the window.

use super::path_text_tool::{self, Path};
use crate::{
    steps::{
        drawing::frame_probe::{capture_framebuffer, frame_rect, rgb_at},
        sketch::{
            pick,
            view_colors::{Color, PURPLE, RED, is_near},
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

/// A curve, its end points and its middle mark can have the color of a new text, thus the places on them do not count.
const CURVE_HALF: f64 = 0.04;
const POINT_HALF: f64 = 0.1;
/// The usual letters beside the level line and beside the arc.
pub(super) const LEVEL_TEXT: (Path, Color) = (Path::Level, PURPLE);
pub(super) const ARC_TEXT: (Path, Color) = (Path::Arc, PURPLE);
pub(super) const LEVEL_LENGTH: f64 = 4.0;
/// Letters at an end of a curve, or at its middle, have at most this distance from it.
pub(super) const NEAR_END: f64 = 0.12;
const TIME: Duration = Duration::from_secs(5);
/// Letters in this distance from a curve belong to it.
const REACH: f64 = 1.1;
/// A place of a letter that did not move, in centimeters: about two pixels.
pub(super) const STILL: f64 = 0.06;
/// The smallest number of colored pixels that is a letter.
const LETTER_PIXELS: usize = 6;
const AXIS_HALF: f64 = 0.05;
const NOTE: &str = "path_text_ink";

/// The place of the letters beside one curve, in centimeters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ink {
    /// The first and the last letter part along the curve, from its start.
    pub along: [f64; 2],
    /// The nearest and the farthest part from the curve: up or outside is positive.
    pub away: [f64; 2],
    pub pixels: usize,
    /// A pixel of a letter, on the sketch.
    pub place: [f64; 2],
}

impl Ink {
    /// Whether the letters have the same place.
    pub(super) fn is_at(&self, other: &Self) -> bool {
        let pairs = self.along.iter().zip(other.along);
        let mut pairs = pairs.chain(self.away.iter().zip(other.away));
        pairs.all(|(one, two)| (one - two).abs() <= STILL)
    }

    pub(super) fn middle(&self) -> f64 {
        0.5 * (self.along[0] + self.along[1])
    }

    pub(super) fn height(&self) -> f64 {
        self.away[1] - self.away[0]
    }

    pub(super) fn width(&self) -> f64 {
        self.along[1] - self.along[0]
    }
}

/// The distance along `path` and away from it.
fn beside(path: Path, at: [f64; 2]) -> [f64; 2] {
    let [from, to] = path.frame();
    let (x, y) = (at[0] - from[0], at[1] - from[1]);
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy);
    if path == Path::Arc {
        let (x, y) = (at[0] - to[0], at[1] - to[1]);
        // The arc goes from the left over its top to the right.
        let turned = y.atan2(-x);
        return [turned * length, x.hypot(y) - length];
    }
    [(x * dx + y * dy) / length, (y * dx - x * dy) / length]
}

/// The letters in `color` beside `path` in the picture now; `None` without letters.
pub(super) fn find(world: &mut BddWorld, path: Path, color: Color) -> Option<Ink> {
    let places = colored_places(world, color);
    let near = places.into_iter().filter_map(|at| {
        let [along, away] = beside(path, at);
        let is_beside = (CURVE_HALF..=REACH).contains(&away.abs());
        let length = path_length(path);
        let mut points = [0.0, 0.5 * length, length].into_iter();
        let is_beside = is_beside && points.all(|point| (along - point).hypot(away) > POINT_HALF);
        // The view draws the axes of the sketch in red and in green.
        let is_beside = is_beside && at.iter().all(|part| part.abs() > AXIS_HALF);
        let is_near = is_beside && (-REACH..=path_length(path) + REACH).contains(&along);
        is_near.then_some((at, [along, away]))
    });
    let near: Vec<_> = near.collect();
    if near.len() < LETTER_PIXELS {
        return None;
    }
    let range = |axis: usize| {
        let values = near.iter().map(|(_, beside)| beside[axis]);
        values.fold([f64::MAX, f64::MIN], |[low, high], value| {
            [low.min(value), high.max(value)]
        })
    };
    Some(Ink {
        along: range(0),
        away: range(1),
        pixels: near.len(),
        place: near[near.len() / 2].0,
    })
}

fn path_length(path: Path) -> f64 {
    let [from, to] = path.frame();
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    match path {
        Path::Arc => length * std::f64::consts::PI,
        _ => length,
    }
}

/// The places on the sketch of all pixels with `color` around the curves.
fn colored_places(world: &mut BddWorld, color: Color) -> Vec<[f64; 2]> {
    let view = pick::screen_sketch(world).1;
    let pixel = |at| view.pixel(at).expect("the sketch in the view");
    let [origin, right, up] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(pixel);
    let x = [right[0] - origin[0], right[1] - origin[1]];
    let y = [up[0] - origin[0], up[1] - origin[1]];
    let turn = x[0] * y[1] - x[1] * y[0];
    let on_sketch = |[px, py]: [f64; 2]| {
        let (px, py) = (px - origin[0], py - origin[1]);
        [
            (px * y[1] - py * y[0]) / turn,
            (py * x[0] - px * x[1]) / turn,
        ]
    };
    let picture = capture_framebuffer(world);
    let window = world.window_bounds().expect("bounds of the window");
    let (_, scale) = frame_rect(window, window, [picture.width, picture.height]);
    let (width, height) = (picture.width as i32, picture.height as i32);
    let pixels = (0..height).flat_map(|row| (0..width).map(move |column| [column, row]));
    let colored = pixels.filter(|[column, row]| {
        rgb_at(&picture, *column, *row).is_some_and(|seen| is_near(seen, color))
    });
    let on_screen = |at: [i32; 2]| {
        [0, 1].map(|axis| {
            f64::from(window[axis]) + (f64::from(at[axis]) + 0.5) / f64::from(scale[axis])
        })
    };
    colored.map(|at| on_sketch(on_screen(at))).collect()
}

/// Wait until the letters in `color` beside `path` are as `fits` tells, and keep their place.
///
/// # Example
/// `path_text_ink::settles(world, (Path::Level, PURPLE), "below", |ink| ink.away[1] < 0.0)`
pub(super) fn settles(
    world: &mut BddWorld,
    (path, color): (Path, Color),
    wanted: &str,
    fits: impl Fn(&Ink) -> bool,
) -> Ink {
    let mut seen = None;
    let settled = wait_for(TIME, || {
        seen = find(world, path, color);
        seen.filter(&fits)
    });
    let ink = settled.unwrap_or_else(|| {
        panic!("letters {color:?} beside {path:?}: expected {wanted}, got {seen:?}")
    });
    note(world, &ink);
    ink
}

/// There are letters in `color` beside `path`.
///
/// # Example
/// `path_text_ink::is_there(world, Path::Arc, PURPLE)`
pub(super) fn is_there(world: &mut BddWorld, path: Path, color: Color) -> Ink {
    settles(world, (path, color), "letters", |_| true)
}

/// There are no letters beside `path`, in no color of a text.
///
/// # Example
/// `path_text_ink::is_absent(world, Path::Oblique)`
pub(super) fn is_absent(world: &mut BddWorld, path: Path) {
    let mut seen = None;
    let settled = wait_for(TIME, || {
        seen = find(world, path, PURPLE).or_else(|| find(world, path, RED));
        seen.is_none().then_some(())
    });
    assert!(
        settled.is_some(),
        "letters beside {path:?}: expected none, got {seen:?}"
    );
}

/// The letters in `color` beside `path` are where the step before saw them.
///
/// # Example
/// `path_text_ink::is_still(world, Path::Level, PURPLE)`
pub(super) fn is_still(world: &mut BddWorld, path: Path, color: Color) {
    let before = noted(world);
    // A wrong change needs some frames to be on the screen.
    world.settle_input();
    settles(world, (path, color), &format!("{before:?}"), |ink| {
        ink.is_at(&before)
    });
}

/// Keep the place of the letters for a later step.
fn note(world: &mut BddWorld, ink: &Ink) {
    let parts = [ink.along, ink.away, ink.place].concat();
    let text = serde_json::json!([parts, ink.pixels]).to_string();
    world.sketch.kv.insert(NOTE.into(), text);
}

/// The place of the letters that the step before saw.
///
/// # Example
/// `path_text_ink::noted(world).middle()`
pub(super) fn noted(world: &BddWorld) -> Ink {
    let text = world.sketch.kv.get(NOTE).expect("letters of a step before");
    let (parts, pixels): (Vec<f64>, usize) = serde_json::from_str(text).expect("noted letters");
    let pair = |start: usize| [parts[start], parts[start + 1]];
    Ink {
        along: pair(0),
        away: pair(2),
        pixels,
        place: pair(4),
    }
}

/// Create the text `letters` on `path` with Update. The window stays open.
///
/// # Example
/// `path_text_ink::apply_new(world, Path::Level, "ab")`
pub(super) fn apply_new(world: &mut BddWorld, path: Path, letters: &str) -> Ink {
    path_text_tool::open_on(world, path);
    path_text_tool::write(world, letters);
    path_text_tool::update(world);
    is_there(world, path, PURPLE)
}

/// Create the purple text ab along the full level line. The window stays open.
///
/// # Example
/// `path_text_ink::create_fitted_ab(world)`
pub(super) fn create_fitted_ab(world: &mut BddWorld) {
    path_text_tool::open_on(world, Path::Level);
    path_text_tool::write(world, "ab");
    path_text_tool::turn_on(world, "Fit Text");
    path_text_tool::update(world);
    is_there(world, Path::Level, PURPLE);
}

/// The level line has red letters that are higher than the usual ones, and no purple letters.
///
/// # Example
/// `path_text_ink::is_large_and_red(world)`
pub(super) fn is_large_and_red(world: &mut BddWorld) {
    // A letter of 6.10 mm without a descender, and its underline.
    settles(world, (Path::Level, RED), "letters of 6.10 mm", |ink| {
        ink.height() > 0.4
    });
    assert_eq!(find(world, Path::Level, PURPLE), None, "purple letters");
    path_text_tool::has_texts(world, 1);
}

#[cfg(test)]
mod tests {
    use super::{Path, beside};

    #[test]
    fn a_place_beside_a_curve_has_its_distance_from_the_start_and_from_the_curve() {
        let same = |found: [f64; 2], wanted: [f64; 2]| {
            let near = |axis: usize| (found[axis] - wanted[axis]).abs() < 1e-9; // tol:test
            assert!(near(0) && near(1), "expected {wanted:?}, got {found:?}");
        };
        same(beside(Path::Level, [1.0, 2.5]), [1.0, -0.5]);
        same(beside(Path::Arc, [2.0, 7.5]), [std::f64::consts::PI, 0.5]);
        same(beside(Path::Arc, [1.0, 5.0]), [0.0, -1.0]);
    }
}
