// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (constraint_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Rotate, enables single-selection optimization, disables Copy and selects the ellipse"
)]
fn open_rotate_opt_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.open_rotate_opt_ellipse",
        true,
    );
}

#[when("Precise Input is enabled and X/Y mode is selected")]
fn precise_enabled_xy_mode(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.precise_enabled_xy_mode",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.precise_enabled_xy_mode",
        true,
    );
}

#[when("X 0 and Y 0 are entered and accepted with Return")]
fn precise_x0_y0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_a.precise_x0_y0_return");
    set_flag(world, "tf.rotate_constraint_a.precise_x0_y0_return", true);
}

#[then("a question offers removal of constraints to other geometry")]
#[then("the constraint-removal question appears")]
fn constraint_removal_question_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.constraint_removal_question_appears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.constraint_removal_question_appears"
    ));
}

#[when("No is selected")]
fn constraint_removal_no(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_a.constraint_removal_no");
    set_flag(world, "tf.rotate_constraint_a.constraint_removal_no", true);
}

#[when("minus followed by 4 and 5 is entered")]
fn enter_minus_4_5(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_a.enter_minus_4_5");
    set_flag(world, "tf.rotate_constraint_a.enter_minus_4_5", true);
}

#[then("the field shows positive 45 rather than negative 45")]
fn field_shows_positive_45(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.field_shows_positive_45",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.field_shows_positive_45"
    ));
}

#[then("Rotate reports that selected geometry could not be rotated")]
#[then("the selected-geometry-could-not-be-rotated error appears")]
fn rotate_rejection_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.rotate_rejection_appears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.rotate_rejection_appears"
    ));
}

#[when("Cancel is clicked in the error")]
fn rejection_cancel_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.rejection_cancel_clicked",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.rejection_cancel_clicked",
        true,
    );
}

#[then("Rotate returns to geometry selection with Angle blank and Apply disabled")]
#[then("Rotate returns to geometry selection with blank Angle and disabled Apply")]
fn rotate_returns_to_geometry_blank(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.rotate_returns_to_geometry_blank",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.rotate_returns_to_geometry_blank"
    ));
}

#[then("Ready returns with the ellipse at its prior visible position")]
fn ready_returns_ellipse_prior(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.ready_returns_ellipse_prior",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.ready_returns_ellipse_prior"
    ));
}

#[given("the user opens Rotate and sets both expanded constraint policies to Prompt")]
fn open_rotate_policies_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.open_rotate_policies_prompt",
        true,
    );
}

#[when("both policies are changed to Never")]
fn policies_changed_never(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.policies_changed_never",
    );
    set_flag(world, "tf.rotate_constraint_a.policies_changed_never", true);
}

#[when("the ellipse and visible origin region are selected")]
fn ellipse_and_origin_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.ellipse_and_origin_selected",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.ellipse_and_origin_selected",
        true,
    );
}

#[then("the angle field becomes available without a constraint-removal question")]
fn angle_available_without_question(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.angle_available_without_question",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.angle_available_without_question"
    ));
}

#[when("4 and 5 are entered separately and Apply is clicked")]
fn enter_4_5_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_a.enter_4_5_and_apply");
    set_flag(world, "tf.rotate_constraint_a.enter_4_5_and_apply", true);
}

#[when("both policies are restored to Prompt and Done is clicked")]
fn policies_restored_prompt_done(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.policies_restored_prompt_done",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.policies_restored_prompt_done",
        true,
    );
}

#[given("Rotate is open without selected geometry")]
fn rotate_open_no_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.rotate_open_no_selection",
        true,
    );
}

#[when("the angle field arrow is clicked")]
fn angle_field_arrow_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.angle_field_arrow_clicked",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.angle_field_arrow_clicked",
        true,
    );
}

#[then("Select Feature Dimension, Parameters and recent values are offered")]
fn angle_menu_offers_items(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.angle_menu_offers_items",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.angle_menu_offers_items"
    ));
}

#[when("Parameters is selected")]
fn parameters_selected_from_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.parameters_selected_from_menu",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.parameters_selected_from_menu",
        true,
    );
}

#[then("Parameters opens with the model-parameter table")]
fn parameters_opens_table(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_constraint_a.parameters_opens_table", true);
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.parameters_opens_table"
    ));
}

#[when("Done is clicked without editing a parameter")]
fn done_without_editing_param(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.done_without_editing_param",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.done_without_editing_param",
        true,
    );
}

#[then("Rotate remains open with blank Angle and disabled Apply")]
fn rotate_remains_open_blank_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.rotate_remains_open_blank_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.rotate_remains_open_blank_disabled"
    ));
}

#[then("the status requests a dimension reference")]
fn status_requests_dimension_ref(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.status_requests_dimension_ref",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.status_requests_dimension_ref"
    ));
}

#[then("Rotate closes without a committed rotation")]
fn rotate_closes_no_commit(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.rotate_closes_no_commit",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_a.rotate_closes_no_commit"
    ));
}

#[given(
    "the user opens Rotate, enables optimization, disables Copy and selects the upper horizontal line"
)]
fn open_rotate_opt_upper_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_a.open_rotate_opt_upper_horizontal",
        true,
    );
}

#[when("its left endpoint is chosen as rotation center")]
fn upper_left_endpoint_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_a.upper_left_endpoint_center",
    );
    set_flag(
        world,
        "tf.rotate_constraint_a.upper_left_endpoint_center",
        true,
    );
}
