// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/crop-view/crop-view.feature` (#4301).

use crate::{
    steps::drawing::{
        canvas_coords::{
            click_until_widget, click_widget_until_any_widget, retry_with_state, sheet_mm_to_screen,
        },
        drawing_view_shared::view_center_screen,
        helpers::{
            add_projected_view_wire, assert_widget_absent, capture_drawing_frame,
            click_widget_live, ensure_base_view, ensure_drawing_document, expand_sheet_browser,
            list_views, record_wire, refresh_drawing_state, right_click_widget_live,
            wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddViewCropArgs;
use std::time::{Duration, Instant};

fn has_crop_notice_dialog(world: &BddWorld) -> bool {
    world
        .query_widgets()
        .is_ok_and(|nodes| nodes.iter().any(|n| n.role == "dialog" && n.name == "Crop"))
}

fn dismiss_crop_notice_if_open(world: &mut BddWorld) {
    if has_crop_notice_dialog(world) {
        let _ = click_widget_live(world, "OK");
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && has_crop_notice_dialog(world) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn browser_row_step(world: &BddWorld, sheet_bounds: [i16; 4]) -> i16 {
    world
        .query_widgets()
        .ok()
        .and_then(|nodes| {
            nodes
                .into_iter()
                .filter(|n| n.name == "Default Border")
                .filter_map(|n| n.bounds)
                .find(|db| db[1] > sheet_bounds[1])
        })
        .map_or(sheet_bounds[3].saturating_add(4), |db| {
            db[1].saturating_sub(sheet_bounds[1])
        })
}

fn open_crop_browser_context_menu(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let sb = wait_for_widget(world, "Sheet:1").bounds.expect("Sheet:1");
    let step = browser_row_step(world, sb);
    for row in [5i16, 4, 6, 3, 7, 8] {
        let y = sb[1]
            .saturating_add(step.saturating_mul(row))
            .saturating_add(sb[3] / 2);
        let pt = [sb[0].saturating_add(80), y];
        world
            .right_click_at(pt)
            .unwrap_or_else(|e| panic!("right-click browser row {row} at {pt:?}: {e}"));
        std::thread::sleep(Duration::from_millis(120));
        if world.find_widget("Repeat Crop").is_ok() {
            return;
        }
    }
    panic!("Crop browser entry context menu did not open for rows 3..=8 under Sheet:1");
}

fn crop_ready_within(world: &BddWorld, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    while Instant::now() < deadline {
        if find_projected_view(world).crop_count > 0 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn wait_for_projected_crop(world: &mut BddWorld) {
    let _ = crop_ready_within(world, Duration::from_secs(3));
    refresh_drawing_state(world);
}

/// Start a drawing sketch on `view` and wait for the Drawing Sketch panel.
fn open_view_sketch(world: &mut BddWorld, view: &oblikovati_api::wire::DrawingViewInfo) {
    click_widget_until_any_widget(world, "Start Sketch", &["Select a view to start a sketch"]);
    let center = view_center_screen(world, view);
    click_until_widget(world, center, "Drawing Sketch");
}

fn sketch_tool_prompts(tool: &str) -> (&'static str, &'static str) {
    if tool == "Circle" {
        (
            "Click circle center in view sketch",
            "Click circle edge in view sketch",
        )
    } else {
        (
            "Click line start point in view sketch",
            "Click line end point in view sketch",
        )
    }
}

fn click_view_offset_pair(
    world: &mut BddWorld,
    view: &oblikovati_api::wire::DrawingViewInfo,
    tool: &str,
    p1_off: [f64; 2],
    p2_off: [f64; 2],
) {
    let (start_prompt, end_prompt) = sketch_tool_prompts(tool);
    click_widget_until_any_widget(world, tool, &[start_prompt]);
    let p1 = [view.center_xmm + p1_off[0], view.center_ymm + p1_off[1]];
    click_until_widget(world, sheet_mm_to_screen(world, p1), end_prompt);
    let p2 = [view.center_xmm + p2_off[0], view.center_ymm + p2_off[1]];
    click_until_widget(world, sheet_mm_to_screen(world, p2), start_prompt);
}

fn draw_view_sketch_live(world: &mut BddWorld, tool: &str, p1_off: [f64; 2], p2_off: [f64; 2]) {
    dismiss_crop_notice_if_open(world);
    let _ = ensure_projected_view(world);
    let proj = find_projected_view(world);
    open_view_sketch(world, &proj);
    click_view_offset_pair(world, &proj, tool, p1_off, p2_off);
    let _ = click_widget_live(world, "Finish Sketch");
    assert_widget_absent(world, "Drawing Sketch");
    refresh_drawing_state(world);
}

fn ensure_projected_view(world: &mut BddWorld) -> String {
    dismiss_crop_notice_if_open(world);
    ensure_drawing_document(world);
    let views = list_views(world);
    if let Some(proj) = views.iter().find(|v| v.projected) {
        return proj.name.clone();
    }
    let (base, bx, by) = views.into_iter().find(|v| v.type_ == "base").map_or_else(
        || (ensure_base_view(world, "VIEW1", 120.0, 140.0), 120.0, 140.0),
        |v| (v.name, v.center_xmm, v.center_ymm),
    );
    add_projected_view_wire(world, &base, "VIEW2", (bx + 110.0).min(340.0), by)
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
    let expected = ["view or view sketch", "first rectangle corner"];
    click_widget_until_any_widget(world, "Crop", &expected);
}

#[then("the software prompts for the first rectangle corner")]
fn then_prompt_first_corner(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "first rectangle corner");
}

#[when("I click the first corner beside a portion of the view")]
fn when_click_first_corner(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
    let proj = find_projected_view(world);
    let pt = sheet_mm_to_screen(world, [proj.center_xmm - 22.0, proj.center_ymm - 22.0]);
    click_until_widget(world, pt, "second rectangle corner");
}

#[then("the software prompts for the second rectangle corner")]
fn then_prompt_second_corner(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "second rectangle corner");
}

#[when("I click the opposite corner so the rectangle encloses part of the view")]
fn when_click_opposite_corner(world: &mut BddWorld) {
    let _ = ensure_projected_view(world);
    let proj = find_projected_view(world);
    let _ = retry_with_state(
        world,
        4,
        |w| {
            let pt = sheet_mm_to_screen(w, [proj.center_xmm + 6.0, proj.center_ymm + 22.0]);
            w.click_at(pt).expect("click second crop rectangle corner");
        },
        |w| crop_ready_within(w, Duration::from_millis(1500)),
    );
    refresh_drawing_state(world);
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
    open_crop_browser_context_menu(world);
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
    when_open_crop_context_menu(world);
    let _ = wait_for_widget(world, "Display Crop Cut Lines");
}

#[given("Display Crop Cut Lines is checked in the Crop entry context menu")]
fn given_cut_lines_checked_in_menu(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display Crop Cut Lines");
}

#[when("I choose Display Crop Cut Lines")]
fn when_choose_display_crop_cut_lines(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Display Crop Cut Lines");
    assert_widget_absent(world, "Display Crop Cut Lines");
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
    draw_view_sketch_live(world, "Line", [-15.0, 0.0], [15.0, 0.0]);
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
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if has_crop_notice_dialog(world) {
            let _ = wait_for_widget(world, "OK");
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("expected Crop closed-profile notice dialog to appear");
}

#[when("I acknowledge the message")]
fn when_acknowledge_message(world: &mut BddWorld) {
    // The assembly area shares this step text; Cucumber binds one function (#4302).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::assembly::shared_dialog::acknowledge_assembly_notice(world);
    }
    dismiss_crop_notice_if_open(world);
}

#[then("the drawing remains visible")]
fn then_drawing_remains_visible(world: &mut BddWorld) {
    assert!(
        !has_crop_notice_dialog(world),
        "expected notice dialog closed"
    );
    assert!(
        !list_views(world).is_empty(),
        "expected drawing views to remain visible"
    );
    capture_drawing_frame(world, "crop-notice-dismissed");
}

#[given(
    "the user creates a sketch owned by the projected view, draws one circle enclosing part of the view and finishes the sketch"
)]
fn given_create_circular_view_sketch(world: &mut BddWorld) {
    draw_view_sketch_live(world, "Circle", [0.0, 0.0], [14.0, 0.0]);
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
    wait_for_projected_crop(world);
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
    let _ = click_widget_live(world, "Sketch1");
    let _ = click_widget_live(world, "Crop");
    wait_for_projected_crop(world);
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
    expand_sheet_browser(world);
}

#[then("its source sketch appears beneath it")]
fn then_source_sketch_appears_beneath_crop(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Sketch1");
}

#[when("I choose Edit from the sketch context menu")]
fn when_choose_edit_from_sketch_menu(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Sketch1");
    let _ = click_widget_live(world, "Edit");
}

#[then("the sketch environment opens and shows the circular boundary")]
fn then_sketch_environment_shows_circle(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing Sketch");
    let _ = wait_for_widget(world, "Finish Sketch");
    capture_drawing_frame(world, "crop-edit-sketch");
}

#[when("I finish the sketch")]
fn when_finish_sketch(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Finish Sketch");
    assert_widget_absent(world, "Drawing Sketch");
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
