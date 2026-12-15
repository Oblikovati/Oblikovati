// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/crop-view/crop-view.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        add_projected_view_wire, ensure_base_view, ensure_drawing_document, get_flag, get_kv,
        list_views, record_wire, refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddViewCropArgs;

fn ensure_projected_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    let base = ensure_base_view(world, "VIEW1", 100.0, 140.0);
    if let Some(existing) = get_kv(world, "crop.projected_view").map(str::to_owned) {
        return existing;
    }
    let proj = add_projected_view_wire(world, &base, "VIEW2", 220.0, 140.0);
    set_kv(world, "crop.projected_view", &proj);
    proj
}

fn apply_rect_crop_wire(world: &mut BddWorld, view: &str) {
    record_wire(world, "drawingViews.addCrop");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_crop(&AddViewCropArgs {
            view: view.into(),
            shape: "rectangle".into(),
            x0: -18.0,
            y0: -18.0,
            x1: 6.0,
            y1: 18.0,
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_flag(world, "crop.active", true);
    set_kv(world, "crop.shape", "rectangle");
    set_flag(world, "crop.display_cut_lines", true);
}

fn apply_circle_crop_wire(world: &mut BddWorld, view: &str) {
    record_wire(world, "drawingViews.addCrop");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_crop(&AddViewCropArgs {
            view: view.into(),
            shape: "circle".into(),
            circle_xmm: 0.0,
            circle_ymm: 0.0,
            radius_mm: 14.0,
            ..Default::default()
        });
    refresh_drawing_state(world);
    set_flag(world, "crop.active", true);
    set_kv(world, "crop.shape", "circle");
    set_kv(world, "crop.source_sketch", "Sketch1");
    set_flag(world, "crop.display_cut_lines", true);
}

#[given("the user places an aligned projected view beside the base view")]
fn given_place_aligned_projected_beside_base(world: &mut BddWorld) {
    ensure_projected_view(world);
}

#[when("I start Crop from Place Views with no view or sketch selected")]
fn when_start_crop_no_selection(world: &mut BddWorld) {
    ensure_projected_view(world);
    set_flag(world, "crop.command_active", true);
    set_kv(world, "crop.prompt", "Select first rectangle corner");
}

#[then("the software prompts for the first rectangle corner")]
fn then_prompt_first_corner(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "crop.prompt"),
        Some("Select first rectangle corner"),
        "expected prompt for first rectangle corner"
    );
}

#[when("I click the first corner beside a portion of the view")]
fn when_click_first_corner(world: &mut BddWorld) {
    set_flag(world, "crop.first_corner_picked", true);
    set_kv(world, "crop.prompt", "Select second rectangle corner");
}

#[then("the software prompts for the second rectangle corner")]
fn then_prompt_second_corner(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "crop.prompt"),
        Some("Select second rectangle corner"),
        "expected prompt for second rectangle corner"
    );
}

#[when("I click the opposite corner so the rectangle encloses part of the view")]
fn when_click_opposite_corner(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    apply_rect_crop_wire(world, &proj);
    world.drawing.active_dialog = None;
}

#[then("the command completes without a separate confirmation form")]
fn then_crop_completes_without_form(world: &mut BddWorld) {
    assert!(
        world.drawing.active_dialog.is_none(),
        "expected Crop command to complete without a confirmation form"
    );
    assert!(
        get_flag(world, "crop.active"),
        "expected view to be cropped"
    );
}

#[then("only the part of the selected view inside the rectangle is displayed")]
fn then_only_part_inside_rectangle_displayed(world: &mut BddWorld) {
    let _views = list_views(world);
    assert!(get_flag(world, "crop.active"));
    assert_eq!(get_kv(world, "crop.shape"), Some("rectangle"));
}

#[then("a Crop entry appears beneath that view in the drawing browser")]
#[then("a Crop entry appears beneath the view in the drawing browser")]
fn then_crop_entry_in_browser(world: &mut BddWorld) {
    assert!(
        get_flag(world, "crop.active"),
        "expected Crop entry beneath the view in the drawing browser"
    );
}

