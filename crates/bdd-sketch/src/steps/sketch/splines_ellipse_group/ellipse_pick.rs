// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on an ellipse, its center, and the mark of its axis relation, and the colors that
//! the view shows for them (#4430).

use super::super::{pick, pick::Target, shared::tap_key, shared_asserts::active_sketch_entities};
use super::ellipse_draw::{self, Oval};
use crate::{
    steps::{
        drawing::frame_probe::red_pixels_of_widget, expect, sketch::dimensions_group::annotation,
    },
    world::BddWorld,
};
pub(crate) use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::ellipse_pick::{
    covered_areas, is_covered,
};

const GLYPH: &str = "Horizontal constraint";
/// A place on the curve between the ends of both axes, and away from the mark on the major axis.
const ON_CURVE: f64 = 2.2;
/// Places all around the curve, away from its named points at each quarter.
const AROUND: [f64; 4] = [0.6, 2.2, 3.9, 5.5];
/// The part of an axis for a place inside the ellipse.
const INSIDE: f64 = -0.5;
/// The parts of the half axis for a look at its line. The mark of the relation covers none of them,
/// and a menu on the mark leaves the last ones free in a near view.
const ON_INDICATOR: [f64; 5] = [0.3, 0.5, 0.7, 0.85, 0.93];
/// The pixels from the usual place of the ellipse to its place beside a menu, and from there to the
/// right click. A menu is 470 pixels wide.
const TO_LEFT: [f64; 2] = [440.0, 0.0];
const TO_MENU: [f64; 2] = [640.0, -160.0];
/// In a near view the ellipse is wider than a menu on its center: the view is this many times as
/// large as the major radius.
const NEAR_VIEW: f64 = 1.1;

/// The ellipse of the open fixture. The contract gives only its center, thus the name of the
/// fixture tells its size.
pub(super) fn oval(world: &BddWorld) -> Oval {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "ellipse").count();
    // An offset makes a second ellipse; the one of the fixture stays the first.
    assert!(count > 0, "ellipses in the fixture: expected one, got none");
    let fixture = world.sketch.kv.get(ellipse_draw::FIXTURE);
    match fixture.map(String::as_str) {
        Some("rotated-measured") => ellipse_draw::ROTATED,
        Some("horizontal-selection-candidate") => ellipse_draw::INITIAL,
        Some(ellipse_draw::DRAWN) => ellipse_draw::DRAWN_20_10,
        other => panic!("fixture {other:?}: expected one with a known ellipse"),
    }
}

/// Look at the ellipse and make sure that no command is active and nothing is selected.
pub(in crate::steps::sketch) fn ready(world: &mut BddWorld) {
    let oval = oval(world);
    ellipse_draw::look(world, oval);
    annotation::escape(world, 1);
    expect::status(world, &["Ready"]);
    expect::selected(world, 0);
}

pub(in crate::steps::sketch) fn on_curve(world: &BddWorld) -> Target {
    ellipse_draw::on_curve_at(world, oval(world), ON_CURVE)
}

fn on_axis(world: &BddWorld, part: f64) -> [f64; 2] {
    let oval = oval(world);
    let [x, y] = ellipse_draw::center(world);
    let reach = part * oval.radii[0];
    [x + reach * oval.axis[0], y + reach * oval.axis[1]]
}

pub(in crate::steps::sketch) fn click_curve(world: &mut BddWorld) {
    let at = on_curve(world);
    pick::click(world, at);
}

pub(in crate::steps::sketch) fn right_click_curve(world: &mut BddWorld) {
    let at = on_curve(world);
    pick::right_click(world, at);
}

/// Right-click the curve in a near view: the menu then leaves the other end of the ellipse free, also
/// with one more row for the last command.
pub(super) fn right_click_near_curve(world: &mut BddWorld) {
    look_near(world);
    right_click_curve(world);
}

fn look_near(world: &BddWorld) {
    let center = ellipse_draw::center(world);
    pick::look_at_area(world, center, oval(world).radii[0] * NEAR_VIEW);
}

pub(in crate::steps::sketch) fn click_center(world: &mut BddWorld) {
    let at = ellipse_draw::center(world);
    pick::click(world, Target::At(at));
}

pub(in crate::steps::sketch) fn right_click_center(world: &mut BddWorld) {
    let at = ellipse_draw::center(world);
    pick::right_click(world, Target::At(at));
}

pub(super) fn click_inside(world: &mut BddWorld) {
    let at = on_axis(world, INSIDE);
    pick::click(world, Target::At(at));
}

/// Open the menu on a free place; the selection stays. The ellipse moves to the left part of the
/// view first, thus the menu and the cue of the last click do not cover it.
pub(super) fn open_menu_outside(world: &mut BddWorld) {
    let oval = oval(world);
    ellipse_draw::look(world, oval);
    let middle = pixels_from_center(world, TO_LEFT);
    pick::look_at_area(world, middle, ellipse_draw::view_size(oval));
    let at = pixels_from_center(world, TO_MENU);
    pick::right_click(world, Target::At(at));
    expect::menu_open(world, true);
}

