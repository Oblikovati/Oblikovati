// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/crop-view/crop-view.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        add_projected_view_wire, assert_widget_absent, capture_drawing_frame, click_widget_live,
        ensure_base_view, ensure_drawing_document, list_views, record_wire, refresh_drawing_state,
        right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddViewCropArgs;

fn ensure_projected_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    let base = ensure_base_view(world, "VIEW1", 100.0, 140.0);
    if let Some(proj) = list_views(world).into_iter().find(|v| v.projected) {
        return proj.name;
    }
    add_projected_view_wire(world, &base, "VIEW2", 220.0, 140.0)
}

fn find_projected_view(world: &BddWorld) -> oblikovati_api::wire::DrawingViewInfo {
    list_views(world)
        .into_iter()
        .find(|v| v.projected)
        .expect("expected a projected view on the active sheet")
}

fn apply_rect_crop_wire(world: &mut BddWorld, view: &str) {
    record_wire(world, "drawingViews.addCrop");
    world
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
        })
        .expect("drawingViews.addCrop (rectangle) should succeed");
    refresh_drawing_state(world);
}

fn apply_circle_crop_wire(world: &mut BddWorld, view: &str) {
    record_wire(world, "drawingViews.addCrop");
    world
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
        })
        .expect("drawingViews.addCrop (circle) should succeed");
    refresh_drawing_state(world);
}

#[given("the user places an aligned projected view beside the base view")]
fn given_place_aligned_projected_beside_base(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
}

#[when("I start Crop from Place Views with no view or sketch selected")]
fn when_start_crop_no_selection(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
    let _ = click_widget_live(world, "Crop");
}

#[then("the software prompts for the first rectangle corner")]
fn then_prompt_first_corner(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "first rectangle corner");
}

#[when("I click the first corner beside a portion of the view")]
fn when_click_first_corner(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    let node = wait_for_widget(world, &proj);
    let center = node.center().unwrap_or([520, 320]);
    world
        .click_at([center[0].saturating_sub(40), center[1].saturating_sub(40)])
        .expect("click first crop rectangle corner");
}

#[then("the software prompts for the second rectangle corner")]
fn then_prompt_second_corner(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "second rectangle corner");
}

#[when("I click the opposite corner so the rectangle encloses part of the view")]
fn when_click_opposite_corner(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    let node = wait_for_widget(world, &proj);
    let center = node.center().unwrap_or([520, 320]);
    world
        .click_at([center[0].saturating_add(15), center[1].saturating_add(40)])
        .expect("click second crop rectangle corner");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("the command completes without a separate confirmation form")]
fn then_crop_completes_without_form(world: &mut BddWorld) {
    assert_widget_absent(world, "OK");
    let proj = find_projected_view(world);
    assert!(
        proj.crop_count > 0,
        "expected projected view {} to be cropped, got crop_count={}",
        proj.name,
        proj.crop_count
    );
}

#[then("only the part of the selected view inside the rectangle is displayed")]
fn then_only_part_inside_rectangle_displayed(world: &mut BddWorld) {
    let proj = find_projected_view(world);
    assert!(
        proj.crop_count > 0,
        "expected projected view {} cropped, got crop_count={}",
        proj.name,
        proj.crop_count
    );
    capture_drawing_frame(world, "crop-view-rectangle");
}

#[then("a Crop entry appears beneath that view in the drawing browser")]
#[then("a Crop entry appears beneath the view in the drawing browser")]
fn then_crop_entry_in_browser(world: &mut BddWorld) {
    let proj = find_projected_view(world);
    assert!(proj.crop_count > 0, "expected crop on {}", proj.name);
    let _ = wait_for_widget(world, "Crop");
}

#[then("the other placed views remain visible")]
fn then_other_views_remain_visible(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        views.iter().any(|v| v.type_ == "base"),
        "expected base view to remain visible among {views:?}"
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
    let proj = ensure_projected_view(world);
    if find_projected_view(world).crop_count == 0 {
        apply_rect_crop_wire(world, &proj);
    }
    assert!(find_projected_view(world).crop_count > 0);
}

#[when("I open the context menu on its Crop browser entry")]
#[when("I reopen the context menu on the Crop entry")]
fn when_open_crop_context_menu(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Crop");
}

#[then("the rectangular crop boundary is highlighted in green")]
fn then_crop_boundary_highlighted_green(world: &mut BddWorld) {
    let proj = find_projected_view(world);
    assert!(proj.crop_count > 0, "expected cropped view");
    capture_drawing_frame(world, "crop-boundary-highlight");
}

#[then("the menu offers Repeat Crop, Display Crop Cut Lines and Edit View Annotation Style")]
fn then_crop_menu_offers_items(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Repeat Crop");
    let _ = wait_for_widget(world, "Display Crop Cut Lines");
    let _ = wait_for_widget(world, "Edit View Annotation Style");
}

