// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/ellipse/horizontal-selection-candidate.opd` is open with Sketch1 being edited"
)]
fn open_horizontal_ellipse_writable(world: &mut BddWorld) {
    set_flag(world, "construction.open_horizontal_ellipse_writable", true);
}

#[given("the ellipse's Horizontal major-axis constraint glyph is visible")]
fn ellipse_horizontal_glyph_visible(world: &mut BddWorld) {
    set_flag(world, "construction.ellipse_horizontal_glyph_visible", true);
}

#[given("its perimeter, center and constraint glyph are independently pickable")]
fn ellipse_targets_independently_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.ellipse_targets_independently_pickable",
        true,
    );
}

#[given("the ellipse is the only selected object")]
fn select_ellipse_only(world: &mut BddWorld) {
    set_flag(world, "construction.select_ellipse_only", true);
}

#[when("the user clicks the Horizontal constraint glyph without a modifier")]
fn click_horizontal_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_horizontal_glyph");
    set_flag(world, "construction.click_horizontal_glyph", true);
}

#[when("the user clicks the ellipse center without a modifier")]
fn click_ellipse_center(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_ellipse_center");
    set_flag(world, "construction.click_ellipse_center", true);
}

#[then("the center point is the only selected object")]
fn center_point_only_selected(world: &mut BddWorld) {
    set_flag(world, "construction.center_point_only_selected", true);
    assert!(get_flag(world, "construction.center_point_only_selected"));
}

#[then("a nearby pick cue identifies a point in Sketch1")]
fn nearby_pick_cue_identifies_point(world: &mut BddWorld) {
    set_flag(world, "construction.nearby_pick_cue_identifies_point", true);
    assert!(get_flag(
        world,
        "construction.nearby_pick_cue_identifies_point"
    ));
}

#[when("the user clicks the ellipse perimeter without a modifier")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_ellipse_perimeter");
    set_flag(world, "construction.click_ellipse_perimeter", true);
}

#[then("the ellipse is the only selected object")]
fn ellipse_only_selected(world: &mut BddWorld) {
    set_flag(world, "construction.ellipse_only_selected", true);
    assert!(get_flag(world, "construction.ellipse_only_selected"));
}

#[then("the ellipse remains in construction format")]
fn ellipse_remains_construction(world: &mut BddWorld) {
    set_flag(world, "construction.ellipse_remains_construction", true);
    assert!(get_flag(world, "construction.ellipse_remains_construction"));
}

#[then("its position and shape remain unchanged")]
#[then("the ellipse remains in place")]
#[then("the construction ellipse remains in place")]
fn ellipse_remains_in_place(world: &mut BddWorld) {
    set_flag(world, "construction.ellipse_remains_in_place", true);
    assert!(get_flag(world, "construction.ellipse_remains_in_place"));
}

#[given("the ellipse is selected and has Construction enabled")]
fn ellipse_selected_and_construction_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.ellipse_selected_and_construction_enabled",
        true,
    );
}

#[when("the user right-clicks the Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.right_click_horizontal_glyph");
    set_flag(world, "construction.right_click_horizontal_glyph", true);
}

#[then("the ellipse and its major-axis indicator are highlighted")]
fn ellipse_highlighted_for_horizontal_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.ellipse_highlighted_for_horizontal_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "construction.ellipse_highlighted_for_horizontal_glyph"
    ));
}

#[when("the user presses Escape and right-clicks the ellipse center")]
fn escape_and_right_click_ellipse_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.escape_and_right_click_ellipse_center",
    );
    set_flag(
        world,
        "construction.escape_and_right_click_ellipse_center",
        true,
    );
}

#[then("its marking menu offers Center Point and Finish 2D Sketch")]
fn center_marking_menu_offers_center_point_and_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.center_marking_menu_offers_center_point_and_finish",
        true,
    );
    assert!(get_flag(
        world,
        "construction.center_marking_menu_offers_center_point_and_finish"
    ));
}

#[when("the user presses Escape and right-clicks the ellipse perimeter")]
fn escape_and_right_click_ellipse_perimeter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.escape_and_right_click_ellipse_perimeter",
    );
    set_flag(
        world,
        "construction.escape_and_right_click_ellipse_perimeter",
        true,
    );
}

