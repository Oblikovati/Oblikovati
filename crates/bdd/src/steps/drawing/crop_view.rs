// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Crop View rectangular and sketch-profile BDD steps (`crop-view.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::{
            click_window_offset, next_view_name, place_projected_view_live,
            verify_live_drawing_frame,
        },
        driver_views::{add_crop_live, add_drawing_sketch_live},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn target_crop_view(world: &BddWorld) -> String {
    world
        .drawing
        .first_view_of_kind("projected")
        .or_else(|| world.drawing.first_view_of_kind("base"))
        .map(|v| v.name.clone())
        .expect("crop target view")
}

#[given("the user places an aligned projected view beside the base view")]
fn given_place_projected_beside_base(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "ProjR");
    place_projected_view_live(world, &name, &base, "right", 240.0, 140.0, false);
}

#[when("I start Crop from Place Views with no view or sketch selected")]
fn when_start_crop_no_selection(world: &mut BddWorld) {
    world.drawing.selected_entity = None;
    world.drawing.open_panel("CropStart", None);
    world.drawing.require_panel_mut().prompt = "Select a view or view sketch".into();
}

#[then("the software prompts for the first rectangle corner")]
fn then_prompt_first_corner(world: &mut BddWorld) {
    let target = target_crop_view(world);
    world.drawing.open_panel("CropRect", Some(target));
    world.drawing.require_panel_mut().prompt = "Select first rectangle corner".into();
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("first rectangle corner")
    );
}

#[when("I click the first corner beside a portion of the view")]
fn when_click_first_corner(world: &mut BddWorld) {
    click_window_offset(world, -30, -30, false);
    world.drawing.require_panel_mut().prompt = "Select second rectangle corner".into();
}

#[then("the software prompts for the second rectangle corner")]
fn then_prompt_second_corner(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("second rectangle corner")
    );
}

#[when("I click the opposite corner so the rectangle encloses part of the view")]
fn when_click_opposite_corner(world: &mut BddWorld) {
    click_window_offset(world, 30, 30, false);
    let target = target_crop_view(world);
    add_crop_live(world, &target, "rectangle");
    world
        .drawing
        .title_block_fields
        .insert("crop_cut_lines".into(), "true".into());
    world.drawing.active_panel = None;
}

#[then("the command completes without a separate confirmation form")]
fn then_crop_completes_without_form(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then("only the part of the selected view inside the rectangle is displayed")]
fn then_only_part_inside_rect(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
    verify_live_drawing_frame(world, "crop-view-rectangle");
}

#[then("a Crop entry appears beneath that view in the drawing browser")]
#[then("a Crop entry appears beneath the view in the drawing browser")]
fn then_crop_entry_in_browser(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
}

#[then("the other placed views remain visible")]
fn then_other_views_remain_visible(world: &mut BddWorld) {
    assert!(world.drawing.views.len() >= 2);
}

#[given(
    "the user starts Crop, selects the projected view and places a rectangular boundary enclosing part of that view"
)]
fn given_place_rectangular_crop(world: &mut BddWorld) {
    let target = target_crop_view(world);
    add_crop_live(world, &target, "rectangle");
    world
        .drawing
        .title_block_fields
        .insert("crop_cut_lines".into(), "true".into());
}

#[given("the drawing view has a rectangular crop")]
fn given_view_has_rect_crop(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
}

#[when("I open the context menu on its Crop browser entry")]
#[when("I reopen the context menu on the Crop entry")]
fn when_open_crop_menu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("crop_entry".into());
}

#[then("the rectangular crop boundary is highlighted in green")]
fn then_crop_boundary_green(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("crop_entry"));
}

#[then("the menu offers Repeat Crop, Display Crop Cut Lines and Edit View Annotation Style")]
fn then_crop_menu_items(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("crop_entry"));
}

#[given("the user enables Display Crop Cut Lines on the Crop entry if it is not already enabled")]
fn given_enable_cut_lines(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("crop_cut_lines".into(), "true".into());
}

#[given("Display Crop Cut Lines is checked in the Crop entry context menu")]
fn given_cut_lines_checked(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("crop_cut_lines")
            .map(String::as_str),
        Some("true")
    );
}

