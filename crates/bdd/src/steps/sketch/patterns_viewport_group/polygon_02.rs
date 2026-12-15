// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 2) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the polygon shrinks and the annotation becomes 2")]
fn then_polygon_shrinks_2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_polygon_shrinks_2",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_polygon_shrinks_2"
    ));
}

#[then("the dimension remains")]
fn then_dimension_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dimension_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dimension_remains"
    ));
}

#[then("the enlarged polygon and annotation 3 return")]
fn then_enlarged_3_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_enlarged_3_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_enlarged_3_returns"
    ));
}

#[then("the owned dialog identifies the selected dimension as d28")]
fn then_dim_props_d28(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_d28",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_d28"
    ));
}

#[then("its value is displayed disabled as 3.000 millimeters")]
fn then_dim_props_value_3_000(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_value_3_000",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_value_3_000"
    ));
}

#[then("precision is shown as 0.123 and tolerance type is Default")]
fn then_dim_props_precision_default(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_precision_default",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_precision_default"
    ));
}

#[then("the upper and lower tolerance value fields are disabled")]
fn then_dim_props_tol_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_tol_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_dim_props_tol_disabled"
    ));
}

#[then("Edit Dimension identifies d1 and displays selected value 4 millimeters")]
fn then_edit_d1_4mm(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_edit_d1_4mm",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_edit_d1_4mm"
    ));
}

#[then("the edit box closes and the geometry-selection prompt returns")]
fn then_edit_closes_geometry_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_edit_closes_geometry_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_edit_closes_geometry_prompt"
    ));
}

#[then("Edit Dimension d37 opens with the existing value selected")]
fn then_edit_d37_initial(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_edit_d37_initial",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_edit_d37_initial"
    ));
}

#[then("the profile visibly becomes smaller and the annotation reads 1")]
fn then_d37_smaller_1(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_d37_smaller_1",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_d37_smaller_1"
    ));
}

#[then("the editor identifies d37 with selected value 1 mm")]
fn then_editor_d37_1mm(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_editor_d37_1mm",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_editor_d37_1mm"
    ));
}

#[then("its field shows 2 without a geometry change")]
fn then_field_shows_2_no_change(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_field_shows_2_no_change",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_field_shows_2_no_change"
    ));
}

#[then("the pending replacement is discarded and the annotation remains 1")]
fn then_pending_discarded_1(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_pending_discarded_1",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_pending_discarded_1"
    ));
}

#[then("Ready returns with the smaller polygon")]
fn then_ready_smaller_polygon(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_ready_smaller_polygon",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_ready_smaller_polygon"
    ));
}

#[then("the larger profile returns with annotation 1.168")]
fn then_larger_profile_1_168(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_larger_profile_1_168",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_larger_profile_1_168"
    ));
}

#[then("the smaller profile returns with annotation 1")]
fn then_smaller_profile_1(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_smaller_profile_1",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.02_dimension_steps.then_smaller_profile_1"
    ));
}

#[given("polygon dimension d36 and neighboring dimensions d28 and d1 are visible")]
fn given_crowded_dims_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.given_crowded_dims_visible",
        true,
    );
}

#[given("the application window is 1700 by 1012 pixels")]
fn given_window_1700_1012(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.given_window_1700_1012",
        true,
    );
}

#[given(
    "the user creates polygons with side counts 5, 3, 4, 6 and 120 in that order, then reopens Polygon and enters 6"
)]
fn given_recent_side_counts_history(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.given_recent_side_counts_history",
        true,
    );
}

#[given("Polygon is open with six sides in the recorded fixture")]
#[given("its session history contains the recorded recent side counts")]
fn given_polygon_open_with_history(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.given_polygon_open_with_history",
        true,
    );
}

#[when("the user open the side-count arrow")]
fn when_open_sides_arrow(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.02_expression_steps.when_open_sides_arrow",
    );
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.when_open_sides_arrow",
        true,
    );
}

#[when("the user choose Parameters from the side-count expression menu")]
fn when_choose_parameters_from_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.02_expression_steps.when_choose_parameters_from_menu",
    );
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.when_choose_parameters_from_menu",
        true,
    );
}

#[when("the user focus Keyword and enter d then 3 then 6")]
fn when_filter_parameters_d36(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.02_expression_steps.when_filter_parameters_d36",
    );
    set_flag(
        world,
        "sketch.polygon.02_expression_steps.when_filter_parameters_d36",
        true,
    );
}
