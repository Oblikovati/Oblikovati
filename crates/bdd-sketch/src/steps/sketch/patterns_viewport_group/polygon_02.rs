// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 2) (#4306).

use super::{ops, polygon_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::{assertions, panel_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the polygon shrinks and the annotation becomes 2")]
fn then_polygon_shrinks_2(world: &mut BddWorld) {
    annotation::shown(world, &["2"]);
    trace::is_reverted(world);
}

#[then("the dimension remains")]
fn then_dimension_remains(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the enlarged polygon and annotation 3 return")]
fn then_enlarged_3_returns(world: &mut BddWorld) {
    annotation::shown(world, &["3"]);
    trace::came_back(world);
}

#[then("the owned dialog identifies the selected dimension as d28")]
fn then_dim_props_d28(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("its value is displayed disabled as 3.000 millimeters")]
fn then_dim_props_value_3_000(world: &mut BddWorld) {
    expect::panel_open(world, &["Dimension Properties"], true);
    expect::text_shown(world, &["3.000"]);
    expect::field_enabled(world, "Value", false);
}

#[then("precision is shown as 0.123 and tolerance type is Default")]
fn then_dim_props_precision_default(world: &mut BddWorld) {
    expect::text_shown(world, &["0.123", "Default"]);
}

#[then("the upper and lower tolerance value fields are disabled")]
fn then_dim_props_tol_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Upper", false);
    expect::field_enabled(world, "Lower", false);
}

#[then("Edit Dimension identifies d1 and displays selected value 4 millimeters")]
fn then_edit_d1_4mm(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d1", "4 mm");
}

#[then("the edit box closes and the geometry-selection prompt returns")]
fn then_edit_closes_geometry_prompt(world: &mut BddWorld) {
    round_tool::asks_for_geometry(world);
}

#[then("Edit Dimension d37 opens with the existing value selected")]
fn then_edit_d37_initial(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d37", "1.1680523 mm");
}

#[then("the profile visibly becomes smaller and the annotation reads 1")]
fn then_d37_smaller_1(world: &mut BddWorld) {
    annotation::shown(world, &["1"]);
    annotation::shape_changed(world);
}

#[then("the editor identifies d37 with selected value 1 mm")]
fn then_editor_d37_1mm(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d37", "1 mm");
}

#[then("its field shows 2 without a geometry change")]
fn then_field_shows_2_no_change(world: &mut BddWorld) {
    panel_checks::number_is(world, "Value", 2.0);
    trace::is_unchanged(world);
}

#[then("the pending replacement is discarded and the annotation remains 1")]
fn then_pending_discarded_1(world: &mut BddWorld) {
    annotation::shown(world, &["1"]);
    trace::is_unchanged(world);
}

#[then("Ready returns with the smaller polygon")]
fn then_ready_smaller_polygon(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the larger profile returns with annotation 1.168")]
fn then_larger_profile_1_168(world: &mut BddWorld) {
    annotation::shown(world, &["1.168"]);
    trace::is_reverted(world);
}

#[then("the smaller profile returns with annotation 1")]
fn then_smaller_profile_1(world: &mut BddWorld) {
    annotation::shown(world, &["1"]);
    trace::came_back(world);
}

#[given("polygon dimension d36 and neighboring dimensions d28 and d1 are visible")]
fn given_crowded_dims_visible(world: &mut BddWorld) {
    annotation::shown(world, &["3", "4"]);
    expect::sketch_has(world, "line", 6);
}

#[given("the application window is 1700 by 1012 pixels")]
fn given_window_1700_1012(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates polygons with side counts 5, 3, 4, 6 and 120 in that order, then reopens Polygon and enters 6"
)]
fn given_recent_side_counts_history(world: &mut BddWorld) {
    polygon_tool::show_clear_places(world);
    polygon_tool::open(world);
    for sides in ["5", "3", "4", "6", "120"] {
        polygon_tool::set_sides(world, sides);
        polygon_tool::place(world);
        expect::status(world, &["center"]);
    }
    round_tool::leave(world);
    polygon_tool::open(world);
    polygon_tool::set_sides(world, "6");
}

#[given("Polygon is open with six sides in the recorded fixture")]
#[given("its session history contains the recorded recent side counts")]
fn given_polygon_open_with_history(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    panel_checks::number_is(world, "Sides", 6.0);
}

#[when("the user open the side-count arrow")]
fn when_open_sides_arrow(world: &mut BddWorld) {
    ops::click_ui(world, "Sides menu");
}

#[when("the user choose Parameters from the side-count expression menu")]
fn when_choose_parameters_from_menu(world: &mut BddWorld) {
    ops::click_ui(world, "Sides menu");
    annotation::choose_row(world, "Parameters");
}

#[when("the user focus Keyword and enter d then 3 then 6")]
fn when_filter_parameters_d36(world: &mut BddWorld) {
    ops::click_ui(world, "Keyword");
    ops::type_value(world, "d36");
}
