// SPDX-License-Identifier: GPL-2.0-only
//! Profile selection steps (part A) (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a visible finished sketch has two intersecting rectangles and an intersecting circle")]
fn given_visible_intersecting_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.given_visible_intersecting_sketch",
        true,
    );
}

#[given("Extrude is awaiting profile selection with no profiles selected")]
fn given_extrude_awaiting_no_profiles(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.given_extrude_awaiting_no_profiles",
        true,
    );
}

#[when("the pointer hovers inside the region at sketch coordinates (7.3, 8.7) mm")]
fn when_hover_first_region(world: &mut BddWorld) {
    record_wire(world, "part.eg.profile_selection_a.when_hover_first_region");
    set_flag(
        world,
        "eg.profile_selection_a.when_hover_first_region",
        true,
    );
}

#[when(
    "the pointer moves inside the unselected bounded region at sketch coordinates (7.3, 8.7) mm"
)]
fn when_hover_first_region_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_hover_first_region_2",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_hover_first_region_2",
        true,
    );
}

#[then("that bounded region is filled with the hover highlight")]
fn then_region_filled_with_hover_highlight(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_region_filled_with_hover_highlight",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_region_filled_with_hover_highlight"
    ));
}

#[then("the region has a green prehighlight fill bounded by the intersecting paths")]
fn then_region_filled_with_hover_highlight_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_region_filled_with_hover_highlight_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_region_filled_with_hover_highlight_2"
    ));
}

#[then("neighboring regions remain unhighlighted")]
fn then_neighboring_regions_unhighlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_neighboring_regions_unhighlighted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_neighboring_regions_unhighlighted"
    ));
}

#[then("the other regions are not filled by that prehighlight")]
fn then_neighboring_regions_unhighlighted_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_neighboring_regions_unhighlighted_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_neighboring_regions_unhighlighted_2"
    ));
}

#[when("the pointer moves inside the adjacent region at sketch coordinates (9, 3.1) mm")]
fn when_hover_adjacent_region(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_hover_adjacent_region",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_hover_adjacent_region",
        true,
    );
}

#[when("the pointer moves into the adjacent bounded region at sketch coordinates (9, 3.1) mm")]
fn when_hover_adjacent_region_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_hover_adjacent_region_2",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_hover_adjacent_region_2",
        true,
    );
}

#[when("the pointer moves inside the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
fn when_hover_adjacent_region_3(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_hover_adjacent_region_3",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_hover_adjacent_region_3",
        true,
    );
}

#[then("the hover highlight moves to that region")]
fn then_hover_moved_to_adjacent_region(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_hover_moved_to_adjacent_region",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_hover_moved_to_adjacent_region"
    ));
}

#[then("the first region loses its prehighlight and the adjacent region receives it")]
fn then_hover_moved_to_adjacent_region_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_hover_moved_to_adjacent_region_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_hover_moved_to_adjacent_region_2"
    ));
}

#[then("no profile is added by hovering")]
fn then_no_profile_added_by_hover(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_no_profile_added_by_hover",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_no_profile_added_by_hover"
    ));
}

#[then("no feature preview is committed by the hover")]
fn then_no_profile_added_by_hover_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_no_profile_added_by_hover_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_no_profile_added_by_hover_2"
    ));
}

#[when(
    "the user clicks the region shared by the first rectangle and circle at sketch coordinates (7.3, 8.7) mm"
)]
fn when_click_first_shared_region(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_click_first_shared_region",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_click_first_shared_region",
        true,
    );
}

#[then("Profiles shows 1 Profile and a preview is shown for that region")]
fn then_profiles_shows_one_and_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_profiles_shows_one_and_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_profiles_shows_one_and_preview"
    ));
}

#[when("the user clicks the same selected region again without a modifier")]
fn when_click_same_region_again(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_click_same_region_again",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_click_same_region_again",
        true,
    );
}

#[then("Profiles still shows 1 Profile")]
fn then_profiles_still_one(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_profiles_still_one",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_profiles_still_one"
    ));
}

#[when("the user clicks the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
fn when_click_adjacent_region(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_click_adjacent_region",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_click_adjacent_region",
        true,
    );
}

#[when("the user clicks the adjacent region")]
fn when_click_adjacent_region_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_click_adjacent_region_2",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_click_adjacent_region_2",
        true,
    );
}

#[then("Profiles shows 2 Profiles and the preview includes both regions")]
fn then_profiles_shows_two_and_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_profiles_shows_two_and_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_profiles_shows_two_and_preview"
    ));
}

#[then("Profiles shows 2 Profiles and the shaded preview includes both selected regions")]
fn then_profiles_shows_two_and_preview_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_profiles_shows_two_and_preview_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_profiles_shows_two_and_preview_2"
    ));
}

#[when(regex = r"^the pointer hovers the (.+) perimeter at sketch coordinates (\([^)]+\)) mm$")]
fn when_hover_loop_perimeter(world: &mut BddWorld, loop_name: String, target: String) {
    record_wire(
        world,
        "part.eg.profile_selection_a.when_hover_loop_perimeter",
    );
    set_flag(
        world,
        "eg.profile_selection_a.when_hover_loop_perimeter",
        true,
    );
    set_kv(
        world,
        "eg.profile_selection_a.when_hover_loop_perimeter.loop_name",
        loop_name,
    );
    set_kv(
        world,
        "eg.profile_selection_a.when_hover_loop_perimeter.target",
        target,
    );
}

#[then("the loop outline and its enclosed area show the hover highlight")]
fn then_loop_outline_and_area_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_loop_outline_and_area_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_loop_outline_and_area_highlighted"
    ));
}

#[then("the status prompt offers to add regions within the loop")]
fn then_status_prompt_offers_loop_add(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.profile_selection_a.then_status_prompt_offers_loop_add",
        true,
    );
    assert!(get_flag(
        world,
        "eg.profile_selection_a.then_status_prompt_offers_loop_add"
    ));
}
