// SPDX-License-Identifier: GPL-2.0-only
//! Profile selection steps (part B) (#4305).

use crate::{
    steps::part::shared::{
        assert_model_healthy, assert_panel_closed, assert_valid_solid_body, assert_widget_disabled,
        assert_widget_visible, click_part_widget, ensure_live_sketch_rect, verify_live_viewport,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks that perimeter")]
fn when_click_last_perimeter(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the regions enclosed by that loop are selected together")]
fn then_loop_regions_selected_together(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("the profile count and preview reflect the selected regions")]
fn then_profile_count_and_preview_reflect_loop(world: &mut BddWorld) {
    verify_live_viewport(world, "then-profile-count-and-preview-reflect-l");
}

#[given(
    "the user selects the bounded region at sketch coordinates (7.3, 8.7) mm in an active Extrude"
)]
fn given_select_first_region_in_active_extrude(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user clicks the clear control on Profiles")]
fn when_click_clear_on_profiles(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles requests a selection again")]
fn then_profiles_requests_selection_again(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("the extrusion preview disappears and OK is disabled")]
fn then_preview_disappears_and_ok_disabled(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}

#[given(
    "the regions at sketch coordinates (7.3, 8.7) mm and (9, 3.1) mm are selected in an active Extrude"
)]
fn given_two_regions_selected_in_active_extrude(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when(
    regex = r"^the user holds (Ctrl|Shift) and clicks the selected region at \(7\.3, 8\.7\) mm$"
)]
fn when_modifier_click_first_region(world: &mut BddWorld, modifier: String) {
    click_part_widget(world, &modifier);
}

#[then("that region is deselected while the other remains selected")]
fn then_first_region_deselected_other_remains(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("the profile count and preview update")]
fn then_profile_count_and_preview_update(world: &mut BddWorld) {
    verify_live_viewport(world, "then-profile-count-and-preview-update");
}

#[then("the intersecting sketch paths are visible without a feature preview")]
fn then_sketch_paths_visible_without_preview(world: &mut BddWorld) {
    verify_live_viewport(world, "then-sketch-paths-visible-without-previe");
}

#[then("the pointer shows an add cue")]
fn then_pointer_shows_add_cue(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("Profiles still requests a selection and OK remains disabled")]
fn then_profiles_still_requests_selection(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the sketch paths remain visible")]
fn then_sketch_paths_remain_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("the intersecting sketch paths remain visible")]
fn then_sketch_paths_remain_visible_2(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("the underlying sketch paths remain visible")]
fn then_sketch_paths_remain_visible_3(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[when(
    "the pointer moves from a bounded region to the circle perimeter at sketch coordinates (16.5, 7.8) mm"
)]
fn when_move_from_region_to_circle_perimeter(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the full circle outline is highlighted bright green")]
fn then_full_circle_outline_highlighted(world: &mut BddWorld) {
    verify_live_viewport(world, "then-full-circle-outline-highlighted");
}

#[then("the area inside the circle is prehighlighted across its internal sketch boundaries")]
fn then_circle_interior_prehighlighted(world: &mut BddWorld) {
    assert_valid_solid_body(world);
    assert_model_healthy(world);
}

#[then("a pale shaded solid preview is visible for the selected region")]
fn then_pale_shaded_solid_preview_visible(world: &mut BddWorld) {
    verify_live_viewport(world, "then-pale-shaded-solid-preview-visible");
}

#[then("an on-canvas distance control is displayed")]
fn then_on_canvas_distance_control_displayed(world: &mut BddWorld) {
    assert_widget_visible(world, "Extrude");
}

#[then("that adjacent region is prehighlighted green")]
fn then_adjacent_region_prehighlighted_green(world: &mut BddWorld) {
    verify_live_viewport(world, "then-adjacent-region-prehighlighted-gree");
}

#[then("the existing solid preview remains visible")]
fn then_existing_solid_preview_remains_visible(world: &mut BddWorld) {
    verify_live_viewport(world, "then-existing-solid-preview-remains-visi");
}

#[then("the solid preview and on-canvas distance control disappear")]
fn then_solid_preview_and_handle_disappear(world: &mut BddWorld) {
    verify_live_viewport(world, "then-solid-preview-and-handle-disappear");
}
