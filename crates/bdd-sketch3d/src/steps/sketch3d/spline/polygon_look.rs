// SPDX-License-Identifier: GPL-2.0-only
//! The control-vertex spline of a 3D sketch in the picture of the window: its curve, its vertices,
//! and its dotted control polygon (#4430).

use crate::steps::camera_view::Space;
use crate::steps::sketch::curve_format::holds;
use crate::steps::sketch::pick::ink::area_has_selection_color;
use crate::steps::sketch::splines_ellipse_group::spline_polygon::{
    CURVE_SPACE, DOTTED_SHARE, HIDDEN_SHARE, LEG_PARTS, gap, settled_share,
};
use crate::steps::sketch3d::arc::live::entities;
use crate::steps::sketch3d::constraint_ops::set_camera_view;
use crate::steps::sketch3d::equation_curve::body::{self, pixel_of};
use crate::steps::sketch3d::shared_live::{
    click_viewport_offset, hover_viewport_offset, right_click_viewport_offset,
};
use crate::steps::sketch3d::{geometry_trace, pick_colour};
use crate::world::BddWorld;
use oblikovati_api::types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE;

type Pixel = [i16; 2];

/// Places on the curve, away from its ends.
const CURVE_PARTS: [f64; 9] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9];
const LEG_SAMPLES: usize = 60;
/// Half of the size of the cross on a selected vertex, in pixels.
const CROSS: i16 = 7;
/// The check of a place on the curve looks at the pixels around it, and a leg is some pixels wide.
const CLEAR_OF_LEG: f64 = 8.0;
/// The view then has all of the spline, also when a click aims at one of its ends, and the menu of
/// the click leaves a part of the curve free.
const EYE_CM: f64 = 8.0;

/// Look at `place` and click it with the left button.
///
/// # Example
/// `polygon_look::click(world, [1.5, 2.0, 0.0])`
pub(super) fn click(world: &mut BddWorld, place: Space) {
    aim(world, place);
    click_viewport_offset(world, 0, 0);
}

/// Look at `place` and click it with the right button.
///
/// # Example
/// `polygon_look::right_click(world, [1.5, 2.0, 0.0])`
pub(super) fn right_click(world: &mut BddWorld, place: Space) {
    aim(world, place);
    right_click_viewport_offset(world, 0, 0);
}

fn aim(world: &mut BddWorld, [x, y, z]: Space) {
    geometry_trace::note_first(world);
    set_camera_view(world, [x, y, z + EYE_CM], [x, y, z], "aim-spline");
    pick_colour::note(world);
}

/// The curve has the color of the selection, or no free place of it has this color.
///
/// # Example
/// `polygon_look::curve_is_selected(world, false)`
pub(in crate::steps::sketch3d) fn curve_is_selected(world: &mut BddWorld, chosen: bool) {
    leave_items(world);
    let mut places = curve_places(world);
    if !chosen {
        // The polygon can be selected, and it touches the curve near the ends.
        let polygon = polygon_pixels(world);
        places.retain(|at| distance_to_curve(&polygon, pixel_of(world, *at)) > CLEAR_OF_LEG);
    }
    body::curve_has_selection_color(world, &places, chosen);
}

/// Click the polygon at `place`. The dots there then have the color of the selection.
///
/// # Example
/// `polygon_look::click_leg(world, [0.75, 1.0, 0.0])`
pub(super) fn click_leg(world: &mut BddWorld, place: Space) {
    click(world, place);
    leave_items(world);
    let [x, y] = pixel_of(world, place);
    let dots = [x - CROSS, y - CROSS, 2 * CROSS + 1, 2 * CROSS + 1];
    area_has_selection_color(world, dots, true);
}

/// The curve has the color of the item below the pointer.
///
/// # Example
/// `polygon_look::curve_is_green(world)`
pub(super) fn curve_is_green(world: &mut BddWorld) {
    let places = curve_places(world);
    body::curve_is_green(world, &places);
}

