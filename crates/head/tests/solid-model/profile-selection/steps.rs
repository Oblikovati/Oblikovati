// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `solid-model/profile-selection/profile-selection.feature`.
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use setup::{
    assert_sketch_visible, click_extrude_clear, click_mm, click_mm_with_modifier,
    expected_loop_regions, first_hover_region, hover_mm, hover_triangles, last_perimeter,
    open_extrude_awaiting_profiles, parse_target_mm, set_expected_loop_regions,
    set_first_hover_region, set_last_perimeter, solid_preview_triangles,
};

#[given("a visible finished sketch has two intersecting rectangles and an intersecting circle")]
fn visible_intersecting_sketch(world: &mut ApplicationWorld) {
    assert!(world.state().active_sketch.is_none());
    assert_sketch_visible(world);
}

#[given("Extrude is awaiting profile selection with no profiles selected")]
fn extrude_awaiting_no_profiles(world: &mut ApplicationWorld) {
    open_extrude_awaiting_profiles(world);
    assert!(solid_preview_triangles(world).is_empty());
}

#[when("the pointer hovers inside the region at sketch coordinates (7.3, 8.7) mm")]
#[when(
    "the pointer moves inside the unselected bounded region at sketch coordinates (7.3, 8.7) mm"
)]
fn hover_first_region(world: &mut ApplicationWorld) {
    hover_mm(world, 7.3, 8.7);
    let hover = world
        .state()
        .extrude_profile_hover
        .expect("hover state at (7.3, 8.7) mm");
    assert_eq!(hover.regions.len(), 1);
    assert!(!hover.is_loop);
    set_first_hover_region(Some(hover.regions[0]));
}

#[then("that bounded region is filled with the hover highlight")]
#[then("the region has a green prehighlight fill bounded by the intersecting paths")]
fn region_filled_with_hover_highlight(world: &mut ApplicationWorld) {
    let tris = hover_triangles(world);
    assert!(
        !tris.is_empty(),
        "expected green hover prehighlight triangles"
    );
    let hover = world.state().extrude_profile_hover.expect("active hover");
    assert_eq!(hover.regions.len(), 1);
    assert!(!hover.is_loop);
}

#[then("neighboring regions remain unhighlighted")]
#[then("the other regions are not filled by that prehighlight")]
fn neighboring_regions_unhighlighted(world: &mut ApplicationWorld) {
    let tris = hover_triangles(world);
    assert!(!tris.is_empty());
    // Region shared by Rect 1 ([0, 1] x [0, 1.27]) and Circle ((1.05, 0.78), r = 0.6)
    // outside Rect 2 lies strictly inside x in [0.45, 1.0] and y in [0.18, 1.27] cm.
    assert!(
        tris.iter()
            .flat_map(|tri| tri.positions)
            .all(|p| p[0] >= 0.44 && p[0] <= 1.01 && p[1] >= 0.17 && p[1] <= 1.28),
        "expected hover fill bounded to the hovered region"
    );
}

#[when("the pointer moves inside the adjacent region at sketch coordinates (9, 3.1) mm")]
#[when("the pointer moves into the adjacent bounded region at sketch coordinates (9, 3.1) mm")]
#[when("the pointer moves inside the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
fn hover_adjacent_region(world: &mut ApplicationWorld) {
    hover_mm(world, 9.0, 3.1);
}

#[then("the hover highlight moves to that region")]
#[then("the first region loses its prehighlight and the adjacent region receives it")]
fn hover_moved_to_adjacent_region(world: &mut ApplicationWorld) {
    let hover = world.state().extrude_profile_hover.expect("adjacent hover");
    assert_eq!(hover.regions.len(), 1);
    assert_ne!(Some(hover.regions[0]), first_hover_region());
    let tris = hover_triangles(world);
    assert!(!tris.is_empty());
    assert!(
        tris.iter()
            .flat_map(|tri| tri.positions)
            .all(|p| p[1] <= 0.65),
        "expected hover fill moved into adjacent lower region"
    );
}

#[then("no profile is added by hovering")]
#[then("no feature preview is committed by the hover")]
fn no_profile_added_by_hover(world: &mut ApplicationWorld) {
    assert!(world.state().extrude_draft_preview.is_none());
    assert!(solid_preview_triangles(world).is_empty());
    assert!(!world.run_is_enabled("OK"));
}

#[when(
    "the user clicks the region shared by the first rectangle and circle at sketch coordinates (7.3, 8.7) mm"
)]
fn click_first_shared_region(world: &mut ApplicationWorld) {
    click_mm(world, 7.3, 8.7);
}

#[then("Profiles shows 1 Profile and a preview is shown for that region")]
fn profiles_shows_one_and_preview(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "1Profile");
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("1 profile preview");
    assert!(draft.additional_profiles.is_empty());
    assert!(!solid_preview_triangles(world).is_empty());
    assert!(world.run_is_enabled("OK"));
}

