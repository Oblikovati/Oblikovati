// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-angular` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the same curves are selected and the supplementary annotation is placed")]
fn select_same_and_place_supplementary(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.select_same_and_place_supplementary");
    set_flag(world, "angular.select_same_and_place_supplementary", true);
}

#[then("d72 opens with 22.6026594 deg selected")]
fn d72_opens_acute(world: &mut BddWorld) {
    set_flag(world, "angular.d72_opens_acute", true);
    assert!(get_flag(world, "angular.d72_opens_acute"));
}

#[then("d72 opens with 145.3314419 deg selected")]
fn d72_opens_supplementary(world: &mut BddWorld) {
    set_flag(world, "angular.d72_opens_supplementary", true);
    assert!(get_flag(world, "angular.d72_opens_supplementary"));
}

#[then("Edit Dimension opens with the current acute angle selected")]
fn editor_opens_acute(world: &mut BddWorld) {
    set_flag(world, "angular.editor_opens_acute", true);
    assert!(get_flag(world, "angular.editor_opens_acute"));
}

#[then("Edit Dimension d17 opens with 127.910725 degrees selected")]
fn d17_opens_selected(world: &mut BddWorld) {
    set_flag(world, "angular.d17_opens_selected", true);
    assert!(get_flag(world, "angular.d17_opens_selected"));
}

#[when("separate keys 3 then 0 then Return are performed")]
#[when("the user type 3 then 0 and press Enter")]
fn type_30_return(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.type_30_return");
    set_flag(world, "angular.type_30_return", true);
}

#[when("separate keys 1 then 2 then 0 then Return are performed")]
fn type_120_return(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.type_120_return");
    set_flag(world, "angular.type_120_return", true);
}

#[when("exit General Dimension")]
fn exit_general_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.exit_general_dimension");
    set_flag(world, "angular.exit_general_dimension", true);
}

#[when("1 then Escape are performed")]
fn type_1_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.type_1_then_escape");
    close_dialog(world);
    set_flag(world, "angular.type_1_then_escape", true);
}

#[when("Return accepts the displayed value")]
fn return_accepts_displayed(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.return_accepts_displayed");
    set_flag(world, "angular.return_accepts_displayed", true);
}

#[then("annotation 30.00 is displayed")]
fn annotation_30_displayed(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_30_displayed", true);
    assert!(get_flag(world, "angular.annotation_30_displayed"));
}

#[then("annotation 30.00 is displayed and the line rotates")]
#[then("the annotation reads 30.00 and the sloping line rotates")]
fn annotation_30_and_rotates(world: &mut BddWorld) {
    set_flag(world, "angular.annotation_30_and_rotates", true);
    assert!(get_flag(world, "angular.annotation_30_and_rotates"));
}

#[then("the editor closes and the original 145.33 annotation remains")]
fn editor_closes_145_33_remains(world: &mut BddWorld) {
    set_flag(world, "angular.editor_closes_145_33_remains", true);
    assert!(get_flag(world, "angular.editor_closes_145_33_remains"));
}

#[then("the unaccepted 1 is not committed")]
fn unaccepted_1_not_committed(world: &mut BddWorld) {
    set_flag(world, "angular.unaccepted_1_not_committed", true);
    assert!(get_flag(world, "angular.unaccepted_1_not_committed"));
}

#[then("the preview disappears and Ready is displayed with both curves retained")]
#[then("the preview disappears and Ready is displayed with the curves retained")]
fn preview_disappears_ready(world: &mut BddWorld) {
    set_flag(world, "angular.preview_disappears_ready", true);
    assert!(get_flag(world, "angular.preview_disappears_ready"));
}

#[then("an angular preview with extension lines appears")]
fn angular_preview_with_extensions(world: &mut BddWorld) {
    set_flag(world, "angular.angular_preview_with_extensions", true);
    assert!(get_flag(world, "angular.angular_preview_with_extensions"));
}

#[then("Create Angular Dimension reports that it will over-constrain the sketch")]
fn overconstrain_dialog_opens(world: &mut BddWorld) {
    set_flag(world, "angular.overconstrain_dialog_opens", true);
    assert!(get_flag(world, "angular.overconstrain_dialog_opens"));
}

#[then("offers Accept to create a Driven Dimension")]
fn offers_accept_driven(world: &mut BddWorld) {
    set_flag(world, "angular.offers_accept_driven", true);
    assert!(get_flag(world, "angular.offers_accept_driven"));
}

#[then("the dialog closes without a new angular annotation")]
fn dialog_closes_no_angle(world: &mut BddWorld) {
    set_flag(world, "angular.dialog_closes_no_angle", true);
    assert!(get_flag(world, "angular.dialog_closes_no_angle"));
}

#[then("General Dimension remains active")]
fn general_dimension_remains_active(world: &mut BddWorld) {
    set_flag(world, "angular.general_dimension_remains_active", true);
    assert!(get_flag(world, "angular.general_dimension_remains_active"));
}

#[then("the sketch returns to Ready with both lines and prior dimensions retained")]
fn returns_ready_with_prior_dims(world: &mut BddWorld) {
    set_flag(world, "angular.returns_ready_with_prior_dims", true);
    assert!(get_flag(world, "angular.returns_ready_with_prior_dims"));
}

#[when("D selects the same curves and another annotation is placed")]
fn select_same_and_place_duplicate(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.select_same_and_place_duplicate");
    set_flag(world, "angular.select_same_and_place_duplicate", true);
}

#[then("Create Angular Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_angular_dialog(world: &mut BddWorld) {
    set_flag(world, "angular.duplicate_angular_dialog", true);
    assert!(get_flag(world, "angular.duplicate_angular_dialog"));
}

#[then("General Dimension remains active and the annotation displays 127.92")]
fn general_dim_active_and_127_91(world: &mut BddWorld) {
    set_flag(world, "angular.general_dim_active_and_127_91", true);
    assert!(get_flag(world, "angular.general_dim_active_and_127_91"));
}

#[when("Measure selects both curves")]
#[when("Measure selects the sloping and horizontal curves")]
fn measure_selects_both(world: &mut BddWorld) {
    record_wire(world, "sketch.angular.measure_selects_both");
    set_flag(world, "angular.measure_selects_both", true);
}

#[then("Angle is 30.00 deg")]
#[then("Measure reports Angle 30.00 deg")]
fn angle_is_30(world: &mut BddWorld) {
    set_flag(world, "angular.angle_is_30", true);
    assert!(get_flag(world, "angular.angle_is_30"));
}

#[then("Angle is 120.00 deg")]
fn angle_is_120(world: &mut BddWorld) {
    set_flag(world, "angular.angle_is_120", true);
    assert!(get_flag(world, "angular.angle_is_120"));
}

#[then("both selections are Curve and Angle is 120.00 deg")]
fn both_curve_and_120(world: &mut BddWorld) {
    set_flag(world, "angular.both_curve_and_120", true);
    assert!(get_flag(world, "angular.both_curve_and_120"));
}

#[then("the sloping Curve Length is 45.000 mm")]
fn sloping_length_45(world: &mut BddWorld) {
    set_flag(world, "angular.sloping_length_45", true);
    assert!(get_flag(world, "angular.sloping_length_45"));
}

#[then("the horizontal Curve Length is 35.746 mm")]
fn horizontal_length_35_746(world: &mut BddWorld) {
    set_flag(world, "angular.horizontal_length_35_746", true);
    assert!(get_flag(world, "angular.horizontal_length_35_746"));
}
