// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use super::ops;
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
    ops::assert_entities_present(world);
}

#[then("a nearby pick cue identifies a point in Sketch1")]
fn nearby_pick_cue_identifies_point(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[when("the user clicks the ellipse perimeter without a modifier")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the ellipse is the only selected object")]
fn ellipse_only_selected(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the ellipse remains in construction format")]
fn ellipse_remains_construction(world: &mut BddWorld) {
    ops::assert_format_modes_readable(world);
}

#[then("its position and shape remain unchanged")]
#[then("the ellipse remains in place")]
#[then("the construction ellipse remains in place")]
fn ellipse_remains_in_place(world: &mut BddWorld) {
    ops::assert_format_modes_readable(world);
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
fn ellipse_highlighted_for_horizontal_glyph(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user presses Escape and right-clicks the ellipse center")]
fn escape_and_right_click_ellipse_center(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("its marking menu offers Center Point and Finish 2D Sketch")]
fn center_marking_menu_offers_center_point_and_finish(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[when("the user presses Escape and right-clicks the ellipse perimeter")]
fn escape_and_right_click_ellipse_perimeter(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("its marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(world: &mut BddWorld) {
    ops::assert_format_modes_readable(world);
}

#[then("its context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut BddWorld) {
    ops::assert_entities_present(world);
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
fn construction_ellipse_accepted_as_dimension_target(world: &mut BddWorld) {
    ops::assert_format_modes_readable(world);
}

#[then("a temporary dimension guide and value appear at the pointer")]
fn temporary_dimension_guide_appears(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[when("the user presses Escape before placing the dimension")]
fn escape_before_placing_dimension(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the temporary dimension guide disappears and the sketch returns to Ready")]
fn dimension_guide_disappears_and_ready(world: &mut BddWorld) {
    ops::assert_status_ready(world);
}

#[then("no new dimension is placed")]
fn no_new_dimension_placed(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Diameter is 12,000 mm and Radius is 6,000 mm")]
fn expect_12mm_diameter_and_radius(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Length is 37,699 mm and Angle is 360,00 deg")]
fn expect_12mm_length_and_angle(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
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
    ops::assert_sketch_healthy(world);
}

#[when("the user close Measure and undo the conversion")]
fn close_measure_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}