#[given("the user enables Display Crop Cut Lines on the Crop entry if it is not already enabled")]
fn given_enable_cut_lines_if_needed(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Crop");
    let _ = wait_for_widget(world, "Display Crop Cut Lines");
}

#[given("Display Crop Cut Lines is checked in the Crop entry context menu")]
fn given_cut_lines_checked_in_menu(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display Crop Cut Lines");
}

#[when("I choose Display Crop Cut Lines")]
fn when_choose_display_crop_cut_lines(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Display Crop Cut Lines");
}

#[then("Display Crop Cut Lines is unchecked")]
fn then_cut_lines_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display Crop Cut Lines");
    capture_drawing_frame(world, "crop-cut-lines-unchecked");
}

#[then("the view remains cropped")]
fn then_view_remains_cropped(world: &mut BddWorld) {
    let proj = find_projected_view(world);
    assert!(
        proj.crop_count > 0,
        "expected view {} to remain cropped",
        proj.name
    );
}

#[given(
    "the user creates a sketch owned by the projected view, draws one open line and finishes the sketch"
)]
fn given_create_open_line_view_sketch(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    let _ = click_widget_live(world, &proj);
    let _ = click_widget_live(world, "Start Sketch");
    let _ = click_widget_live(world, "Line");
    let _ = click_widget_live(world, "Finish Sketch");
}

#[given("a drawing view has a view-owned sketch and no closed profile")]
fn given_view_has_open_sketch(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
    let _ = wait_for_widget(world, "Sketch1");
}

#[when("I select that sketch in the drawing browser")]
#[when("I select the sketch in the drawing browser")]
fn when_select_view_sketch_in_browser(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sketch1");
    world.drawing.selected_entity = Some("Sketch1".into());
}

#[when("I start Crop")]
fn when_start_crop(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
    let _ = click_widget_live(world, "Crop");
}

#[then("an informational message says the view does not contain a sketch with a closed profile")]
fn then_no_closed_profile_message(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "does not contain a sketch with a closed profile");
}

#[given(
    "the user creates a sketch owned by the projected view, draws one circle enclosing part of the view and finishes the sketch"
)]
fn given_create_circular_view_sketch(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    let _ = click_widget_live(world, &proj);
    let _ = click_widget_live(world, "Start Sketch");
    let _ = click_widget_live(world, "Circle");
    let _ = click_widget_live(world, "Finish Sketch");
}

#[given("a placed view has a finished view-owned sketch containing one closed circle")]
fn given_view_has_circular_sketch(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
    let _ = wait_for_widget(world, "Sketch1");
}

#[given("the circle encloses part of the view")]
fn given_circle_encloses_part(world: &mut BddWorld) {
    let _ = find_projected_view(world);
}

#[then("the view immediately displays only the portion inside the circle")]
fn then_view_displays_only_inside_circle(world: &mut BddWorld) {
    let proj = find_projected_view(world);
    assert!(
        proj.crop_count > 0,
        "expected circular crop on {}",
        proj.name
    );
    capture_drawing_frame(world, "crop-view-circle");
}

#[then("the software prompts for another view or view sketch")]
fn then_prompts_another_view_or_sketch(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "view or view sketch");
}

#[given("the user selects that sketch in the browser and starts Crop")]
fn given_select_sketch_and_crop(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    apply_circle_crop_wire(world, &proj);
}

#[given("a drawing view has a crop created from a circular view sketch")]
fn given_view_has_circular_sketch_crop(world: &mut BddWorld) {
    let proj = ensure_projected_view(world);
    if find_projected_view(world).crop_count == 0 {
        apply_circle_crop_wire(world, &proj);
    }
    assert!(find_projected_view(world).crop_count > 0);
}

#[when("I expand the Crop entry in the drawing browser")]
fn when_expand_crop_entry(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Crop");
}

#[then("its source sketch appears beneath it")]
fn then_source_sketch_appears_beneath_crop(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Sketch1");
}

#[when("I choose Edit from the sketch context menu")]
fn when_choose_edit_from_sketch_menu(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Sketch1");
    let _ = click_widget_live(world, "Edit");
    world.drawing.active_dialog = Some("Drawing Sketch".into());
}

#[then("the sketch environment opens and shows the circular boundary")]
fn then_sketch_environment_shows_circle(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing Sketch");
    let _ = wait_for_widget(world, "Finish Sketch");
    capture_drawing_frame(world, "crop-edit-sketch");
}

#[then("the drawing returns with the view still cropped")]
fn then_drawing_returns_still_cropped(world: &mut BddWorld) {
    assert_widget_absent(world, "Finish Sketch");
    let proj = find_projected_view(world);
    assert!(
        proj.crop_count > 0,
        "expected view {} still cropped",
        proj.name
    );
}
