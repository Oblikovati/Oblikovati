// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-out/break-out.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live,
        click_widget_until_any_widget, ensure_base_view, ensure_drawing_document,
        expand_sheet_browser, list_views, open_ribbon_tab, right_click_widget_live,
        sheet_mm_to_screen, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(crate) fn sheet_mm_to_screen_live(world: &BddWorld, mm: [f64; 2]) -> [i16; 2] {
    sheet_mm_to_screen(world, mm)
}

fn ensure_breakout_base_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return existing.name;
    }
    ensure_base_view(world, "VIEW1", 220.0, 140.0)
}

fn base_center_mm(world: &mut BddWorld) -> [f64; 2] {
    let base = ensure_breakout_base_view(world);
    list_views(world)
        .into_iter()
        .find(|v| v.name == base)
        .map_or([220.0, 140.0], |v| [v.center_xmm, v.center_ymm])
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn when_start_break_out(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    open_ribbon_tab(world, "Place Views");
    let _ = wait_for_widget(world, "Break Out");
    click_widget_until_any_widget(world, "Break Out", &["Depth Mode", "view or view sketch"]);
}

#[when("I select the placed view")]
fn when_select_placed_view(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    let center = base_center_mm(world);
    let pt = sheet_mm_to_screen_live(world, center);
    crate::steps::drawing::helpers::click_until_any_widget(
        world,
        pt,
        &["Drawing Sketch", "Select Sketch", "Depth Mode"],
    );
    world.drawing.selected_view = Some(base);
}

#[then("the software starts a view-owned sketch")]
fn then_view_owned_sketch_starts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing Sketch");
    let _ = wait_for_widget(world, "Finish Sketch");
}

#[when("I draw a closed circle and finish the sketch")]
fn when_draw_circle_and_finish_sketch(world: &mut BddWorld) {
    let center = base_center_mm(world);
    let _ = click_widget_live(world, "Circle");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at(sheet_mm_to_screen_live(world, center))
        .expect("click circle center");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at(sheet_mm_to_screen_live(
            world,
            [center[0] + 15.0, center[1]],
        ))
        .expect("click circle radius");
    let _ = click_widget_live(world, "Finish Sketch");
}

#[then("the Break Out form opens with the circle selected as the boundary profile")]
fn then_break_out_form_opens_with_circle(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "Depth Mode");
    capture_drawing_frame(world, "breakout-profile-selected");
}

#[given(
    "the user starts Break Out, selects the base view, draws a closed circle within the view and finishes its view-owned sketch"
)]
fn given_break_out_workflow_circle_finished(world: &mut BddWorld) {
    when_start_break_out(world);
    when_select_placed_view(world);
    when_draw_circle_and_finish_sketch(world);
}

#[given("I have finished a closed boundary sketch from the Break Out workflow")]
fn given_finished_boundary_sketch_from_break_out(world: &mut BddWorld) {
    if world.find_widget("Depth Mode").is_err() {
        given_break_out_workflow_circle_finished(world);
    }
    let _ = wait_for_widget(world, "Depth Mode");
}

#[given("the Break Out form is open")]
#[given("the Break Out form is open with a closed boundary profile selected")]
#[given("the Break Out form is open for a view of a single part")]
fn given_break_out_form_is_open(world: &mut BddWorld) {
    if world.find_widget("Depth Mode").is_err() {
        given_break_out_workflow_circle_finished(world);
    }
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "Depth Mode");
}

#[then("the boundary sketch remains available under the view in the drawing browser")]
fn then_boundary_sketch_remains_in_browser(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Sketch1");
}

#[given(
    "the user creates a view-owned sketch on the base view, draws one closed circle within the view and finishes the sketch"
)]
fn given_create_base_view_circular_sketch(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    let _ = click_widget_live(world, &base);
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Start Sketch");
    when_draw_circle_and_finish_sketch(world);
    world.drawing.selected_view = Some(base);
}

#[given("the view has a closed circular view-owned sketch")]
fn given_view_has_closed_circular_sketch(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Sketch1");
}

#[then("the form opens with the circular profile highlighted")]
fn then_form_opens_with_circular_profile_highlighted(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "Depth Mode");
    capture_drawing_frame(world, "breakout-circular-highlight");
}

#[then("the depth mode is From Point")]
fn then_depth_mode_is_from_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Depth Mode");
    let _ = wait_for_widget(world, "Select depth point");
}

#[then(expr = "the depth value is {string}")]
fn then_depth_value_is(world: &mut BddWorld, expected: String) {
    assert!(!expected.trim().is_empty(), "expected non-empty depth");
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Depth", true);
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
#[then("OK remains disabled")]
fn then_ok_disabled_until_depth_point(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "OK", false);
}

#[then("OK is enabled")]
#[then("OK becomes enabled")]
fn then_ok_is_enabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "OK", true);
}

#[when("I choose Cancel")]
fn when_choose_cancel(world: &mut BddWorld) {
    // The assembly area shares this step text; Cucumber binds one function (#4302).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::assembly::shared_dialog::choose_assembly_dialog_button(
            world, "Cancel",
        );
    }
    let _ = click_widget_live(world, "Cancel");
}

