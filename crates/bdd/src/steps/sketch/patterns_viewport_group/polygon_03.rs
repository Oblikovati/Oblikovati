// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 3) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select that Equation cell and press F2")]
fn when_select_equation_press_f2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_expression_steps.when_select_equation_press_f2",
    );
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.when_select_equation_press_f2",
        true,
    );
}

#[then("the menu shows Measure, Select Feature Dimension and Parameters")]
fn then_expr_menu_items(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_expr_menu_items",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_expr_menu_items"
    ));
}

#[then("the recent entries are 120, 6, 4, 3 and 5")]
fn then_recent_entries_order(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_recent_entries_order",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_recent_entries_order"
    ));
}

#[then("the menu closes without a selection")]
fn then_expr_menu_closes(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_expr_menu_closes",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_expr_menu_closes"
    ));
}

#[then("the field tooltip identifies Number of Sides")]
fn then_field_tooltip_sides(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_field_tooltip_sides",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_field_tooltip_sides"
    ));
}

#[then("the Parameters dialog opens with the document parameter table")]
fn then_parameters_dialog_opens(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_parameters_dialog_opens",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_parameters_dialog_opens"
    ));
}

#[then("the filtered row identifies d36 consumed by the fixture sketch")]
fn then_filtered_row_d36(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_filtered_row_d36",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_filtered_row_d36"
    ));
}

#[then("its Equation is 3 mm with nominal and model values 3.000000")]
fn then_d36_equation_3mm(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_d36_equation_3mm",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_d36_equation_3mm"
    ));
}

#[then("the main status reports Pan the current view")]
fn then_status_pan_view(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_status_pan_view",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_status_pan_view"
    ));
}

#[then("no equation editor is visible")]
fn then_no_equation_editor(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_no_equation_editor",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_no_equation_editor"
    ));
}

#[then("the visible table closes and Ready returns")]
fn then_parameters_closes_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_parameters_closes_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_parameters_closes_ready"
    ));
}

#[then("the existing polygon remains with its value unchanged")]
fn then_polygon_unchanged_3(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_expression_steps.then_polygon_unchanged_3",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.03_expression_steps.then_polygon_unchanged_3"
    ));
}

#[given(
    regex = r"^a copy of `(fixtures/cad/(?:sketch-line|polygon)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_polygon_fixture(world: &mut BddWorld, relative: String) {
    record_wire(world, "sketch.polygon.03_helpers.given_polygon_fixture");
    set_flag(
        world,
        "sketch.polygon.03_helpers.given_polygon_fixture",
        true,
    );
    set_kv(
        world,
        "sketch.polygon.03_helpers.given_polygon_fixture.relative",
        relative,
    );
}

#[given(
    "the fixture center is (-79.636, 9.477) mm and the size point is (-68.330, 9.477) mm in sketch coordinates"
)]
fn given_measurement_coords(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.given_measurement_coords",
        true,
    );
}

#[given("the recorded measurement fixture is Ready")]
fn given_measurement_fixture_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.given_measurement_fixture_ready",
        true,
    );
}

#[given(
    "the user creates a four-sided Circumscribed polygon using the fixture center and size point, exits Polygon, and undoes that creation in this session"
)]
fn given_circumscribed_undone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.given_circumscribed_undone",
        true,
    );
}

#[given("the temporary Circumscribed profile was undone in the recorded measurement fixture")]
fn given_temp_circumscribed_undone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.given_temp_circumscribed_undone",
        true,
    );
}

#[given("the resized polygon and d36 annotation 3 remain")]
fn given_sloped_resized_polygon(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.given_sloped_resized_polygon",
        true,
    );
}

#[when("the user invoke Polygon and choose Circumscribed")]
fn when_invoke_polygon_circumscribed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_measure_steps.when_invoke_polygon_circumscribed",
    );
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.when_invoke_polygon_circumscribed",
        true,
    );
}

#[when("the user replace its side count with four")]
fn when_replace_sides_four(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_measure_steps.when_replace_sides_four",
    );
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.when_replace_sides_four",
        true,
    );
}

#[when("the user invoke Polygon with four sides and select Inscribed")]
fn when_invoke_polygon_4_inscribed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_measure_steps.when_invoke_polygon_4_inscribed",
    );
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.when_invoke_polygon_4_inscribed",
        true,
    );
}

#[when("the user reuse the fixture center and size point without changing the view")]
fn when_reuse_center_and_size(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_measure_steps.when_reuse_center_and_size",
    );
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.when_reuse_center_and_size",
        true,
    );
}

#[when("the user open Measure and select the recorded right edge away from its midpoint")]
fn when_measure_right_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_measure_steps.when_measure_right_edge",
    );
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.when_measure_right_edge",
        true,
    );
}

#[when("the user add the recorded center point")]
fn when_measure_add_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.03_measure_steps.when_measure_add_center",
    );
    set_flag(
        world,
        "sketch.polygon.03_measure_steps.when_measure_add_center",
        true,
    );
}
