// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-angular` part 2 (#4306).

use super::super::{
    measure_tool,
    pick::{self, Target},
};
use super::{angle_tool, annotation, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the same curves are selected and the supplementary annotation is placed")]
fn select_same_and_place_supplementary(world: &mut BddWorld) {
    angle_tool::place(world, 145.3314419);
}

#[then("d72 opens with 22.6026594 deg selected")]
fn d72_opens_acute(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d72", "22.6026594 deg");
}

#[then("d72 opens with 145.3314419 deg selected")]
fn d72_opens_supplementary(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d72", "145.3314419 deg");
}

#[then("Edit Dimension opens with the current acute angle selected")]
fn editor_opens_acute(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d72", "22.6026594 deg");
}

#[then("Edit Dimension d17 opens with 127.910725 degrees selected")]
fn d17_opens_selected(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d17", "127.910725 deg");
}

#[when("separate keys 3 then 0 then Return are performed")]
#[when("the user type 3 then 0 and press Enter")]
fn type_30_return(world: &mut BddWorld) {
    annotation::type_value(world, "30");
}

#[when("separate keys 1 then 2 then 0 then Return are performed")]
fn type_120_return(world: &mut BddWorld) {
    annotation::type_value(world, "120");
}

#[when("exit General Dimension")]
fn exit_general_dimension(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[when("1 then Escape are performed")]
fn type_1_then_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "1");
    annotation::escape(world, 1);
}

#[when("Return accepts the displayed value")]
fn return_accepts_displayed(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("annotation 30.00 is displayed")]
fn annotation_30_displayed(world: &mut BddWorld) {
    angle_tool::text(world, 30.0);
}

#[then("annotation 30.00 is displayed and the line rotates")]
#[then("the annotation reads 30.00 and the sloping line rotates")]
fn annotation_30_and_rotates(world: &mut BddWorld) {
    angle_tool::turned_to(world, 30.0);
}

#[then("the editor closes and the original 145.33 annotation remains")]
fn editor_closes_145_33_remains(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    angle_tool::text(world, 145.33);
}

#[then("the unaccepted 1 is not committed")]
fn unaccepted_1_not_committed(world: &mut BddWorld) {
    angle_tool::absent(world, 1.0);
    annotation::shape_unmoved(world);
}

#[then("the preview disappears and Ready is displayed with both curves retained")]
#[then("the preview disappears and Ready is displayed with the curves retained")]
fn preview_disappears_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    angle_tool::only_lines(world);
}

#[then("an angular preview with extension lines appears")]
fn angular_preview_with_extensions(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    line_tool::size_follows_pointer(world);
}

#[then("Create Angular Dimension reports that it will over-constrain the sketch")]
fn overconstrain_dialog_opens(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Create Angular Dimension", "will over-constrain the sketch"],
    );
}

#[then("offers Accept to create a Driven Dimension")]
fn offers_accept_driven(world: &mut BddWorld) {
    expect::text_shown(world, &["Accept", "to create a Driven Dimension"]);
}

#[then("the dialog closes without a new angular annotation")]
fn dialog_closes_no_angle(world: &mut BddWorld) {
    expect::text_absent(world, &["will over-constrain the sketch"]);
    assert_eq!(ops::fetch_active_dimensions(world).len(), 2);
}

#[then("General Dimension remains active")]
fn general_dimension_remains_active(world: &mut BddWorld) {
    expect::panel_open(world, &["General Dimension"], true);
}

#[then("the sketch returns to Ready with both lines and prior dimensions retained")]
fn returns_ready_with_prior_dims(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shown(world, &["10", "4"]);
    angle_tool::only_lines(world);
}

#[when("D selects the same curves and another annotation is placed")]
fn select_same_and_place_duplicate(world: &mut BddWorld) {
    angle_tool::place(world, 120.0);
}

#[then("Create Angular Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_angular_dialog(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Angular Dimension");
}

#[then("General Dimension remains active and the annotation displays 127.92")]
fn general_dim_active_and_127_91(world: &mut BddWorld) {
    // The status line shows the accepted value, thus the panel tells that the tool is active.
    expect::panel_open(world, &["General Dimension"], true);
    angle_tool::text(world, 127.91);
}

#[when("Measure selects both curves")]
#[when("Measure selects the sloping and horizontal curves")]
fn measure_selects_both(world: &mut BddWorld) {
    round_tool::leave(world);
    let lines = angle_tool::both_lines(world);
    measure_tool::select(world, &lines);
}

#[then("Angle is 30.00 deg")]
#[then("Measure reports Angle 30.00 deg")]
fn angle_is_30(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 30.00 deg"]);
}

#[then("Angle is 120.00 deg")]
fn angle_is_120(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 120.00 deg"]);
}

#[then("both selections are Curve and Angle is 120.00 deg")]
fn both_curve_and_120(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Selection 1: Curve",
            "Selection 2: Curve",
            "Angle 120.00 deg",
        ],
    );
}

#[then("the sloping Curve Length is 45.000 mm")]
fn sloping_length_45(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 45.000 mm"]);
}

#[then("the horizontal Curve Length is 35.746 mm")]
fn horizontal_length_35_746(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 35.746 mm"]);
}
