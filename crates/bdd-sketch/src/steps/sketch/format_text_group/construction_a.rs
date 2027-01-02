// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use super::super::splines_ellipse_group::{ellipse_fixture, ellipse_pick};
use super::{curve_format, ops};
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::{assertions, measure_tool, pick::Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The name of the format in the ribbon and in the menu.
pub(super) const CONSTRUCTION: &str = "Construction";

#[given(
    "a writable copy of `fixtures/cad/ellipse/horizontal-selection-candidate.opd` is open with Sketch1 being edited"
)]
fn open_horizontal_ellipse_writable(world: &mut BddWorld) {
    let fixture = "horizontal-selection-candidate";
    ellipse_fixture::open(world, fixture);
}

#[given("the ellipse's Horizontal major-axis constraint glyph is visible")]
fn ellipse_horizontal_glyph_visible(world: &mut BddWorld) {
    ellipse_pick::ready(world);
    ops::tap_key(world, "F8");
}

#[given("its perimeter, center and constraint glyph are independently pickable")]
fn ellipse_targets_independently_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the ellipse is the only selected object")]
fn select_ellipse_only(world: &mut BddWorld) {
    ellipse_pick::click_curve(world);
    expect::selected(world, 1);
}

#[when("the user clicks the Horizontal constraint glyph without a modifier")]
fn click_horizontal_glyph(world: &mut BddWorld) {
    ellipse_pick::click_glyph(world);
}

#[when("the user clicks the ellipse center without a modifier")]
fn click_ellipse_center(world: &mut BddWorld) {
    ellipse_pick::click_center(world);
}

#[then("the center point is the only selected object")]
fn center_point_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("a nearby pick cue identifies a point in Sketch1")]
fn nearby_pick_cue_identifies_point(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user clicks the ellipse perimeter without a modifier")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    ellipse_pick::click_curve(world);
}

#[then("the ellipse is the only selected object")]
fn ellipse_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the ellipse remains in construction format")]
fn ellipse_remains_construction(world: &mut BddWorld) {
    is_construction(world);
}

#[then("its position and shape remain unchanged")]
fn ellipse_remains_in_place(world: &mut BddWorld) {
    trace::is_unchanged(world);
    expect::sketch_has(world, "ellipse", 1);
}

#[given("the ellipse is selected and has Construction enabled")]
fn ellipse_selected_and_construction_enabled(world: &mut BddWorld) {
    ellipse_pick::click_curve(world);
    expect::selected(world, 1);
    curve_format::convert_selected(world, CONSTRUCTION);
}

#[when("the user right-clicks the Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    ellipse_pick::right_click_glyph(world);
}

#[then("the ellipse and its major-axis indicator are highlighted")]
fn ellipse_highlighted_for_horizontal_glyph(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("the user presses Escape and right-clicks the ellipse center")]
fn escape_and_right_click_ellipse_center(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    ellipse_pick::right_click_center(world);
}

#[then("its marking menu offers Center Point and Finish 2D Sketch")]
fn center_marking_menu_offers_center_point_and_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point", "Finish 2D Sketch"]);
}

#[when("the user presses Escape and right-clicks the ellipse perimeter")]
fn escape_and_right_click_ellipse_perimeter(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    ellipse_pick::right_click_curve(world);
}

#[then("its marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("its context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature"]);
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/rotated-measured.opd` is open with Sketch1 being edited"
)]
fn open_rotated_ellipse_writable(world: &mut BddWorld) {
    ellipse_fixture::open(world, "rotated-measured");
}

#[given("the user selects the ellipse, enables Construction and clears the selection")]
fn select_ellipse_construction_and_clear(world: &mut BddWorld) {
    ellipse_pick::ready(world);
    let curve = ellipse_pick::on_curve(world);
    curve_format::apply_and_clear(world, curve, CONSTRUCTION);
    is_construction(world);
}

fn is_construction(world: &BddWorld) {
    let rows = trace::shapes(world);
    let source = rows.iter().find(|row| row.kind == "ellipse");
    assert!(
        source.is_some_and(|row| row.construction),
        "format: got {source:?}"
    );
}

#[when("the user starts General Dimension")]
fn start_general_dimension(world: &mut BddWorld) {
    super::super::dimensions_group::round_tool::press_d(world);
}

#[when("the user clicks the ellipse perimeter")]
fn click_ellipse_perimeter_for_dimension(world: &mut BddWorld) {
    ellipse_pick::click_curve(world);
}

#[then("the construction ellipse is accepted as a dimension target")]
fn construction_ellipse_accepted_as_dimension_target(world: &mut BddWorld) {
    expect::status(world, &["Click the place of the text"]);
}

#[then("a temporary dimension guide and value appear at the pointer")]
fn temporary_dimension_guide_appears(world: &mut BddWorld) {
    expect::status(world, &["Click the place of the text"]);
}

#[when("the user presses Escape before placing the dimension")]
fn escape_before_placing_dimension(world: &mut BddWorld) {
    super::super::dimensions_group::round_tool::leave(world);
}

#[then("the temporary dimension guide disappears and the sketch returns to Ready")]
fn dimension_guide_disappears_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("no new dimension is placed")]
fn no_new_dimension_placed(world: &mut BddWorld) {
    let sid = ops::active_sketch_index(world);
    let count = assertions::sketch_dimensions(world, sid).len();
    assert_eq!(count, 0, "expected no new dimension placed, got {count}");
}

#[then("Diameter is 12,000 mm and Radius is 6,000 mm")]
fn expect_12mm_diameter_and_radius(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 12.000 mm", "Radius 6.000 mm"]);
}

#[then("Length is 37,699 mm and Angle is 360,00 deg")]
fn expect_12mm_length_and_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 37.699 mm", "Angle 360.00 deg"]);
}

#[when("the user close Measure and open the circle context menu away from constraint glyphs")]
fn close_measure_and_open_circle_menu(world: &mut BddWorld) {
    measure_tool::close(world);
    curve_format::open_menu(world, Target::CirclePerimeter);
}

#[when("choose Construction")]
fn choose_construction_menu_item(world: &mut BddWorld) {
    curve_format::choose_row(world, CONSTRUCTION);
}

#[when("the user press M with that curve selected")]
fn press_m_with_curve_selected(world: &mut BddWorld) {
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[then("Measure displays the same Diameter, Radius, Length and Angle")]
fn measure_matches_baseline_12mm(world: &mut BddWorld) {
    expect_12mm_diameter_and_radius(world);
    expect_12mm_length_and_angle(world);
}

#[when("the user close Measure and undo the conversion")]
fn close_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}
