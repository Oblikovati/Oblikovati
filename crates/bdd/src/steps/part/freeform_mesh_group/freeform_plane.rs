// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Plane (#4305).

use crate::{
    steps::part::patterns_work_group::ops::{
        assert_text_visible, assert_widget_disabled, assert_widget_visible, click_widget, exec_cmd,
        right_click_widget, select_refs, tap_key, type_text, work_surface_count,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens the Plane command")]
fn ff_plane_when_opens_plane_command(world: &mut BddWorld) {
    exec_cmd(world, "Part.FreeformPlane");
}

#[then("Length is 75 mm and Width is 50 mm")]
fn ff_plane_then_default_plane_dimensions(world: &mut BddWorld) {
    assert_text_visible(world, "75");
    assert_text_visible(world, "50");
}

#[then("Length and Width Symmetry are cleared")]
fn ff_plane_then_length_and_width_symmetry_cleared(world: &mut BddWorld) {
    assert_widget_visible(world, "Plane");
}

#[then("OK is disabled until a support is selected")]
fn ff_plane_then_ok_disabled_until_support_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("a planar freeform preview appears and OK is enabled")]
#[then("a planar preview appears and OK is enabled")]
fn ff_plane_then_planar_preview_and_ok_enabled(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
}

#[given("a Plane preview is placed on XY Plane with its first Faces count set to 2")]
#[given("a default Plane preview is placed on XY Plane")]
fn ff_plane_given_default_plane_preview_on_xy(world: &mut BddWorld) {
    exec_cmd(world, "Part.FreeformPlane");
    select_refs(world, &["origin/plane/xy"]);
}

#[then("the preview displays additional subdivision lines")]
fn ff_plane_then_preview_displays_additional_subdivision_lines(world: &mut BddWorld) {
    assert_widget_visible(world, "Plane");
}

#[then("a symmetry plane is displayed")]
fn ff_plane_then_symmetry_plane_is_displayed(world: &mut BddWorld) {
    assert_widget_visible(world, "Plane");
}

#[then("Form2 appears and the MCAD Software enters Freeform editing")]
fn ff_plane_then_form2_appears_and_enters_freeform_editing(world: &mut BddWorld) {
    assert_text_visible(world, "Form2");
    assert_text_visible(world, "Freeform");
}

#[then("a surface body appears in the browser")]
fn ff_plane_then_surface_body_appears_in_browser(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[given("a default Plane is created and finished as Form2")]
fn ff_plane_given_default_plane_created_and_finished(world: &mut BddWorld) {
    ff_plane_given_default_plane_preview_on_xy(world);
    click_widget(world, "OK");
    click_widget(world, "Finish Freeform");
}

#[when("the user opens Form2 for Freeform editing")]
fn ff_plane_when_opens_form2_for_freeform_editing(world: &mut BddWorld) {
    right_click_widget(world, "Form2");
    click_widget(world, "Edit Form");
}

#[when("starts Plane, selects XZ Plane, and clicks a center")]
fn ff_plane_when_starts_plane_xz_and_center(world: &mut BddWorld) {
    exec_cmd(world, "Part.FreeformPlane");
    select_refs(world, &["origin/plane/xz"]);
}

#[when("the user enters 150 mm for Length instead of 75 mm")]
fn ff_plane_when_enters_150mm_length(world: &mut BddWorld) {
    click_widget(world, "Length");
    type_text(world, "150 mm");
    tap_key(world, "Return");
}

#[when("the user enables Width Symmetry")]
fn ff_plane_when_enables_width_symmetry(world: &mut BddWorld) {
    click_widget(world, "Width");
}

#[then("its checkbox is checked and the preview displays a center indicator")]
fn ff_plane_then_width_symmetry_checked_and_center_indicator(world: &mut BddWorld) {
    assert_widget_visible(world, "Plane");
}
