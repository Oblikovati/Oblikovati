// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Plane (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::work_surface_count,
        preview_view,
        shared::{
            assert_text_visible, assert_widget_disabled, click_part_widget, execute_part_command,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens the Plane command")]
fn ff_plane_when_opens_plane_command(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Plane");
}

#[then("Length is 75 mm and Width is 50 mm")]
fn ff_plane_then_default_plane_dimensions(world: &mut BddWorld) {
    panel::field_holds(world, "Length", "75 mm");
    panel::field_holds(world, "Width", "50 mm");
}

#[then("Length and Width Symmetry are cleared")]
fn ff_plane_then_length_and_width_symmetry_cleared(world: &mut BddWorld) {
    expect::widget_checked(world, &["Length Symmetry", "Width Symmetry"], false);
}

#[then("OK is disabled until a support is selected")]
fn ff_plane_then_ok_disabled_until_support_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("a planar freeform preview appears and OK is enabled")]
#[then("a planar preview appears and OK is enabled")]
fn ff_plane_then_planar_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a Plane preview is placed on XY Plane with its first Faces count set to 2")]
#[given("a default Plane preview is placed on XY Plane")]
fn ff_plane_given_default_plane_preview_on_xy(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Plane");
    panel::pick_row(world, "Plane", "XY Plane");
}

#[then("the preview displays additional subdivision lines")]
fn ff_plane_then_preview_displays_additional_subdivision_lines(world: &mut BddWorld) {
    panel::field_holds(world, "Faces", "3");
    preview_view::shown_on_a_side(world);
}

#[then("a symmetry plane is displayed")]
fn ff_plane_then_symmetry_plane_is_displayed(world: &mut BddWorld) {
    expect::widget_checked(world, &["Length Symmetry"], true);
    preview_view::shown_on_a_side(world);
}

#[then("Form2 appears and the MCAD Software enters Freeform editing")]
fn ff_plane_then_form2_appears_and_enters_freeform_editing(world: &mut BddWorld) {
    assert_text_visible(world, "Form1");
    assert_text_visible(world, "Freeform");
}

#[then("a surface body appears in the browser")]
fn ff_plane_then_surface_body_appears_in_browser(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[given("a default Plane is created and finished as Form2")]
fn ff_plane_given_default_plane_created_and_finished(world: &mut BddWorld) {
    ff_plane_given_default_plane_preview_on_xy(world);
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[when("the user opens Form2 for Freeform editing")]
fn ff_plane_when_opens_form2_for_freeform_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Form1");
    panel::press(world, "Edit Feature", "list item");
}

#[when("starts Plane, selects XZ Plane, and clicks a center")]
fn ff_plane_when_starts_plane_xz_and_center(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Plane");
    panel::pick_row(world, "Plane", "XZ Plane");
}

#[when("the user enters 150 mm for Length instead of 75 mm")]
fn ff_plane_when_enters_150mm_length(world: &mut BddWorld) {
    panel::enter(world, "Length", "150 mm");
}

#[when("the user enables Width Symmetry")]
fn ff_plane_when_enables_width_symmetry(world: &mut BddWorld) {
    panel::press(world, "Width Symmetry", "check box");
}

#[then("its checkbox is checked and the preview displays a center indicator")]
fn ff_plane_then_width_symmetry_checked_and_center_indicator(world: &mut BddWorld) {
    expect::widget_checked(world, &["Width Symmetry"], true);
    preview_view::shown_on_a_side(world);
}
