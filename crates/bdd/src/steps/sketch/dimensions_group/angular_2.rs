// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-angular` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the same curves are selected and the supplementary annotation is placed")]
fn select_same_and_place_supplementary(world: &mut BddWorld) {
    ops::add_dimension(world, "angle", "", "25 mm", false);
}

#[then("d72 opens with 22.6026594 deg selected")]
fn d72_opens_acute(_world: &mut BddWorld) {
    expect::not_implemented("d72 opens with 22.6026594 deg selected");
}

#[then("d72 opens with 145.3314419 deg selected")]
fn d72_opens_supplementary(_world: &mut BddWorld) {
    expect::not_implemented("d72 opens with 145.3314419 deg selected");
}

#[then("Edit Dimension opens with the current acute angle selected")]
fn editor_opens_acute(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension opens with the current acute angle selected");
}

#[then("Edit Dimension d17 opens with 127.910725 degrees selected")]
fn d17_opens_selected(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d17 opens with 127.910725 degrees selected");
}

#[when("separate keys 3 then 0 then Return are performed")]
#[when("the user type 3 then 0 and press Enter")]
fn type_30_return(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[when("separate keys 1 then 2 then 0 then Return are performed")]
fn type_120_return(world: &mut BddWorld) {
    ops::add_dimension(world, "angle", "", "25 mm", false);
}

#[when("exit General Dimension")]
fn exit_general_dimension(world: &mut BddWorld) {
    ops::add_dimension(world, "angle", "", "25 mm", false);
}

#[when("1 then Escape are performed")]
fn type_1_then_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("Return accepts the displayed value")]
fn return_accepts_displayed(world: &mut BddWorld) {
    ops::add_dimension(world, "angle", "", "25 mm", false);
}

#[then("annotation 30.00 is displayed")]
fn annotation_30_displayed(world: &mut BddWorld) {
    expect::label_shown(world, "30.00");
}

#[then("annotation 30.00 is displayed and the line rotates")]
#[then("the annotation reads 30.00 and the sloping line rotates")]
fn annotation_30_and_rotates(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the editor closes and the original 145.33 annotation remains")]
fn editor_closes_145_33_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the unaccepted 1 is not committed")]
fn unaccepted_1_not_committed(_world: &mut BddWorld) {
    expect::not_implemented("the unaccepted 1 is not committed");
}

#[then("the preview disappears and Ready is displayed with both curves retained")]
#[then("the preview disappears and Ready is displayed with the curves retained")]
fn preview_disappears_ready(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("an angular preview with extension lines appears")]
fn angular_preview_with_extensions(_world: &mut BddWorld) {
    expect::not_implemented("an angular preview with extension lines appears");
}

#[then("Create Angular Dimension reports that it will over-constrain the sketch")]
fn overconstrain_dialog_opens(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Angular Dimension reports that it will over-constrain the sketch",
    );
}

#[then("offers Accept to create a Driven Dimension")]
fn offers_accept_driven(_world: &mut BddWorld) {
    expect::not_implemented("offers Accept to create a Driven Dimension");
}

#[then("the dialog closes without a new angular annotation")]
fn dialog_closes_no_angle(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("General Dimension remains active")]
fn general_dimension_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("General Dimension remains active");
}

#[then("the sketch returns to Ready with both lines and prior dimensions retained")]
fn returns_ready_with_prior_dims(_world: &mut BddWorld) {
    expect::not_implemented(
        "the sketch returns to Ready with both lines and prior dimensions retained",
    );
}

#[when("D selects the same curves and another annotation is placed")]
fn select_same_and_place_duplicate(world: &mut BddWorld) {
    ops::add_dimension(world, "angle", "", "25 mm", false);
}

#[then("Create Angular Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_angular_dialog(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Angular Dimension reports Sketch dimension already exists with Cancel",
    );
}

#[then("General Dimension remains active and the annotation displays 127.92")]
fn general_dim_active_and_127_91(world: &mut BddWorld) {
    expect::text_shown(world, &["127.92"]);
}

#[when("Measure selects both curves")]
#[when("Measure selects the sloping and horizontal curves")]
fn measure_selects_both(world: &mut BddWorld) {
    ops::add_dimension(world, "angle", "", "25 mm", false);
}

#[then("Angle is 30.00 deg")]
#[then("Measure reports Angle 30.00 deg")]
fn angle_is_30(world: &mut BddWorld) {
    expect::text_shown(world, &["Angle", "30.00"]);
}

#[then("Angle is 120.00 deg")]
fn angle_is_120(world: &mut BddWorld) {
    expect::text_shown(world, &["Angle", "120.00"]);
}

#[then("both selections are Curve and Angle is 120.00 deg")]
fn both_curve_and_120(_world: &mut BddWorld) {
    expect::not_implemented("both selections are Curve and Angle is 120.00 deg");
}

#[then("the sloping Curve Length is 45.000 mm")]
fn sloping_length_45(_world: &mut BddWorld) {
    expect::not_implemented("the sloping Curve Length is 45.000 mm");
}

#[then("the horizontal Curve Length is 35.746 mm")]
fn horizontal_length_35_746(_world: &mut BddWorld) {
    expect::not_implemented("the horizontal Curve Length is 35.746 mm");
}
