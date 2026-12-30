// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Rotate on geometry with relations to other geometry, and of the menu of its angle, in the live window (rotate-10 to rotate-12, rotate-14) (#4430).

use super::{done_button, ops, rotate_picks, rotate_state, rotate_tool};
use crate::{
    steps::{expect, sketch::format_text_group::precise_tool},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Rotate, enables single-selection optimization, disables Copy and selects the ellipse"
)]
fn open_rotate_opt_ellipse(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_tool::set_option(world, rotate_tool::OPTIMIZE, true);
    rotate_tool::set_option(world, "Copy", false);
    rotate_picks::ellipse(world);
    rotate_tool::asks_for_center(world);
}

#[when("Precise Input is enabled and X/Y mode is selected")]
fn precise_enabled_xy_mode(world: &mut BddWorld) {
    rotate_tool::set_option(world, rotate_tool::PRECISE, true);
    // A second click on the check box closes the window again.
    precise_tool::choose_first_mode(world);
}

#[when("X 0 and Y 0 are entered and accepted with Return")]
fn precise_x0_y0_return(world: &mut BddWorld) {
    rotate_tool::note_center(world, rotate_picks::ORIGIN);
    precise_tool::enter(world, "X", ["0", "0"]);
}

#[then("a question offers removal of constraints to other geometry")]
#[then("the constraint-removal question appears")]
fn constraint_removal_question_appears(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("No is selected")]
fn constraint_removal_no(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
}

#[when("minus followed by 4 and 5 is entered")]
fn enter_minus_4_5(world: &mut BddWorld) {
    rotate_tool::press(world, &["-", "4", "5"]);
}

#[then("the field shows positive 45 rather than negative 45")]
fn field_shows_positive_45(world: &mut BddWorld) {
    rotate_tool::angle_is(world, 45.0);
}

#[then("Rotate reports that selected geometry could not be rotated")]
#[then("the selected-geometry-could-not-be-rotated error appears")]
fn rotate_rejection_appears(world: &mut BddWorld) {
    rotate_tool::tells_failure(world);
    rotate_state::is_at(world, 0);
}

#[when("Cancel is clicked in the error")]
fn rejection_cancel_clicked(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Rotate returns to geometry selection with Angle blank and Apply disabled")]
#[then("Rotate returns to geometry selection with blank Angle and disabled Apply")]
fn rotate_returns_to_geometry_blank(world: &mut BddWorld) {
    rotate_picks::asks_for_geometry(world);
    rotate_tool::is_blank(world);
}

#[then("Ready returns with the ellipse at its prior visible position")]
fn ready_returns_ellipse_prior(world: &mut BddWorld) {
    rotate_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[given("the user opens Rotate and sets both expanded constraint policies to Prompt")]
fn open_rotate_policies_prompt(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_tool::set_policies(world, "Prompt");
}

#[when("both policies are changed to Never")]
fn policies_changed_never(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Never");
}

#[when("the ellipse and visible origin region are selected")]
fn ellipse_and_origin_selected(world: &mut BddWorld) {
    rotate_picks::ellipse(world);
    rotate_tool::pick_center(world, rotate_picks::ORIGIN);
}

#[then("the angle field becomes available without a constraint-removal question")]
fn angle_available_without_question(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, false);
    rotate_tool::is_at_zero(world);
}

#[when("4 and 5 are entered separately and Apply is clicked")]
fn enter_4_5_and_apply(world: &mut BddWorld) {
    rotate_tool::enter_angle(world, &["4", "5"]);
    rotate_tool::apply(world);
}

#[when("both policies are restored to Prompt and Done is clicked")]
fn policies_restored_prompt_done(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Prompt");
    done_button::click(world);
    expect::status(world, &["Ready"]);
}

#[given("Rotate is open without selected geometry")]
fn rotate_open_no_selection(world: &mut BddWorld) {
    // The menu of Angle offers recent values only after a rotation in the same run.
    rotate_picks::leave_recent_angle(world);
    rotate_tool::open(world);
    expect::selected(world, 0);
}

#[when("the angle field arrow is clicked")]
fn angle_field_arrow_clicked(world: &mut BddWorld) {
    rotate_tool::open_angle_menu(world);
}

#[then("Select Feature Dimension, Parameters and recent values are offered")]
fn angle_menu_offers_items(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Feature Dimension", "Parameters", "Recent"]);
}

#[when("Parameters is selected")]
fn parameters_selected_from_menu(world: &mut BddWorld) {
    ops::click_ui(world, "Parameters");
}

#[then("Parameters opens with the model-parameter table")]
fn parameters_opens_table(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
    expect::text_shown(world, &["Model Parameters"]);
}

#[then("Rotate remains open with blank Angle and disabled Apply")]
fn rotate_remains_open_blank_disabled(world: &mut BddWorld) {
    rotate_tool::is_blank(world);
}

#[then("the status requests a dimension reference")]
fn status_requests_dimension_ref(world: &mut BddWorld) {
    expect::status(world, &["dimension"]);
}

#[then("Rotate closes without a committed rotation")]
fn rotate_closes_no_commit(world: &mut BddWorld) {
    rotate_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[given(
    "the user opens Rotate, enables optimization, disables Copy and selects the upper horizontal line"
)]
fn open_rotate_opt_upper_horizontal(world: &mut BddWorld) {
    rotate_picks::start_with_upper_line(world);
}

#[when("its left endpoint is chosen as rotation center")]
fn upper_left_endpoint_center(world: &mut BddWorld) {
    rotate_picks::about_left_end(world);
}
