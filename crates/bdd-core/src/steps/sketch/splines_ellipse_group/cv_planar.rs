// SPDX-License-Identifier: GPL-2.0-only
//! Work with a control-vertex spline of a 2D sketch, for the steps that a 3D sketch has too
//! (#4430). The steps in `sketch3d/spline` call these functions when the sketch is planar.

use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::format_text_group::curve_format;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::primitives_group::rect_tool;
use crate::steps::sketch::shared::tap_key;
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
use crate::steps::sketch::splines_ellipse_group::spline_draw::FOUR_MM;
use crate::steps::sketch::splines_ellipse_group::spline_math::curve_at;
use crate::steps::sketch::splines_ellipse_group::{curve_picture, spline_draw, spline_polygon};
use crate::world::BddWorld;

pub type Place = [f64; 2];

pub const POLYGON_ROW: &str = "Polygon Visibility";

/// Parts of the curve for a look at its color, away from its ends and from its middle, where a
/// click has its place.
pub const COLOR_PARTS: [f64; 4] = [0.2, 0.35, 0.65, 0.8];

/// The parts for a menu that covers all of the others. The mark of an end can be on them, and its
/// color is near the color of the selection.
pub const END_PARTS: [f64; 2] = [0.06, 0.94];

/// The part of the curve for a right click.
pub const MENU_PART: f64 = 0.2;

/// The leg between the two interior vertices is the farthest one from the curve.
pub const FAR_LEG: usize = 1;

/// A free place below the spline: this part of its width under its lowest vertex.
pub const BELOW_PART: f64 = 0.22;

/// The part of the half width of the spline between it and the menu to its left.
pub const LEFT_PART: f64 = 1.25;

/// Draw a spline with four vertices, leave the command, and see its curve and its polygon.
pub fn create_four(world: &mut BddWorld) {
    spline_draw::start_cv_and_click(world, &FOUR_MM);
    spline_draw::accept_ok(world);
    rect_tool::leave(world);
    assert_eq!(spline_draw::spline_points_cm(world).len(), 4, "vertices");
    ready_with_polygon(world);
}

/// No command is active, the view shows the polygon, and the places of all curves are known.
pub fn ready_with_polygon(world: &mut BddWorld) {
    rect_tool::leave(world);
    pick::look_at_sketch(world);
    spline_polygon::is_shown(world, true);
    annotation::note_shape(world);
}

pub fn polygon_is_shown(world: &mut BddWorld, shown: bool) {
    spline_polygon::is_shown(world, shown);
}

/// Click the first end of the spline and open the list of the items at this place.
pub fn open_end_chooser(world: &mut BddWorld) {
    close_menu(world);
    pick::look_at_sketch(world);
    let end = spline_draw::endpoint_cm(world);
    pick::click(world, Target::At(end));
    pick::chooser_open(world);
}

/// The list has one point and then `curves` curves.
pub fn chooser_lists_curves(world: &BddWorld, curves: usize) {
    pick::chooser_lists(world, &["Point", "Curve"]);
    let found = ["Point", "Curve"].map(|kind| pick::candidate_count(world, kind));
    assert_eq!(found, [1, curves], "points and curves in the list");
}

/// Choose the candidate number `nth` of `kind`; the first one is 0.
pub fn choose_candidate(world: &mut BddWorld, kind: &str, nth: usize) {
    pick::choose_candidate(world, kind, nth);
    pick::chooser_closed(world);
}

pub fn click_curve(world: &mut BddWorld) {
    close_menu(world);
    spline_draw::click_curve(world);
    expect::selected(world, 1);
}

/// Right-click the curve near its first end. The menu is wider than half of the curve, and thus the
/// second half stays visible beside it.
pub fn right_click_curve(world: &mut BddWorld) {
    if !spline_draw::splines(world)[0].kind.contains("control") {
        return spline_draw::right_click_curve(world);
    }
    curve_picture::note(world);
    let at = curve_at(&spline_draw::spline_points_cm(world), MENU_PART);
    pick::right_click(world, Target::At(at));
}

/// The curve is the only selected object, in the color of the selection.
pub fn only_curve_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    curve_is_blue(world, true);
}

/// The curve has the color of the selection, or its own color.
pub fn curve_is_blue(world: &mut BddWorld, blue: bool) {
    move_pointer_away(world);
    let mut free = free_places(world, &COLOR_PARTS);
    if free.is_empty() {
        free = free_places(world, &END_PARTS);
    }
    assert!(!free.is_empty(), "curve: expected a place beside the menu");
    for at in free {
        pick::has_selection_color(world, at, blue);
    }
}

