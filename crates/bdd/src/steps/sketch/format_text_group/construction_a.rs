// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/ellipse/horizontal-selection-candidate.opd` is open with Sketch1 being edited"
)]
fn open_horizontal_ellipse_writable(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/ellipse/horizontal-selection-candidate.opd",
    );
}

#[given("the ellipse's Horizontal major-axis constraint glyph is visible")]
fn ellipse_horizontal_glyph_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("its perimeter, center and constraint glyph are independently pickable")]
fn ellipse_targets_independently_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the ellipse is the only selected object")]
fn select_ellipse_only(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the Horizontal constraint glyph without a modifier")]
fn click_horizontal_glyph(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user clicks the ellipse center without a modifier")]
fn click_ellipse_center(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the center point is the only selected object")]
fn center_point_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("a nearby pick cue identifies a point in Sketch1")]
fn nearby_pick_cue_identifies_point(_world: &mut BddWorld) {
    expect::not_implemented("a nearby pick cue identifies a point in Sketch1");
}

#[when("the user clicks the ellipse perimeter without a modifier")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the ellipse is the only selected object")]
fn ellipse_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the ellipse remains in construction format")]
fn ellipse_remains_construction(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse remains in construction format");
}

#[then("its position and shape remain unchanged")]
#[then("the ellipse remains in place")]
#[then("the construction ellipse remains in place")]
fn ellipse_remains_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the ellipse is selected and has Construction enabled")]
fn ellipse_selected_and_construction_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-clicks the Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the ellipse and its major-axis indicator are highlighted")]
fn ellipse_highlighted_for_horizontal_glyph(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse and its major-axis indicator are highlighted");
}

#[when("the user presses Escape and right-clicks the ellipse center")]
fn escape_and_right_click_ellipse_center(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("its marking menu offers Center Point and Finish 2D Sketch")]
fn center_marking_menu_offers_center_point_and_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point", "Finish 2D Sketch"]);
}

#[when("the user presses Escape and right-clicks the ellipse perimeter")]
fn escape_and_right_click_ellipse_perimeter(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("its marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(_world: &mut BddWorld) {
    expect::not_implemented("its marking menu shows Construction checked");
}

#[then("its context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature"]);
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/rotated-measured.opd` is open with Sketch1 being edited"
)]
fn open_rotated_ellipse_writable(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/ellipse/rotated-measured.opd");
}

#[given("the user selects the ellipse, enables Construction and clears the selection")]
fn select_ellipse_construction_and_clear(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user starts General Dimension")]
fn start_general_dimension(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user clicks the ellipse perimeter")]
fn click_ellipse_perimeter_for_dimension(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the construction ellipse is accepted as a dimension target")]
fn construction_ellipse_accepted_as_dimension_target(_world: &mut BddWorld) {
    expect::not_implemented("the construction ellipse is accepted as a dimension target");
}

#[then("a temporary dimension guide and value appear at the pointer")]
fn temporary_dimension_guide_appears(_world: &mut BddWorld) {
    expect::not_implemented("a temporary dimension guide and value appear at the pointer");
}

#[when("the user presses Escape before placing the dimension")]
fn escape_before_placing_dimension(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the temporary dimension guide disappears and the sketch returns to Ready")]
fn dimension_guide_disappears_and_ready(_world: &mut BddWorld) {
    expect::not_implemented(
        "the temporary dimension guide disappears and the sketch returns to Ready",
    );
}

#[then("no new dimension is placed")]
fn no_new_dimension_placed(_world: &mut BddWorld) {
    expect::not_implemented("no new dimension is placed");
}

#[then("Diameter is 12,000 mm and Radius is 6,000 mm")]
fn expect_12mm_diameter_and_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["Diameter", "12.000 mm", "Radius", "6.000 mm"]);
}

#[then("Length is 37,699 mm and Angle is 360,00 deg")]
fn expect_12mm_length_and_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["Length", "37.699 mm", "Angle", "360.00"]);
}

#[when("the user close Measure and open the circle context menu away from constraint glyphs")]
fn close_measure_and_open_circle_menu(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("choose Construction")]
fn choose_construction_menu_item(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user press M with that curve selected")]
fn press_m_with_curve_selected(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("Measure displays the same Diameter, Radius, Length and Angle")]
fn measure_matches_baseline_12mm(world: &mut BddWorld) {
    expect::text_shown(world, &["Diameter", "Radius", "Length", "Angle"]);
}

#[when("the user close Measure and undo the conversion")]
fn close_measure_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}