/// The vertex `index` has the color of the selection, or a different one.
///
/// # Example
/// `polygon_look::vertex_is_selected(world, 1, true)`
pub(in crate::steps::sketch3d) fn vertex_is_selected(
    world: &mut BddWorld,
    index: usize,
    chosen: bool,
) {
    leave_items(world);
    // The cue and the menu of a click start beside the mark of the vertex, and do not cover it.
    // The dot of the point covers the middle of the cross that shows the selection.
    let [x, y] = pixel_of(world, vertices(world)[index]);
    let cross = [x - CROSS, y - CROSS, 2 * CROSS + 1, 2 * CROSS + 1];
    area_has_selection_color(world, cross, chosen);
}

/// The picture has the dotted polygon and the marks of its interior vertices, or none of them. The
/// curve and its two ends are there in each case.
///
/// # Example
/// `polygon_look::polygon_is_shown(world, false)`
pub(in crate::steps::sketch3d) fn polygon_is_shown(world: &mut BddWorld, shown: bool) {
    look_at_all(world);
    let [first, second, third, last] = vertices(world);
    let legs = leg_pixels(world);
    let limits = if shown {
        [DOTTED_SHARE, 1.0]
    } else {
        [0.0, HIDDEN_SHARE]
    };
    share_is(world, "polygon", &legs, limits);
    let inner = uncovered(world, &[second, third]);
    let wanted = f64::from(u8::from(shown));
    share_is(world, "interior vertices", &inner, [wanted; 2]);
    let curve = curve_places(world).into_iter().chain([first, last]);
    let curve = uncovered(world, &curve.collect::<Vec<_>>());
    share_is(world, "curve and its ends", &curve, [1.0; 2]);
}

/// The pixels that no menu covers.
fn uncovered(world: &BddWorld, places: &[Space]) -> Vec<Pixel> {
    let nodes = world.query_widgets().expect("accessible widgets");
    let menus = nodes.iter().filter(|node| node.role == "menu");
    let menus: Vec<[i16; 4]> = menus.filter_map(|node| node.bounds).collect();
    let pixels = places.iter().map(|at| pixel_of(world, *at));
    let pixels: Vec<Pixel> = pixels
        .filter(|at| !menus.iter().any(|menu| holds(*menu, *at)))
        .collect();
    assert!(
        !pixels.is_empty(),
        "spline: menus {menus:?} cover each of {places:?}"
    );
    pixels
}

/// The part of the pixels that has ink is between the limits.
fn share_is(world: &mut BddWorld, what: &str, pixels: &[Pixel], [low, high]: [f64; 2]) {
    let fits = |share: f64| (low..=high).contains(&share);
    let share = settled_share(world, pixels, fits);
    assert!(
        fits(share),
        "{what}: expected ink on a part from {low} to {high}, got {share:.2}"
    );
}

/// `place` is farther from the curve than a click can reach.
///
/// # Example
/// `polygon_look::is_apart_from_curve(world, [1.5, 2.0, 0.0])`
pub(super) fn is_apart_from_curve(world: &mut BddWorld, place: Space) {
    look_at_all(world);
    let at = pixel_of(world, place);
    let nearest = distance_to_curve(&curve_pixels(world), at);
    assert!(
        nearest > CURVE_SPACE,
        "{place:?}: expected it apart from the curve, got {nearest} pixels"
    );
}

/// An open menu closes when the view turns. Then the check uses the view of the click.
fn look_at_all(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("accessible widgets");
    if nodes.iter().any(|node| node.role == "menu") {
        return;
    }
    let [first, .., last] = vertices(world);
    let middle = between(first, last, 0.5);
    let [x, y, z] = middle;
    set_camera_view(world, [x, y, z + EYE_CM], middle, "all-of-spline");
    leave_items(world);
}

/// The item below the pointer is green, also when it is selected. An open menu keeps the pointer.
fn leave_items(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("accessible widgets");
    if !nodes.iter().any(|node| node.role == "menu") {
        hover_viewport_offset(world, 200, 220);
    }
}

/// The four control vertices of the spline of the scenario, in centimeters.
fn vertices(world: &BddWorld) -> [Space; 4] {
    let rows = entities(world);
    let kind = SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref();
    let spline = rows.iter().find(|row| row.kind == kind);
    let spline = spline.unwrap_or_else(|| panic!("{kind}: expected it in {rows:?}"));
    let points = spline.points.iter().flatten().flatten();
    let places = points.filter_map(|at| at.as_slice().try_into().ok());
    let places: Vec<Space> = places.collect();
    let four = places.as_slice().try_into();
    four.unwrap_or_else(|_| panic!("{kind}: expected four vertices, got {places:?}"))
}