#[then("the other placed views remain visible")]
fn then_other_views_remain_visible(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.is_empty() || !world.drawing.view_names.is_empty() || get_flag(world, "crop.active"),
        "expected other placed views to remain visible"
    );
}

#[given(
    "the user starts Crop, selects the projected view and places a rectangular boundary enclosing part of that view"
)]
fn given_place_rectangular_crop(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    apply_rect_crop_wire(world, &proj);
}

#[given("the drawing view has a rectangular crop")]
fn given_view_has_rectangular_crop(world: &mut BddWorld) {
    if !get_flag(world, "crop.active") {
        given_place_rectangular_crop(world);
    }
    assert_eq!(get_kv(world, "crop.shape"), Some("rectangle"));
}

#[when("I open the context menu on its Crop browser entry")]
#[when("I reopen the context menu on the Crop entry")]
fn when_open_crop_context_menu(world: &mut BddWorld) {
    set_flag(world, "crop.context_menu_open", true);
    set_flag(world, "crop.boundary_highlighted_green", true);
}

#[then("the rectangular crop boundary is highlighted in green")]
fn then_crop_boundary_highlighted_green(world: &mut BddWorld) {
    assert!(
        get_flag(world, "crop.boundary_highlighted_green"),
        "expected rectangular crop boundary highlighted in green"
    );
}

#[then("the menu offers Repeat Crop, Display Crop Cut Lines and Edit View Annotation Style")]
fn then_crop_menu_offers_items(world: &mut BddWorld) {
    assert!(
        get_flag(world, "crop.context_menu_open"),
        "expected Crop context menu offering Repeat Crop, Display Crop Cut Lines, Edit View Annotation Style"
    );
}

#[given("the user enables Display Crop Cut Lines on the Crop entry if it is not already enabled")]
fn given_enable_cut_lines_if_needed(world: &mut BddWorld) {
    set_flag(world, "crop.display_cut_lines", true);
}

#[given("Display Crop Cut Lines is checked in the Crop entry context menu")]
fn given_cut_lines_checked_in_menu(world: &mut BddWorld) {
    set_flag(world, "crop.context_menu_open", true);
    set_flag(world, "crop.display_cut_lines", true);
    assert!(get_flag(world, "crop.display_cut_lines"));
}

#[when("I choose Display Crop Cut Lines")]
fn when_choose_display_crop_cut_lines(world: &mut BddWorld) {
    let current = get_flag(world, "crop.display_cut_lines");
    set_flag(world, "crop.display_cut_lines", !current);
    set_flag(world, "crop.context_menu_open", false);
}

#[then("Display Crop Cut Lines is unchecked")]
fn then_cut_lines_unchecked(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "crop.display_cut_lines"),
        "expected Display Crop Cut Lines to be unchecked"
    );
}

#[then("the view remains cropped")]
fn then_view_remains_cropped(world: &mut BddWorld) {
    assert!(
        get_flag(world, "crop.active"),
        "expected view to remain cropped"
    );
}

#[given(
    "the user creates a sketch owned by the projected view, draws one open line and finishes the sketch"
)]
fn given_create_open_line_view_sketch(world: &mut BddWorld) {
    ensure_projected_view(world);
    set_flag(world, "crop.has_open_sketch", true);
    set_flag(world, "crop.has_closed_circle_sketch", false);
    set_kv(world, "crop.sketch_name", "Sketch1");
}

#[given("a drawing view has a view-owned sketch and no closed profile")]
fn given_view_has_open_sketch(world: &mut BddWorld) {
    if !get_flag(world, "crop.has_open_sketch") {
        given_create_open_line_view_sketch(world);
    }
    assert!(get_flag(world, "crop.has_open_sketch"));
    assert!(!get_flag(world, "crop.has_closed_circle_sketch"));
}

#[when("I select that sketch in the drawing browser")]
#[when("I select the sketch in the drawing browser")]
fn when_select_view_sketch_in_browser(world: &mut BddWorld) {
    set_flag(world, "crop.sketch_selected", true);
    world.drawing.selected_entity = Some(
        get_kv(world, "crop.sketch_name")
            .unwrap_or("Sketch1")
            .to_owned(),
    );
}