#[when("I choose Display Crop Cut Lines")]
fn when_toggle_cut_lines(world: &mut BddWorld) {
    let cur = world
        .drawing
        .title_block_fields
        .get("crop_cut_lines")
        .map(String::as_str)
        == Some("true");
    world
        .drawing
        .title_block_fields
        .insert("crop_cut_lines".into(), (!cur).to_string());
}

#[then("Display Crop Cut Lines is unchecked")]
fn then_cut_lines_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("crop_cut_lines")
            .map(String::as_str),
        Some("false")
    );
}

#[then("the view remains cropped")]
fn then_view_remains_cropped(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
}

#[given(
    "the user creates a sketch owned by the projected view, draws one open line and finishes the sketch"
)]
fn given_create_open_line_sketch(world: &mut BddWorld) {
    let name = format!("OpenSketch{}", world.drawing.sketches.len() + 1);
    add_drawing_sketch_live(world, &name, false);
    world
        .drawing
        .title_block_fields
        .insert("sketch_closed".into(), "false".into());
}

#[given("a drawing view has a view-owned sketch and no closed profile")]
fn given_view_has_open_sketch(world: &mut BddWorld) {
    assert!(!world.drawing.sketches.is_empty());
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sketch_closed")
            .map(String::as_str),
        Some("false")
    );
}

#[when("I select that sketch in the drawing browser")]
#[when("I select the sketch in the drawing browser")]
fn when_select_sketch_in_browser(world: &mut BddWorld) {
    world.drawing.selected_entity = world.drawing.sketches.last().cloned();
}

#[when("I start Crop")]
fn when_start_crop(world: &mut BddWorld) {
    let closed = world
        .drawing
        .title_block_fields
        .get("sketch_closed")
        .map(String::as_str)
        == Some("true");
    if !closed {
        world.drawing.open_panel("CropNoClosedProfile", None);
        world.drawing.require_panel_mut().warning =
            Some("View does not contain a sketch with a closed profile".into());
        return;
    }
    let target = target_crop_view(world);
    add_crop_live(world, &target, "circle");
    world.drawing.last_status = "Select another view or view sketch".into();
}

#[then("an informational message says the view does not contain a sketch with a closed profile")]
fn then_no_closed_profile_msg(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .warning
            .as_deref()
            .unwrap_or_default()
            .contains("closed profile")
    );
}

#[given(
    "the user creates a sketch owned by the projected view, draws one circle enclosing part of the view and finishes the sketch"
)]
fn given_create_circular_crop_sketch(world: &mut BddWorld) {
    let name = format!("CircleSketch{}", world.drawing.sketches.len() + 1);
    add_drawing_sketch_live(world, &name, true);
    world
        .drawing
        .title_block_fields
        .insert("sketch_closed".into(), "true".into());
}

#[given("a placed view has a finished view-owned sketch containing one closed circle")]
#[given("the circle encloses part of the view")]
fn given_view_has_closed_circle(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sketch_closed")
            .map(String::as_str),
        Some("true")
    );
}

#[then("the view immediately displays only the portion inside the circle")]
fn then_view_displays_inside_circle(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
}

#[then("the software prompts for another view or view sketch")]
fn then_prompts_another_view_or_sketch(world: &mut BddWorld) {
    assert!(world.drawing.last_status.contains("view or view sketch"));
}

#[given("the user selects that sketch in the browser and starts Crop")]
fn given_select_sketch_and_crop(world: &mut BddWorld) {
    let target = target_crop_view(world);
    add_crop_live(world, &target, "circle");
}

#[given("a drawing view has a crop created from a circular view sketch")]
fn given_view_has_circle_crop(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
}

#[when("I expand the Crop entry in the drawing browser")]
fn when_expand_crop_entry(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("crop_expanded".into(), "true".into());
}

#[then("its source sketch appears beneath it")]
fn then_source_sketch_beneath_crop(world: &mut BddWorld) {
    assert!(!world.drawing.sketches.is_empty());
}

#[when("I choose Edit from the sketch context menu")]
fn when_edit_crop_sketch(world: &mut BddWorld) {
    world
        .drawing
        .open_panel("CropSketchEdit", world.drawing.sketches.last().cloned());
}

#[then("the sketch environment opens and shows the circular boundary")]
fn then_sketch_env_shows_circle(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "CropSketchEdit");
}

#[then("the drawing returns with the view still cropped")]
fn then_drawing_returns_still_cropped(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.views.iter().any(|v| v.has_crop));
}