fn between(from: Space, to: Space, part: f64) -> Space {
    [0, 1, 2].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// Four vertices give one cubic Bezier curve.
fn curve_at([a, b, c, d]: [Space; 4], part: f64) -> Space {
    let [ab, bc, cd] = [(a, b), (b, c), (c, d)].map(|(from, to)| between(from, to, part));
    let [abc, bcd] = [(ab, bc), (bc, cd)].map(|(from, to)| between(from, to, part));
    between(abc, bcd, part)
}

fn curve_places(world: &BddWorld) -> Vec<Space> {
    let vertices = vertices(world);
    CURVE_PARTS.map(|part| curve_at(vertices, part)).to_vec()
}

/// All of the polygon, also the parts near its vertices.
fn polygon_pixels(world: &BddWorld) -> Vec<Pixel> {
    let parts = 0..=LEG_SAMPLES;
    let parts: Vec<f64> = parts.map(|at| at as f64 / LEG_SAMPLES as f64).collect();
    let vertices = vertices(world);
    let legs = vertices.windows(2);
    let along = |leg: &[Space]| {
        parts.clone().into_iter().map({
            let [from, to] = [leg[0], leg[1]];
            move |part| between(from, to, part)
        })
    };
    legs.flat_map(along).map(|at| pixel_of(world, at)).collect()
}

fn curve_pixels(world: &BddWorld) -> Vec<Pixel> {
    let vertices = vertices(world);
    let parts = (0..=LEG_SAMPLES).map(|index| index as f64 / LEG_SAMPLES as f64);
    let places = parts.map(|part| curve_at(vertices, part));
    places.map(|at| pixel_of(world, at)).collect()
}

fn distance_to_curve(curve: &[Pixel], at: Pixel) -> f64 {
    let gaps = curve.iter().map(|place| gap(*place, at));
    gaps.fold(f64::INFINITY, f64::min)
}

/// The pixels of the legs that are apart from the curve and that no menu and no cue covers.
fn leg_pixels(world: &BddWorld) -> Vec<Pixel> {
    let curve = curve_pixels(world);
    let legs = body::free_pixels(world, &leg_places(&vertices(world)));
    let apart = |at: &Pixel| distance_to_curve(&curve, *at) > CURVE_SPACE;
    let legs: Vec<Pixel> = legs.into_iter().filter(apart).collect();
    assert!(!legs.is_empty(), "polygon: the curve covers each leg");
    legs
}

fn leg_places(vertices: &[Space]) -> Vec<Space> {
    let [first, last] = LEG_PARTS;
    let part = |index: usize| first + (last - first) * index as f64 / LEG_SAMPLES as f64;
    let legs = vertices.windows(2);
    let along = |leg: &[Space], index| between(leg[0], leg[1], part(index));
    legs.flat_map(|leg| (0..=LEG_SAMPLES).map(move |index| along(leg, index)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOUR: [Space; 4] = [[0.0; 3], [1.5, 2.0, 0.0], [3.0, -1.0, 0.0], [4.5, 1.0, 0.0]];

    #[test]
    fn the_curve_goes_from_the_first_to_the_last_vertex() {
        assert_eq!(
            [curve_at(FOUR, 0.0), curve_at(FOUR, 1.0)],
            [FOUR[0], FOUR[3]]
        );
        assert_eq!(curve_at(FOUR, 0.5), [2.25, 0.5, 0.0]);
    }

    #[test]
    fn the_samples_of_a_leg_stay_away_from_its_vertices() {
        let places = leg_places(&FOUR);
        assert_eq!(places.len(), 3 * (LEG_SAMPLES + 1));
        assert!(places.iter().all(|at| !FOUR.contains(at)));
        assert!((places[0][0] - 1.5 * LEG_PARTS[0]).abs() < 1.0e-9);
    }

    #[test]
    fn the_distance_is_to_the_nearest_place_of_the_curve() {
        assert_eq!(distance_to_curve(&[[0, 0], [10, 0]], [10, 7]), 7.0);
    }
}