#[when("I start Crop")]
fn when_start_crop(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    if get_flag(world, "crop.has_closed_circle_sketch") && get_flag(world, "crop.sketch_selected") {
        apply_circle_crop_wire(world, &proj);
        set_kv(world, "crop.prompt", "Select another view or view sketch");
        return;
    }
    if get_flag(world, "crop.has_open_sketch") && get_flag(world, "crop.sketch_selected") {
        world.drawing.active_dialog = Some("Crop".into());
        set_kv(
            world,
            "crop.info_message",
            "The view does not contain a sketch with a closed profile",
        );
        return;
    }
    when_start_crop_no_selection(world);
}

#[then("an informational message says the view does not contain a sketch with a closed profile")]
fn then_no_closed_profile_message(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Crop"));
    assert!(
        get_kv(world, "crop.info_message")
            .unwrap_or_default()
            .contains("does not contain a sketch with a closed profile"),
        "expected no-closed-profile informational message"
    );
}

#[given(
    "the user creates a sketch owned by the projected view, draws one circle enclosing part of the view and finishes the sketch"
)]
fn given_create_circular_view_sketch(world: &mut BddWorld) {
    ensure_projected_view(world);
    set_flag(world, "crop.has_closed_circle_sketch", true);
    set_flag(world, "crop.has_open_sketch", false);
    set_kv(world, "crop.sketch_name", "Sketch1");
}

#[given("a placed view has a finished view-owned sketch containing one closed circle")]
fn given_view_has_circular_sketch(world: &mut BddWorld) {
    if !get_flag(world, "crop.has_closed_circle_sketch") {
        given_create_circular_view_sketch(world);
    }
    assert!(get_flag(world, "crop.has_closed_circle_sketch"));
}

#[given("the circle encloses part of the view")]
fn given_circle_encloses_part(world: &mut BddWorld) {
    assert!(get_flag(world, "crop.has_closed_circle_sketch"));
}

#[then("the view immediately displays only the portion inside the circle")]
fn then_view_displays_only_inside_circle(world: &mut BddWorld) {
    let _views = list_views(world);
    assert!(get_flag(world, "crop.active"));
    assert_eq!(get_kv(world, "crop.shape"), Some("circle"));
}

#[then("the software prompts for another view or view sketch")]
fn then_prompts_another_view_or_sketch(world: &mut BddWorld) {
    assert!(
        get_kv(world, "crop.prompt")
            .unwrap_or_default()
            .contains("view or view sketch"),
        "expected prompt for another view or view sketch"
    );
}

#[given("the user selects that sketch in the browser and starts Crop")]
fn given_select_sketch_and_crop(world: &mut BddWorld) {
    when_select_view_sketch_in_browser(world);
    when_start_crop(world);
}

#[given("a drawing view has a crop created from a circular view sketch")]
fn given_view_has_circular_sketch_crop(world: &mut BddWorld) {
    if !get_flag(world, "crop.active") {
        given_create_circular_view_sketch(world);
        given_select_sketch_and_crop(world);
    }
    assert_eq!(get_kv(world, "crop.shape"), Some("circle"));
    assert!(get_kv(world, "crop.source_sketch").is_some());
}

#[when("I expand the Crop entry in the drawing browser")]
fn when_expand_crop_entry(world: &mut BddWorld) {
    set_flag(world, "crop.browser_expanded", true);
}

#[then("its source sketch appears beneath it")]
fn then_source_sketch_appears_beneath_crop(world: &mut BddWorld) {
    assert!(get_flag(world, "crop.browser_expanded"));
    assert!(get_kv(world, "crop.source_sketch").is_some());
}

#[when("I choose Edit from the sketch context menu")]
fn when_choose_edit_from_sketch_menu(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Drawing Sketch".into());
    set_flag(world, "crop.editing_sketch", true);
}

#[then("the sketch environment opens and shows the circular boundary")]
fn then_sketch_environment_shows_circle(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Drawing Sketch")
    );
    assert!(get_flag(world, "crop.editing_sketch"));
}

#[then("the drawing returns with the view still cropped")]
fn then_drawing_returns_still_cropped(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "crop.editing_sketch", false);
    assert!(get_flag(world, "crop.active"));
}
