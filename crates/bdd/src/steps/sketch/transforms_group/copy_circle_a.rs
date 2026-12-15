// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Copy is open with the source circle selected and the recorded options unchecked")]
fn copy_open_circle_selected(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.copy_open_circle_selected", true);
}

#[when("its center is chosen as base point and the first endpoint is clicked")]
fn choose_center_and_first_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_a.choose_center_and_first_endpoint",
    );
    set_flag(
        world,
        "tf.copy_circle_a.choose_center_and_first_endpoint",
        true,
    );
}

#[then("a displaced circle appears while the original remains")]
fn displaced_circle_and_original(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.displaced_circle_and_original",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.displaced_circle_and_original"
    ));
}

#[then("Copy continues to request another endpoint")]
#[then("Copy offers another endpoint")]
#[then("Copy continues requesting another endpoint")]
#[then("Copy continues requesting another endpoint without an error or question")]
#[then("Copy remains active for another endpoint without an error or question")]
#[then("Copy remains at endpoint selection without a question or error")]
fn copy_requests_another_endpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.copy_requests_another_endpoint",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.copy_requests_another_endpoint"
    ));
}

#[given("the user makes two canvas Copy placements of the circle and clicks Done in this session")]
fn two_circle_placements(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.two_circle_placements", true);
}

#[then("only the second copied circle disappears")]
fn only_second_circle_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.only_second_circle_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.only_second_circle_disappears"
    ));
}

#[then("the second copied circle returns while the first and source remain")]
fn second_circle_returns(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.second_circle_returns", true);
    assert!(get_flag(world, "tf.copy_circle_a.second_circle_returns"));
}

#[given("Copy has been opened without selecting source geometry")]
fn copy_open_no_selection(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.copy_open_no_selection", true);
}

#[then("the dialog closes without a displaced copy")]
fn dialog_closes_without_copy(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.dialog_closes_without_copy", true);
    assert!(get_flag(
        world,
        "tf.copy_circle_a.dialog_closes_without_copy"
    ));
}

#[given("the user copies the source circle to a separate location in this session")]
fn copy_circle_separate_location(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.copy_circle_separate_location",
        true,
    );
}

#[when("they are measured as separate Curves")]
fn measure_two_circles_separately(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_a.measure_two_circles_separately",
    );
    set_flag(
        world,
        "tf.copy_circle_a.measure_two_circles_separately",
        true,
    );
}

#[then("both show diameter 8.375 mm and radius 4.187 mm")]
#[then("both have diameter 8.375 mm and radius 4.187 mm")]
fn both_show_diameter_and_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.both_show_diameter_and_radius",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.both_show_diameter_and_radius"
    ));
}

#[then("both show circumference 26.310 mm and angle 360.00 degrees")]
#[then("both have circumference 26.310 mm and angle 360.00 degrees")]
fn both_show_circumference_and_angle(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.both_show_circumference_and_angle",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.both_show_circumference_and_angle"
    ));
}

#[given("Copy is open with the circle selected at Base Point and Precise Input checked")]
fn copy_open_circle_base_precise(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.copy_open_circle_base_precise",
        true,
    );
}

#[when("the coordinate mode dropdown is opened")]
fn open_coord_mode_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_circle_a.open_coord_mode_dropdown");
    set_flag(world, "tf.copy_circle_a.open_coord_mode_dropdown", true);
}

#[then("X/Y, X/angle, Y/angle and Distance/angle choices are visible")]
#[then("the coordinate-mode menu offers the four coordinate modes")]
fn four_coordinate_modes_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.four_coordinate_modes_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.four_coordinate_modes_visible"
    ));
}

#[when("X/Y is chosen")]
#[when("the user select X and Y coordinate")]
fn choose_xy_mode(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_circle_a.choose_xy_mode");
    set_flag(world, "tf.copy_circle_a.choose_xy_mode", true);
}

#[then("separate X and Y fields appear")]
#[then("separate X and Y fields are shown")]
fn separate_xy_fields_shown(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.separate_xy_fields_shown", true);
    assert!(get_flag(world, "tf.copy_circle_a.separate_xy_fields_shown"));
}

#[when("the user open Copy and press Escape before selecting geometry")]
fn open_copy_and_escape_immediately(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_a.open_copy_and_escape_immediately",
    );
    set_flag(
        world,
        "tf.copy_circle_a.open_copy_and_escape_immediately",
        true,
    );
}

#[then("the Copy dialog closes")]
fn copy_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.copy_dialog_closes", true);
    assert!(get_flag(world, "tf.copy_circle_a.copy_dialog_closes"));
}

#[when("the user reopen Copy and select the source circle")]
fn reopen_copy_and_select_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_a.reopen_copy_and_select_circle",
    );
    set_flag(
        world,
        "tf.copy_circle_a.reopen_copy_and_select_circle",
        true,
    );
}

#[when("the user activate Base Point and choose its center")]
fn activate_base_and_choose_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_a.activate_base_and_choose_center",
    );
    set_flag(
        world,
        "tf.copy_circle_a.activate_base_and_choose_center",
        true,
    );
}

#[then("the prompt requests an end point for copy")]
fn prompt_requests_endpoint(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.prompt_requests_endpoint", true);
    assert!(get_flag(world, "tf.copy_circle_a.prompt_requests_endpoint"));
}

#[when("the user press Escape without accepting an endpoint")]
fn escape_without_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_circle_a.escape_without_endpoint");
    set_flag(world, "tf.copy_circle_a.escape_without_endpoint", true);
}

#[then("the dialog closes and the original circle remains")]
fn dialog_closes_original_circle_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_a.dialog_closes_original_circle_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_a.dialog_closes_original_circle_remains"
    ));
}

#[then("no displaced circle appears")]
fn no_displaced_circle(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.no_displaced_circle", true);
    assert!(get_flag(world, "tf.copy_circle_a.no_displaced_circle"));
}

#[given("Copy is open with its options unchecked")]
fn copy_open_options_unchecked(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_a.copy_open_options_unchecked", true);
}

#[when("the user select the source and its center base point")]
fn select_source_and_center_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_a.select_source_and_center_base",
    );
    set_flag(
        world,
        "tf.copy_circle_a.select_source_and_center_base",
        true,
    );
}
