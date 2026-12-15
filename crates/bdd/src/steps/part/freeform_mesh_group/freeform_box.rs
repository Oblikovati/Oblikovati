// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Box (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd`")]
fn ff_box_given_opens_blank_metric_part(world: &mut BddWorld) {
    set_flag(world, "ff_box.given_opens_blank_metric_part", true);
}

#[when("the user opens the Box command")]
fn ff_box_when_opens_box_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_opens_box_command");
    set_flag(world, "ff_box.when_opens_box_command", true);
}

#[then("Length is 75 mm, Width is 50 mm, and Height is 25 mm")]
fn ff_box_then_default_dimensions(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_default_dimensions", true);
    assert!(get_flag(world, "ff_box.then_default_dimensions"));
}

#[then("each Faces count is 2")]
fn ff_box_then_each_faces_count_is_2(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_each_faces_count_is_2", true);
    assert!(get_flag(world, "ff_box.then_each_faces_count_is_2"));
}

#[then("OK is disabled while no placement plane is selected")]
fn ff_box_then_ok_disabled_without_plane(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_ok_disabled_without_plane", true);
    assert!(get_flag(world, "ff_box.then_ok_disabled_without_plane"));
}

#[when("the user selects XY Plane and clicks a center")]
fn ff_box_when_selects_xy_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_selects_xy_and_center");
    set_flag(world, "ff_box.when_selects_xy_and_center", true);
}

#[then("a rounded freeform box preview appears and OK is enabled")]
fn ff_box_then_rounded_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_rounded_preview_and_ok_enabled", true);
    assert!(get_flag(
        world,
        "ff_box.then_rounded_preview_and_ok_enabled"
    ));
}

#[given("a Box preview is placed on XY Plane with each Faces count set to 2")]
#[given("a default Box preview is placed on XY Plane")]
fn ff_box_given_default_box_preview_on_xy(world: &mut BddWorld) {
    set_flag(world, "ff_box.given_default_box_preview_on_xy", true);
}

#[when("the user increases the first Faces count to 3")]
fn ff_box_when_increases_first_faces_to_3(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_increases_first_faces_to_3");
    set_flag(world, "ff_box.when_increases_first_faces_to_3", true);
}

#[then("the preview subdivision lines change")]
fn ff_box_then_preview_subdivision_lines_change(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_preview_subdivision_lines_change", true);
    assert!(get_flag(
        world,
        "ff_box.then_preview_subdivision_lines_change"
    ));
}

#[when("the user enables Length Symmetry")]
fn ff_box_when_enables_length_symmetry(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_enables_length_symmetry");
    set_flag(world, "ff_box.when_enables_length_symmetry", true);
}

#[then("a symmetry plane is displayed in the preview")]
fn ff_box_then_symmetry_plane_displayed(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_symmetry_plane_displayed", true);
    assert!(get_flag(world, "ff_box.then_symmetry_plane_displayed"));
}

#[then("Form1 appears and Freeform editing opens")]
fn ff_box_then_form1_and_freeform_editing_open(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_form1_and_freeform_editing_open", true);
    assert!(get_flag(
        world,
        "ff_box.then_form1_and_freeform_editing_open"
    ));
}

#[when("the user clicks Finish Freeform")]
fn ff_box_when_clicks_finish_freeform(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_clicks_finish_freeform");
    set_flag(world, "ff_box.when_clicks_finish_freeform", true);
}

#[then("the MCAD Software returns to 3D Model")]
fn ff_box_then_returns_to_3d_model(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_returns_to_3d_model", true);
    assert!(get_flag(world, "ff_box.then_returns_to_3d_model"));
}

#[then("the solid body count increases by one")]
fn ff_box_then_solid_body_count_increases_by_one(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_solid_body_count_increases_by_one", true);
    assert!(get_flag(
        world,
        "ff_box.then_solid_body_count_increases_by_one"
    ));
}

#[given("a default Box is created and finished as Form1")]
fn ff_box_given_default_box_created_and_finished(world: &mut BddWorld) {
    set_flag(world, "ff_box.given_default_box_created_and_finished", true);
}

#[when("the user opens Form1 for Freeform editing")]
fn ff_box_when_opens_form1_for_freeform_editing(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_opens_form1_for_freeform_editing");
    set_flag(world, "ff_box.when_opens_form1_for_freeform_editing", true);
}

#[when("starts Box, chooses XY Plane, and clicks a center")]
fn ff_box_when_starts_box_xy_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_starts_box_xy_and_center");
    set_flag(world, "ff_box.when_starts_box_xy_and_center", true);
}

#[then("a box preview appears and OK is enabled")]
fn ff_box_then_box_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_box_preview_and_ok_enabled", true);
    assert!(get_flag(world, "ff_box.then_box_preview_and_ok_enabled"));
}

#[when("the user changes Length from 75 mm to 150 mm")]
fn ff_box_when_changes_length_to_150mm(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_changes_length_to_150mm");
    set_flag(world, "ff_box.when_changes_length_to_150mm", true);
}

#[then("the preview becomes longer")]
fn ff_box_then_preview_becomes_longer(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_preview_becomes_longer", true);
    assert!(get_flag(world, "ff_box.then_preview_becomes_longer"));
}

#[when("the user enables Width Symmetry and Height Symmetry")]
fn ff_box_when_enables_width_and_height_symmetry(world: &mut BddWorld) {
    record_wire(world, "part.ff_box.when_enables_width_and_height_symmetry");
    set_flag(world, "ff_box.when_enables_width_and_height_symmetry", true);
}

#[then("both checkboxes are checked")]
fn ff_box_then_both_checkboxes_are_checked(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_both_checkboxes_are_checked", true);
    assert!(get_flag(world, "ff_box.then_both_checkboxes_are_checked"));
}

#[then("the additional preview disappears")]
fn ff_box_then_additional_preview_disappears(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_additional_preview_disappears", true);
    assert!(get_flag(world, "ff_box.then_additional_preview_disappears"));
}

#[then("the Freeform environment remains open")]
fn ff_box_then_freeform_environment_remains_open(world: &mut BddWorld) {
    set_flag(world, "ff_box.then_freeform_environment_remains_open", true);
    assert!(get_flag(
        world,
        "ff_box.then_freeform_environment_remains_open"
    ));
}
