// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on an ellipse, its center, and the mark of its axis relation, and the colors that
//! the view shows for them (#4430).

use super::super::{pick, pick::Target, shared::tap_key, shared_asserts::active_sketch_entities};
use super::ellipse_draw::{self, Oval};
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::red_pixels_of_widget, expect, sketch::dimensions_group::annotation,
    },
    world::BddWorld,
};

const GLYPH: &str = "Horizontal constraint";
/// A place on the curve between the ends of both axes, and away from the mark on the major axis.
const ON_CURVE: f64 = 2.2;
/// Places all around the curve, away from its named points at each quarter.
const AROUND: [f64; 4] = [0.6, 2.2, 3.9, 5.5];
/// The part of an axis for a place inside the ellipse, and for a free place outside of it.
const INSIDE: f64 = -0.5;
const OUTSIDE: f64 = -1.7;
/// The space around the buttons of the cue, in pixels.
const BORDER: i16 = 14;
/// A place on the half axis that the mark of the relation does not cover.
const ON_INDICATOR: f64 = 0.3;

/// The ellipse of the open fixture. The contract gives only its center, thus the name of the
/// fixture tells its size.
pub(super) fn oval(world: &BddWorld) -> Oval {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "ellipse").count();
    assert_eq!(count, 1, "ellipses in the fixture");
    let fixture = world.sketch.kv.get(ellipse_draw::FIXTURE);
    match fixture.map(String::as_str) {
        Some("rotated-measured") => ellipse_draw::ROTATED,
        Some("horizontal-selection-candidate") => ellipse_draw::INITIAL,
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

fn on_curve(world: &BddWorld) -> Target {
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

/// Open the menu on a free place; the selection stays.
pub(super) fn open_menu_outside(world: &mut BddWorld) {
    let at = on_axis(world, OUTSIDE);
    pick::right_click(world, Target::At(at));
    expect::menu_open(world, true);
}

pub(super) fn close_menu(world: &mut BddWorld) {
    tap_key(world, "Escape");
    expect::menu_open(world, false);
}

pub(in crate::steps::sketch) fn click_glyph(world: &mut BddWorld) {
    let clicked = world.click_widget(GLYPH);
    clicked.unwrap_or_else(|cause| panic!("click the mark {GLYPH:?}: {cause}"));
}

pub(in crate::steps::sketch) fn right_click_glyph(world: &mut BddWorld) {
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
    let areas = covered_areas(world);
    let free = around
        .into_iter()
        .filter(|at| !is_covered(&areas, pick::pixel_at(world, *at)));
    let free: Vec<[f64; 2]> = free.collect();
    assert!(!free.is_empty(), "the menu covers all of {around:?}");
    for at in free {
        pick::has_selection_color(world, at, blue);
    }
}

/// The areas of an open menu and of the cue of the last click. The picture does not show the curves
/// there.
pub(in crate::steps::sketch) fn covered_areas(world: &BddWorld) -> Vec<[i16; 4]> {
    let nodes = world.query_widgets().expect("query widgets");
    let covers = nodes.iter().filter(|node| covers_curves(node));
    covers.filter_map(|node| node.bounds).collect()
}

/// True when one of `areas`, with its border, holds the pixel.
pub(in crate::steps::sketch) fn is_covered(areas: &[[i16; 4]], [x, y]: [i16; 2]) -> bool {
    let inside = |at: i16, from: i16, size: i16| {
        at >= from.saturating_sub(BORDER) && at <= from.saturating_add(size + BORDER)
    };
    let mut areas = areas.iter();
    areas.any(|[left, top, width, height]| inside(x, *left, *width) && inside(y, *top, *height))
}

/// The menu, and the cue of the last click, which gives a number to the item.
fn covers_curves(node: &A11yNode) -> bool {
    let number = node.name.split_once(". ").map(|(number, _)| number);
    let is_cue = number.is_some_and(|number| number.parse::<u8>().is_ok());
    node.role.starts_with("menu") || is_cue || node.name == "Show candidates"
}

pub(super) fn center_is_blue(world: &mut BddWorld, blue: bool) {
    let at = ellipse_draw::center(world);
    pick::has_selection_color(world, at, blue);
}

/// The line from the center to one end of the major axis is visible in the color of the selection.
pub(super) fn indicator_is_shown(world: &mut BddWorld, shown: bool) {
    let at = on_axis(world, ON_INDICATOR);
    pick::has_selection_color(world, at, shown);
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

#[cfg(test)]
mod tests {
    use super::{BORDER, is_covered};

    #[test]
    fn a_menu_covers_its_area_and_its_border() {
        let areas = [[100, 50, 80, 40]];
        assert!(is_covered(&areas, [100 - BORDER, 50]) && is_covered(&areas, [150, 70]));
        assert!(!is_covered(&areas, [100 - BORDER - 1, 50]) && !is_covered(&areas, [150, 200]));
    }
}