fn pixels_from_center(world: &BddWorld, offset: [f64; 2]) -> [f64; 2] {
    pixels_from(world, ellipse_draw::center(world), offset)
}

/// The place of the sketch that is `[right, down]` pixels from `center`.
///
/// # Example
/// `ellipse_pick::pixels_from(world, [0.0; 2], [130.0, 0.0])`
pub(super) fn pixels_from(world: &BddWorld, center: [f64; 2], [right, down]: [f64; 2]) -> [f64; 2] {
    let from = pick::pixel_at(world, center).map(f64::from);
    let along = |step: [f64; 2]| {
        let to = pick::pixel_at(world, [center[0] + step[0], center[1] + step[1]]);
        [f64::from(to[0]) - from[0], f64::from(to[1]) - from[1]]
    };
    let (x, y) = (along([1.0, 0.0]), along([0.0, 1.0]));
    let area = x[0] * y[1] - x[1] * y[0];
    [
        center[0] + (right * y[1] - down * y[0]) / area,
        center[1] + (down * x[0] - right * x[1]) / area,
    ]
}

pub(super) fn close_menu(world: &mut BddWorld) {
    tap_key(world, "Escape");
    expect::menu_open(world, false);
}

pub(in crate::steps::sketch) fn click_glyph(world: &mut BddWorld) {
    let clicked = world.click_widget(GLYPH);
    clicked.unwrap_or_else(|cause| panic!("click the mark {GLYPH:?}: {cause}"));
}

/// Right-click the mark in a near view: the menu then leaves the ends of the ellipse free.
pub(in crate::steps::sketch) fn right_click_glyph(world: &mut BddWorld) {
    // A drawn ellipse is beside another curve, which must stay in the view.
    if world
        .sketch
        .kv
        .get(ellipse_draw::FIXTURE)
        .map(String::as_str)
        == Some(ellipse_draw::DRAWN)
    {
        return pick::right_click_clearest_glyph(world, GLYPH);
    }
    look_near(world);
    let clicked = world.right_click_widget(GLYPH);
    clicked.unwrap_or_else(|cause| panic!("right-click the mark {GLYPH:?}: {cause}"));
}

/// The mark is selected, and it has the red color of a selected mark. The menu of a right-click
/// opens on the mark; the accessible state is then the only one that the window shows.
pub(super) fn glyph_is_red(world: &mut BddWorld) {
    expect::widget_checked(world, &[GLYPH], true);
    if glyph_is_covered(world) {
        return;
    }
    let red = red_pixels_of_widget(world, GLYPH);
    assert!(red > 0, "mark {GLYPH:?}: expected red, got no red pixel");
}

fn glyph_is_covered(world: &BddWorld) -> bool {
    let mark = world.find_widget(GLYPH).expect("the mark in the view");
    let middle = mark.center().expect("bounds of the mark");
    is_covered(&covered_areas(world), middle)
}

/// The mark is visible, and it does not have the red color of a selected mark.
pub(super) fn glyph_is_plain(world: &mut BddWorld) {
    expect::widget_checked(world, &[GLYPH], false);
    let red = red_pixels_of_widget(world, GLYPH);
    assert_eq!(red, 0, "mark {GLYPH:?}: expected no red pixel");
}

pub(super) fn glyph_is_away(world: &mut BddWorld) {
    expect::text_absent(world, &[GLYPH]);
}

/// The curve has the color of the selection all around, or at none of these places.
pub(super) fn curve_is_blue(world: &mut BddWorld, blue: bool) {
    let oval = oval(world);
    let around = AROUND.map(|angle| ellipse_draw::place_on_curve(world, oval, angle));
    for at in uncovered(world, &around) {
        pick::has_selection_color(world, at, blue);
    }
}

/// The places that no menu and no cue covers; the picture tells nothing about the other ones.
fn uncovered(world: &BddWorld, places: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let areas = covered_areas(world);
    let is_free = |at: &[f64; 2]| !is_covered(&areas, pick::pixel_at(world, *at));
    let free: Vec<_> = places.iter().copied().filter(is_free).collect();
    assert!(!free.is_empty(), "{places:?}: all are below {areas:?}");
    free
}

pub(super) fn center_is_blue(world: &mut BddWorld, blue: bool) {
    let at = ellipse_draw::center(world);
    pick::has_selection_color(world, uncovered(world, &[at])[0], blue);
}

/// The line from the center to one end of the major axis is visible in the color of the selection.
pub(super) fn indicator_is_shown(world: &mut BddWorld, shown: bool) {
    let along = ON_INDICATOR.map(|part| on_axis(world, part));
    pick::has_selection_color(world, uncovered(world, &along)[0], shown);
}

/// The ellipse is at its place with its size: a click there selects it.
pub(super) fn remains(world: &mut BddWorld) {
    let oval = oval(world);
    let nodes = world.query_widgets().expect("query widgets");
    if nodes.iter().any(|node| node.role == "menu") {
        close_menu(world);
    }
    ellipse_draw::has_shape(world, oval);
}