#[when("the user clicks the same selected region again without a modifier")]
fn click_same_region_again(world: &mut ApplicationWorld) {
    click_mm(world, 7.3, 8.7);
}

#[then("Profiles still shows 1 Profile")]
fn profiles_still_one(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "1Profile");
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("still 1 profile");
    assert!(draft.additional_profiles.is_empty());
}

#[when("the user clicks the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
#[when("the user clicks the adjacent region")]
fn click_adjacent_region(world: &mut ApplicationWorld) {
    click_mm(world, 9.0, 3.1);
}

#[then("Profiles shows 2 Profiles and the preview includes both regions")]
#[then("Profiles shows 2 Profiles and the shaded preview includes both selected regions")]
fn profiles_shows_two_and_preview(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "2Profiles");
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("2 profiles preview");
    assert_eq!(draft.additional_profiles.len(), 1);
    assert_ne!(draft.profile, draft.additional_profiles[0]);
    let tris = solid_preview_triangles(world);
    assert!(!tris.is_empty());
    let has_upper = tris
        .iter()
        .flat_map(|tri| tri.positions)
        .any(|p| p[1] > 0.7);
    let has_lower = tris
        .iter()
        .flat_map(|tri| tri.positions)
        .any(|p| p[1] < 0.5);
    assert!(
        has_upper && has_lower,
        "expected preview to include both regions"
    );
    assert!(world.run_is_enabled("OK"));
}

#[when(regex = r"^the pointer hovers the (.+) perimeter at sketch coordinates (\([^)]+\)) mm$")]
fn hover_loop_perimeter(world: &mut ApplicationWorld, _loop_name: String, target: String) {
    let coords = parse_target_mm(&target);
    set_last_perimeter(coords);
    hover_mm(world, coords[0], coords[1]);
}

#[then("the loop outline and its enclosed area show the hover highlight")]
fn loop_outline_and_area_highlighted(world: &mut ApplicationWorld) {
    let hover = world
        .state()
        .extrude_profile_hover
        .expect("loop hover state");
    assert!(
        hover.is_loop,
        "expected loop perimeter hover, got {hover:?}"
    );
    assert!(
        hover.regions.len() >= 2,
        "expected multiple enclosed regions, got {:?}",
        hover.regions
    );
    set_expected_loop_regions(hover.regions.len());
    assert!(!hover_triangles(world).is_empty());
}

#[then("the status prompt offers to add regions within the loop")]
fn status_prompt_offers_loop_add(world: &mut ApplicationWorld) {
    world.expect_text("Click to add regions within the loop");
}

#[when("the user clicks that perimeter")]
fn click_last_perimeter(world: &mut ApplicationWorld) {
    let [x, y] = last_perimeter();
    click_mm(world, x, y);
}

#[then("the regions enclosed by that loop are selected together")]
fn loop_regions_selected_together(world: &mut ApplicationWorld) {
    let expected = expected_loop_regions();
    assert!(expected >= 2);
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("loop regions preview");
    assert_eq!(draft.additional_profiles.len() + 1, expected);
}

#[then("the profile count and preview reflect the selected regions")]
fn profile_count_and_preview_reflect_loop(world: &mut ApplicationWorld) {
    let expected = expected_loop_regions();
    world.run_in_window("Extrude", &format!("{expected}Profiles"));
    assert!(!solid_preview_triangles(world).is_empty());
    assert!(world.run_is_enabled("OK"));
}

#[given(
    "the user selects the bounded region at sketch coordinates (7.3, 8.7) mm in an active Extrude"
)]
fn select_first_region_in_active_extrude(world: &mut ApplicationWorld) {
    open_extrude_awaiting_profiles(world);
    click_mm(world, 7.3, 8.7);
    profiles_shows_one_and_preview(world);
}

#[when("the user clicks the clear control on Profiles")]
fn click_clear_on_profiles(world: &mut ApplicationWorld) {
    click_extrude_clear(world);
}

#[then("Profiles requests a selection again")]
fn profiles_requests_selection_again(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "SelectProfile");
}

#[then("the extrusion preview disappears and OK is disabled")]
fn preview_disappears_and_ok_disabled(world: &mut ApplicationWorld) {
    assert!(world.state().extrude_draft_preview.is_none());
    assert!(solid_preview_triangles(world).is_empty());
    assert!(!world.run_is_enabled("OK"));
}

#[given(
    "the regions at sketch coordinates (7.3, 8.7) mm and (9, 3.1) mm are selected in an active Extrude"
)]
fn two_regions_selected_in_active_extrude(world: &mut ApplicationWorld) {
    open_extrude_awaiting_profiles(world);
    click_mm(world, 7.3, 8.7);
    click_mm(world, 9.0, 3.1);
    profiles_shows_two_and_preview(world);
}

