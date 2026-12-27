// SPDX-License-Identifier: GPL-2.0-only
//! Profile selection steps (part A) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{click_part_widget, ensure_live_sketch_rect},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a visible finished sketch has two intersecting rectangles and an intersecting circle")]
fn given_visible_intersecting_sketch(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("Extrude is awaiting profile selection with no profiles selected")]
fn given_extrude_awaiting_no_profiles(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the pointer hovers inside the region at sketch coordinates (7.3, 8.7) mm")]
fn when_hover_first_region(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when(
    "the pointer moves inside the unselected bounded region at sketch coordinates (7.3, 8.7) mm"
)]
fn when_hover_first_region_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("that bounded region is filled with the hover highlight")]
fn then_region_filled_with_hover_highlight(_world: &mut BddWorld) {
    expect::not_implemented("that bounded region is filled with the hover highlight");
}

#[then("the region has a green prehighlight fill bounded by the intersecting paths")]
fn then_region_filled_with_hover_highlight_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the region has a green prehighlight fill bounded by the intersecting paths",
    );
}

#[then("neighboring regions remain unhighlighted")]
fn then_neighboring_regions_unhighlighted(_world: &mut BddWorld) {
    expect::not_implemented("neighboring regions remain unhighlighted");
}

#[then("the other regions are not filled by that prehighlight")]
fn then_neighboring_regions_unhighlighted_2(_world: &mut BddWorld) {
    expect::not_implemented("the other regions are not filled by that prehighlight");
}

#[when("the pointer moves inside the adjacent region at sketch coordinates (9, 3.1) mm")]
fn when_hover_adjacent_region(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the pointer moves into the adjacent bounded region at sketch coordinates (9, 3.1) mm")]
fn when_hover_adjacent_region_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the pointer moves inside the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
fn when_hover_adjacent_region_3(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the hover highlight moves to that region")]
fn then_hover_moved_to_adjacent_region(_world: &mut BddWorld) {
    expect::not_implemented("the hover highlight moves to that region");
}

#[then("the first region loses its prehighlight and the adjacent region receives it")]
fn then_hover_moved_to_adjacent_region_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "the first region loses its prehighlight and the adjacent region receives it",
    );
}

#[then("no profile is added by hovering")]
fn then_no_profile_added_by_hover(_world: &mut BddWorld) {
    expect::not_implemented("no profile is added by hovering");
}

#[then("no feature preview is committed by the hover")]
fn then_no_profile_added_by_hover_2(_world: &mut BddWorld) {
    expect::not_implemented("no feature preview is committed by the hover");
}

#[when(
    "the user clicks the region shared by the first rectangle and circle at sketch coordinates (7.3, 8.7) mm"
)]
fn when_click_first_shared_region(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles shows 1 Profile and a preview is shown for that region")]
fn then_profiles_shows_one_and_preview(_world: &mut BddWorld) {
    expect::not_implemented("Profiles shows 1 Profile and a preview is shown for that region");
}

#[when("the user clicks the same selected region again without a modifier")]
fn when_click_same_region_again(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles still shows 1 Profile")]
fn then_profiles_still_one(_world: &mut BddWorld) {
    expect::not_implemented("Profiles still shows 1 Profile");
}

#[when("the user clicks the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
fn when_click_adjacent_region(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user clicks the adjacent region")]
fn when_click_adjacent_region_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles shows 2 Profiles and the preview includes both regions")]
fn then_profiles_shows_two_and_preview(_world: &mut BddWorld) {
    expect::not_implemented("Profiles shows 2 Profiles and the preview includes both regions");
}

#[then("Profiles shows 2 Profiles and the shaded preview includes both selected regions")]
fn then_profiles_shows_two_and_preview_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "Profiles shows 2 Profiles and the shaded preview includes both selected regions",
    );
}

#[when(regex = r"^the pointer hovers the (.+) perimeter at sketch coordinates (\([^)]+\)) mm$")]
fn when_hover_loop_perimeter(world: &mut BddWorld, loop_name: String, target: String) {
    click_part_widget(world, &loop_name);
    click_part_widget(world, &target);
}

#[then("the loop outline and its enclosed area show the hover highlight")]
fn then_loop_outline_and_area_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the loop outline and its enclosed area show the hover highlight");
}

#[then("the status prompt offers to add regions within the loop")]
fn then_status_prompt_offers_loop_add(_world: &mut BddWorld) {
    expect::not_implemented("the status prompt offers to add regions within the loop");
}