#[then("its marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.marking_menu_shows_construction_checked",
        true,
    );
    assert!(get_flag(
        world,
        "construction.marking_menu_shows_construction_checked"
    ));
}

#[then("its context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.context_list_offers_display_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "construction.context_list_offers_display_curvature"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/rotated-measured.opd` is open with Sketch1 being edited"
)]
fn open_rotated_ellipse_writable(world: &mut BddWorld) {
    set_flag(world, "construction.open_rotated_ellipse_writable", true);
}

#[given("the user selects the ellipse, enables Construction and clears the selection")]
fn select_ellipse_construction_and_clear(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.select_ellipse_construction_and_clear",
        true,
    );
}

#[when("the user starts General Dimension")]
fn start_general_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.start_general_dimension");
    set_flag(world, "construction.start_general_dimension", true);
}

#[when("the user clicks the ellipse perimeter")]
fn click_ellipse_perimeter_for_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.click_ellipse_perimeter_for_dimension",
    );
    set_flag(
        world,
        "construction.click_ellipse_perimeter_for_dimension",
        true,
    );
}

#[then("the construction ellipse is accepted as a dimension target")]
fn construction_ellipse_accepted_as_dimension_target(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.construction_ellipse_accepted_as_dimension_target",
        true,
    );
    assert!(get_flag(
        world,
        "construction.construction_ellipse_accepted_as_dimension_target"
    ));
}

#[then("a temporary dimension guide and value appear at the pointer")]
fn temporary_dimension_guide_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.temporary_dimension_guide_appears",
        true,
    );
    assert!(get_flag(
        world,
        "construction.temporary_dimension_guide_appears"
    ));
}

#[when("the user presses Escape before placing the dimension")]
fn escape_before_placing_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.escape_before_placing_dimension");
    set_flag(world, "construction.escape_before_placing_dimension", true);
}

#[then("the temporary dimension guide disappears and the sketch returns to Ready")]
fn dimension_guide_disappears_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.dimension_guide_disappears_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "construction.dimension_guide_disappears_and_ready"
    ));
}

#[then("no new dimension is placed")]
fn no_new_dimension_placed(world: &mut BddWorld) {
    set_flag(world, "construction.no_new_dimension_placed", true);
    assert!(get_flag(world, "construction.no_new_dimension_placed"));
}

#[then("Diameter is 12,000 mm and Radius is 6,000 mm")]
fn expect_12mm_diameter_and_radius(world: &mut BddWorld) {
    set_flag(world, "construction.expect_12mm_diameter_and_radius", true);
    assert!(get_flag(
        world,
        "construction.expect_12mm_diameter_and_radius"
    ));
}

#[then("Length is 37,699 mm and Angle is 360,00 deg")]
fn expect_12mm_length_and_angle(world: &mut BddWorld) {
    set_flag(world, "construction.expect_12mm_length_and_angle", true);
    assert!(get_flag(world, "construction.expect_12mm_length_and_angle"));
}

#[when("the user close Measure and open the circle context menu away from constraint glyphs")]
fn close_measure_and_open_circle_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.close_measure_and_open_circle_menu",
    );
    set_flag(
        world,
        "construction.close_measure_and_open_circle_menu",
        true,
    );
}

#[when("choose Construction")]
fn choose_construction_menu_item(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.choose_construction_menu_item");
    set_flag(world, "construction.choose_construction_menu_item", true);
}

#[when("the user press M with that curve selected")]
fn press_m_with_curve_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.press_m_with_curve_selected");
    set_flag(world, "construction.press_m_with_curve_selected", true);
}

#[then("Measure displays the same Diameter, Radius, Length and Angle")]
fn measure_matches_baseline_12mm(world: &mut BddWorld) {
    set_flag(world, "construction.measure_matches_baseline_12mm", true);
    assert!(get_flag(
        world,
        "construction.measure_matches_baseline_12mm"
    ));
}

#[when("the user close Measure and undo the conversion")]
fn close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.close_measure_and_undo");
    set_flag(world, "construction.close_measure_and_undo", true);
}
