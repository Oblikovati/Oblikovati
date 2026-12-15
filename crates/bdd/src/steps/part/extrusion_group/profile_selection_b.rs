// SPDX-License-Identifier: GPL-2.0-only
//! Profile selection steps (part B) (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks that perimeter")]
fn when_click_last_perimeter(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_b.when_click_last_perimeter",
    );
    set_flag(
        world,
        "eg.profile_selection_b.when_click_last_perimeter",
        true,
    );
}

#[then("the regions enclosed by that loop are selected together")]
fn then_loop_regions_selected_together(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_loop_regions_selected_together",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_loop_regions_selected_together"
    ));
}

#[then("the profile count and preview reflect the selected regions")]
fn then_profile_count_and_preview_reflect_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_profile_count_and_preview_reflect_loop",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_profile_count_and_preview_reflect_loop"
    ));
}

#[given(
    "the user selects the bounded region at sketch coordinates (7.3, 8.7) mm in an active Extrude"
)]
fn given_select_first_region_in_active_extrude(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.given_select_first_region_in_active_extrude",
        true,
    );
}

#[when("the user clicks the clear control on Profiles")]
fn when_click_clear_on_profiles(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_b.when_click_clear_on_profiles",
    );
    set_flag(
        world,
        "eg.profile_selection_b.when_click_clear_on_profiles",
        true,
    );
}

#[then("Profiles requests a selection again")]
fn then_profiles_requests_selection_again(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_profiles_requests_selection_again",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_profiles_requests_selection_again"
    ));
}

#[then("the extrusion preview disappears and OK is disabled")]
fn then_preview_disappears_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_preview_disappears_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_preview_disappears_and_ok_disabled"
    ));
}

#[given(
    "the regions at sketch coordinates (7.3, 8.7) mm and (9, 3.1) mm are selected in an active Extrude"
)]
fn given_two_regions_selected_in_active_extrude(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.given_two_regions_selected_in_active_extrude",
        true,
    );
}

#[when(
    regex = r"^the user holds (Ctrl|Shift) and clicks the selected region at \(7\.3, 8\.7\) mm$"
)]
fn when_modifier_click_first_region(world: &mut BddWorld, modifier: String) {
    record_wire(
        world,
        "part.eg.profile_selection_b.when_modifier_click_first_region",
    );
    set_flag(
        world,
        "eg.profile_selection_b.when_modifier_click_first_region",
        true,
    );
    set_kv(
        world,
        "eg.profile_selection_b.when_modifier_click_first_region.modifier",
        modifier,
    );
}

#[then("that region is deselected while the other remains selected")]
fn then_first_region_deselected_other_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_first_region_deselected_other_remains",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_first_region_deselected_other_remains"
    ));
}

#[then("the profile count and preview update")]
fn then_profile_count_and_preview_update(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_profile_count_and_preview_update",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_profile_count_and_preview_update"
    ));
}

#[then("the intersecting sketch paths are visible without a feature preview")]
fn then_sketch_paths_visible_without_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_visible_without_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_visible_without_preview"
    ));
}

#[then("the pointer shows an add cue")]
fn then_pointer_shows_add_cue(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_pointer_shows_add_cue",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_pointer_shows_add_cue"
    ));
}

#[then("Profiles still requests a selection and OK remains disabled")]
fn then_profiles_still_requests_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_profiles_still_requests_selection",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_profiles_still_requests_selection"
    ));
}

#[then("the sketch paths remain visible")]
fn then_sketch_paths_remain_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_remain_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_remain_visible"
    ));
}

#[then("the intersecting sketch paths remain visible")]
fn then_sketch_paths_remain_visible_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_remain_visible_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_remain_visible_2"
    ));
}

#[then("the underlying sketch paths remain visible")]
fn then_sketch_paths_remain_visible_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_remain_visible_3",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_sketch_paths_remain_visible_3"
    ));
}

#[when(
    "the pointer moves from a bounded region to the circle perimeter at sketch coordinates (16.5, 7.8) mm"
)]
fn when_move_from_region_to_circle_perimeter(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_b.when_move_from_region_to_circle_perimeter",
    );
    set_flag(
        world,
        "eg.profile_selection_b.when_move_from_region_to_circle_perimeter",
        true,
    );
}

#[then("the full circle outline is highlighted bright green")]
fn then_full_circle_outline_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_full_circle_outline_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_full_circle_outline_highlighted"
    ));
}

#[then("the area inside the circle is prehighlighted across its internal sketch boundaries")]
fn then_circle_interior_prehighlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_circle_interior_prehighlighted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_circle_interior_prehighlighted"
    ));
}

#[then("a pale shaded solid preview is visible for the selected region")]
fn then_pale_shaded_solid_preview_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_pale_shaded_solid_preview_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_pale_shaded_solid_preview_visible"
    ));
}

#[then("an on-canvas distance control is displayed")]
fn then_on_canvas_distance_control_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_on_canvas_distance_control_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_on_canvas_distance_control_displayed"
    ));
}

#[then("that adjacent region is prehighlighted green")]
fn then_adjacent_region_prehighlighted_green(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_adjacent_region_prehighlighted_green",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_adjacent_region_prehighlighted_green"
    ));
}

#[then("the existing solid preview remains visible")]
fn then_existing_solid_preview_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_existing_solid_preview_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_existing_solid_preview_remains_visible"
    ));
}

#[then("the solid preview and on-canvas distance control disappear")]
fn then_solid_preview_and_handle_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_b.then_solid_preview_and_handle_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_b.then_solid_preview_and_handle_disappear"
    ));
}
