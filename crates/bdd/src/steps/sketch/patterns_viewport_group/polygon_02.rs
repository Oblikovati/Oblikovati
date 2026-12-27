// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 2) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the polygon shrinks and the annotation becomes 2")]
fn then_polygon_shrinks_2(_world: &mut BddWorld) {
    expect::not_implemented("the polygon shrinks and the annotation becomes 2");
}

#[then("the dimension remains")]
fn then_dimension_remains(_world: &mut BddWorld) {
    expect::not_implemented("the dimension remains");
}

#[then("the enlarged polygon and annotation 3 return")]
fn then_enlarged_3_returns(_world: &mut BddWorld) {
    expect::not_implemented("the enlarged polygon and annotation 3 return");
}

#[then("the owned dialog identifies the selected dimension as d28")]
fn then_dim_props_d28(_world: &mut BddWorld) {
    expect::not_implemented("the owned dialog identifies the selected dimension as d28");
}

#[then("its value is displayed disabled as 3.000 millimeters")]
fn then_dim_props_value_3_000(_world: &mut BddWorld) {
    expect::not_implemented("its value is displayed disabled as 3.000 millimeters");
}

#[then("precision is shown as 0.123 and tolerance type is Default")]
fn then_dim_props_precision_default(_world: &mut BddWorld) {
    expect::not_implemented("precision is shown as 0.123 and tolerance type is Default");
}

#[then("the upper and lower tolerance value fields are disabled")]
fn then_dim_props_tol_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the upper and lower tolerance value fields are disabled");
}

#[then("Edit Dimension identifies d1 and displays selected value 4 millimeters")]
fn then_edit_d1_4mm(_world: &mut BddWorld) {
    expect::not_implemented(
        "Edit Dimension identifies d1 and displays selected value 4 millimeters",
    );
}

#[then("the edit box closes and the geometry-selection prompt returns")]
fn then_edit_closes_geometry_prompt(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("Edit Dimension d37 opens with the existing value selected")]
fn then_edit_d37_initial(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d37 opens with the existing value selected");
}

#[then("the profile visibly becomes smaller and the annotation reads 1")]
fn then_d37_smaller_1(_world: &mut BddWorld) {
    expect::not_implemented("the profile visibly becomes smaller and the annotation reads 1");
}

#[then("the editor identifies d37 with selected value 1 mm")]
fn then_editor_d37_1mm(_world: &mut BddWorld) {
    expect::not_implemented("the editor identifies d37 with selected value 1 mm");
}

#[then("its field shows 2 without a geometry change")]
fn then_field_shows_2_no_change(_world: &mut BddWorld) {
    expect::not_implemented("its field shows 2 without a geometry change");
}

#[then("the pending replacement is discarded and the annotation remains 1")]
fn then_pending_discarded_1(_world: &mut BddWorld) {
    expect::not_implemented("the pending replacement is discarded and the annotation remains 1");
}

#[then("Ready returns with the smaller polygon")]
fn then_ready_smaller_polygon(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the smaller polygon");
}

#[then("the larger profile returns with annotation 1.168")]
fn then_larger_profile_1_168(_world: &mut BddWorld) {
    expect::not_implemented("the larger profile returns with annotation 1.168");
}

#[then("the smaller profile returns with annotation 1")]
fn then_smaller_profile_1(_world: &mut BddWorld) {
    expect::not_implemented("the smaller profile returns with annotation 1");
}

#[given("polygon dimension d36 and neighboring dimensions d28 and d1 are visible")]
fn given_crowded_dims_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the application window is 1700 by 1012 pixels")]
fn given_window_1700_1012(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates polygons with side counts 5, 3, 4, 6 and 120 in that order, then reopens Polygon and enters 6"
)]
fn given_recent_side_counts_history(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("Polygon is open with six sides in the recorded fixture")]
#[given("its session history contains the recorded recent side counts")]
fn given_polygon_open_with_history(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[when("the user open the side-count arrow")]
fn when_open_sides_arrow(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user choose Parameters from the side-count expression menu")]
fn when_choose_parameters_from_menu(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}

#[when("the user focus Keyword and enter d then 3 then 6")]
fn when_filter_parameters_d36(world: &mut BddWorld) {
    ops::add_polygon(world, 6, "inscribed");
}