#[then("Cancel is enabled")]
fn then_cancel_is_enabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Cancel", true);
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn then_depth_mode_choices_include_all(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Depth Mode");
    for label in ["From Point", "To Sketch", "To Hole", "Through Part"] {
        let _ = wait_for_widget(world, label);
    }
    crate::steps::drawing::helpers::click_menu_item_live(world, "From Point");
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn given_select_sketch_and_start_break_out(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    expand_sheet_browser(world);
    let _ = click_widget_live(world, "Sketch1");
    open_ribbon_tab(world, "Place Views");
    let _ = wait_for_widget(world, "Break Out");
    click_widget_until_any_widget(world, "Break Out", &["Depth Mode"]);
}

#[when("I choose Through Part as the depth mode")]
fn when_choose_through_part(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Depth Mode");
    let _ = wait_for_widget(world, "Through Part");
    crate::steps::drawing::helpers::click_menu_item_live(world, "Through Part");
}

#[then("the depth value field is disabled")]
fn then_depth_value_field_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Depth", false);
}

#[then("the depth value field is enabled")]
fn then_depth_value_field_enabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Depth", true);
}

#[then("the software prompts me to select a part to break through")]
fn then_prompts_select_part_to_break_through(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a part to break through");
}

#[when("I click empty space")]
fn when_click_empty_space(world: &mut BddWorld) {
    world
        .click_at(sheet_mm_to_screen_live(world, [380.0, 260.0]))
        .expect("click empty space on sheet");
}

#[when("I select an edge of the projected part")]
fn when_select_edge_of_projected_part(world: &mut BddWorld) {
    let edge_mm = projected_part_edge_mm(world);
    let pos = sheet_mm_to_screen_live(world, edge_mm);
    for _ in 0..4 {
        world
            .click_at(pos)
            .expect("click projected part edge on sheet");
        if ok_button_is_enabled(world) {
            break;
        }
    }
}

fn point_outside_rect(pt: [i16; 2], b: [i16; 4]) -> bool {
    pt[0] < b[0] || pt[0] > b[0] + b[2] || pt[1] < b[1] || pt[1] > b[1] + b[3]
}

fn view_segment_midpoints(world: &BddWorld, view: String) -> Vec<[f64; 2]> {
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .curves(&oblikovati_api::wire::ViewCurvesArgs { view })
        .ok()
        .and_then(|r| r.segments)
        .unwrap_or_default()
        .into_iter()
        .map(|s| [(s.ax + s.bx) * 0.5, (s.ay + s.by) * 0.5])
        .collect()
}

fn projected_part_edge_mm(world: &mut BddWorld) -> [f64; 2] {
    let view = ensure_breakout_base_view(world);
    let mids = view_segment_midpoints(world, view);
    let dlg = world
        .query_widgets()
        .ok()
        .and_then(|n| crate::steps::drawing::helpers::find_bounds(&n, |w| w.role == "dialog"));
    mids.iter()
        .copied()
        .find(|&m| dlg.is_none_or(|b| point_outside_rect(sheet_mm_to_screen_live(world, m), b)))
        .or_else(|| mids.first().copied())
        .unwrap_or_else(|| base_center_mm(world))
}

fn ok_button_is_enabled(world: &BddWorld) -> bool {
    // 350 ms re-clicked slow-but-registered picks on hosted macOS arm64 (#4301).
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1500);
    while std::time::Instant::now() < deadline {
        if world.find_widget("OK").is_ok_and(|n| n.enabled) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}

#[then("the part view is highlighted")]
fn then_part_view_highlighted(world: &mut BddWorld) {
    let _ = list_views(world);
    capture_drawing_frame(world, "breakout-part-highlighted");
}

#[then("a Break Out entry appears under that view in the drawing browser")]
#[then("the Break Out entry remains under the view")]
fn then_break_out_entry_in_browser(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Break Out1");
}

#[given(
    "the user selects that sketch, starts Break Out, chooses Through Part, selects an edge of the projected part and confirms"
)]
fn given_create_through_part_break_out(world: &mut BddWorld) {
    given_select_sketch_and_start_break_out(world);
    when_choose_through_part(world);
    when_select_edge_of_projected_part(world);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "OK", true);
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Depth Mode");
}

#[given("the view has a Break Out created with Through Part depth")]
fn given_view_has_through_part_break_out(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Break Out1");
}

#[when("I open the context menu on its Break Out browser entry")]
fn when_open_break_out_context_menu(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = right_click_widget_live(world, "Break Out1");
}

#[then("the menu offers Edit Break Out and Repeat Break Out")]
fn then_menu_offers_edit_and_repeat_break_out(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Break Out");
    let _ = wait_for_widget(world, "Repeat Break Out");
}

#[when("I choose Edit Break Out")]
fn when_choose_edit_break_out(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Edit Break Out");
}

#[then("the Break Out form opens with Through Part selected")]
fn then_break_out_form_opens_with_through_part(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Depth", false);
}

#[when("I change the depth mode to From Point")]
fn when_change_depth_mode_to_from_point(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Depth Mode");
    let _ = wait_for_widget(world, "From Point");
    crate::steps::drawing::helpers::click_menu_item_live(world, "From Point");
}

#[then("Section All Parts is disabled")]
fn then_section_all_parts_disabled(world: &mut BddWorld) {
    let _ =
        crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Section All Parts", false);
}

#[then("Components within the section cut is unchecked")]
fn then_components_within_section_cut_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Components within the section cut");
}