/// The places at `parts` of the curve that no menu covers.
pub fn free_places(world: &mut BddWorld, parts: &[f64]) -> Vec<Place> {
    let areas = covered_areas(world);
    let places = color_places(world, parts).into_iter();
    let is_free = |at: &Place| !is_covered(&areas, pick::pixel_at(world, *at));
    places.filter(is_free).collect()
}

/// The contract gives no more than one sure place on an interpolation curve.
pub fn color_places(world: &BddWorld, parts: &[f64]) -> Vec<Place> {
    let is_control = spline_draw::splines(world)[0].kind.contains("control");
    if !is_control {
        return vec![spline_draw::curve_pick_cm(world)];
    }
    let vertices = spline_draw::spline_points_cm(world);
    let places = parts.iter().map(|part| curve_at(&vertices, *part));
    places.collect()
}

/// Click the leg of the polygon that is far from the curve, and open the menu beside the spline.
pub fn click_leg_and_open_menu(world: &mut BddWorld) {
    let vertices = spline_draw::spline_points_cm(world);
    let [from, to] = [vertices[FAR_LEG], vertices[FAR_LEG + 1]];
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) * 0.5);
    pick::click(world, Target::At(middle));
    open_menu_beside(world);
}

/// Open the menu on a free place beside the spline; the selection stays. The menu has its middle at
/// the pointer and is almost as high as the view. Below a control-vertex spline it covers the
/// curve, and to the left of an interpolation spline it covers the handle of the first point.
pub fn open_menu_beside(world: &mut BddWorld) {
    let points = spline_draw::spline_points_cm(world);
    let is_control = spline_draw::splines(world)[0].kind.contains("control");
    let place = if is_control { place_left } else { place_below };
    let at = place(&points);
    pick::right_click(world, Target::At(at));
    expect::menu_open(world, true);
}

/// The menu has the row for a new vertex, and a check mark at the visible polygon.
pub fn menu_has_insert_and_checked_polygon(world: &BddWorld) {
    curve_format::row_is_offered(world, "Insert Vertex");
    polygon_row_is_checked(world);
}

pub fn polygon_row_is_checked(world: &BddWorld) {
    curve_format::row_is_checked(world, POLYGON_ROW);
}

pub fn polygon_row_is_unchecked(world: &BddWorld) {
    curve_format::row_is_unchecked(world, POLYGON_ROW);
}

/// Close an open menu; a click on it would choose one of its rows.
pub fn close_menu(world: &mut BddWorld) {
    if menu_is_open(world) {
        tap_key(world, "Escape");
        expect::menu_open(world, false);
    }
}

/// The curve below the pointer has the color of the selection too. An open menu keeps the pointer.
pub fn move_pointer_away(world: &mut BddWorld) {
    if !menu_is_open(world) {
        let at = place_below(&spline_draw::spline_points_cm(world));
        pick::hover(world, Target::At(at));
    }
}

pub fn menu_is_open(world: &BddWorld) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes.iter().any(|node| node.role == "menu")
}

pub fn place_below(vertices: &[Place]) -> Place {
    let range = |axis: usize| {
        let values = vertices.iter().map(|at| at[axis]);
        let low = values.clone().fold(f64::INFINITY, f64::min);
        [low, values.fold(f64::NEG_INFINITY, f64::max)]
    };
    let ([left, right], [low, _]) = (range(0), range(1));
    [(left + right) * 0.5, low - (right - left) * BELOW_PART]
}

/// A place below and to the left, so far that a menu there does not cover the vertices.
pub fn place_left(vertices: &[Place]) -> Place {
    let [middle, below] = place_below(vertices);
    let left = vertices.iter().map(|at| at[0]);
    let left = left.fold(f64::INFINITY, f64::min);
    [left - (middle - left) * LEFT_PART, below]
}

#[cfg(test)]
mod tests {
    use super::{place_below, place_left};

    #[test]
    fn the_place_for_the_menu_is_left_of_all_vertices() {
        let place = place_left(&[[0.0, 1.0], [2.0, 5.0], [10.0, 0.0]]);
        assert_eq!(place, [-6.25, -2.2]);
    }

    #[test]
    fn the_free_place_is_under_the_lowest_vertex() {
        let place = place_below(&[[0.0, 1.0], [2.0, 5.0], [10.0, 0.0]]);
        assert_eq!(place, [5.0, -2.2]);
    }
}