#[when(
    regex = r"^the user holds (Ctrl|Shift) and clicks the selected region at \(7\.3, 8\.7\) mm$"
)]
fn modifier_click_first_region(world: &mut ApplicationWorld, modifier: String) {
    click_mm_with_modifier(world, 7.3, 8.7, &modifier);
}

#[then("that region is deselected while the other remains selected")]
fn first_region_deselected_other_remains(world: &mut ApplicationWorld) {
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("remaining region preview");
    assert!(draft.additional_profiles.is_empty());
    let tris = solid_preview_triangles(world);
    assert!(!tris.is_empty());
    assert!(
        tris.iter()
            .flat_map(|tri| tri.positions)
            .all(|p| p[1] <= 0.65),
        "expected remaining preview to be only the lower region"
    );
}

#[then("the profile count and preview update")]
fn profile_count_and_preview_update(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "1Profile");
    assert!(!solid_preview_triangles(world).is_empty());
    assert!(world.run_is_enabled("OK"));
}

#[then("the intersecting sketch paths are visible without a feature preview")]
fn sketch_paths_visible_without_preview(world: &mut ApplicationWorld) {
    assert_sketch_visible(world);
    assert!(solid_preview_triangles(world).is_empty());
    assert!(world.state().extrude_draft_preview.is_none());
}

#[then("the pointer shows an add cue")]
fn pointer_shows_add_cue(world: &mut ApplicationWorld) {
    let hover = world
        .state()
        .extrude_profile_hover
        .expect("hover state for add cue");
    assert!(!hover.regions.is_empty());
}

#[then("Profiles still requests a selection and OK remains disabled")]
fn profiles_still_requests_selection(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "SelectProfile");
    assert!(!world.run_is_enabled("OK"));
}

#[then("the sketch paths remain visible")]
#[then("the intersecting sketch paths remain visible")]
#[then("the underlying sketch paths remain visible")]
fn sketch_paths_remain_visible(world: &mut ApplicationWorld) {
    assert_sketch_visible(world);
}

#[when(
    "the pointer moves from a bounded region to the circle perimeter at sketch coordinates (16.5, 7.8) mm"
)]
fn move_from_region_to_circle_perimeter(world: &mut ApplicationWorld) {
    hover_mm(world, 7.3, 8.7);
    hover_mm(world, 16.5, 7.8);
}

#[then("the full circle outline is highlighted bright green")]
fn full_circle_outline_highlighted(world: &mut ApplicationWorld) {
    let hover = world
        .state()
        .extrude_profile_hover
        .expect("circle loop hover");
    assert!(hover.is_loop);
    assert!(hover.regions.len() >= 2);
}

#[then("the area inside the circle is prehighlighted across its internal sketch boundaries")]
fn circle_interior_prehighlighted(world: &mut ApplicationWorld) {
    let tris = hover_triangles(world);
    assert!(!tris.is_empty());
    let max_x = tris
        .iter()
        .flat_map(|tri| tri.positions)
        .map(|p| p[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let min_x = tris
        .iter()
        .flat_map(|tri| tri.positions)
        .map(|p| p[0])
        .fold(f32::INFINITY, f32::min);
    assert!(
        min_x < 0.6 && max_x > 1.5,
        "expected full circle interior spanned, got x in [{min_x}, {max_x}]"
    );
}

#[then("a pale shaded solid preview is visible for the selected region")]
fn pale_shaded_solid_preview_visible(world: &mut ApplicationWorld) {
    assert!(!solid_preview_triangles(world).is_empty());
}

#[then("an on-canvas distance control is displayed")]
fn on_canvas_distance_control_displayed(world: &mut ApplicationWorld) {
    assert!(world.state().extrude_handle.is_some());
}

#[then("that adjacent region is prehighlighted green")]
fn adjacent_region_prehighlighted_green(world: &mut ApplicationWorld) {
    let tris = hover_triangles(world);
    assert!(!tris.is_empty());
    let hover = world.state().extrude_profile_hover.expect("adjacent hover");
    assert_eq!(hover.regions.len(), 1);
}

#[then("the existing solid preview remains visible")]
fn existing_solid_preview_remains_visible(world: &mut ApplicationWorld) {
    assert!(!solid_preview_triangles(world).is_empty());
}

#[then("the solid preview and on-canvas distance control disappear")]
fn solid_preview_and_handle_disappear(world: &mut ApplicationWorld) {
    assert!(solid_preview_triangles(world).is_empty());
    assert!(world.state().extrude_draft_preview.is_none());
    assert!(world.state().extrude_handle.is_none());
}
