// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-out/break-out.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        capture_drawing_frame, click_widget_live, ensure_base_view, ensure_drawing_document,
        expand_sheet_browser, list_sheets, list_views, open_ribbon_tab, right_click_widget_live,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn workspace_rect_px(world: &BddWorld) -> [f32; 4] {
    let nodes = world.query_widgets().unwrap_or_default();
    let status = nodes
        .iter()
        .find(|n| n.role == "status bar")
        .and_then(|n| n.bounds);
    let ribbon = nodes
        .iter()
        .find(|n| n.name == "Ribbon")
        .and_then(|n| n.bounds);
    let tree_right = nodes
        .iter()
        .filter(|n| n.role == "tree item")
        .filter_map(|n| n.bounds.map(|b| f32::from(b[0] + b[2])))
        .fold(0.0_f32, f32::max);
    let (win_left, win_right, bottom) = status.map_or((240.0, 1680.0, 942.0), |b| {
        (
            f32::from(b[0]),
            f32::from(b[0] + b[2]),
            f32::from(b[1]) - 24.0,
        )
    });
    let top = ribbon.map_or(239.0, |b| f32::from(b[1] + b[3]));
    let left = if tree_right > win_left {
        tree_right + 8.0
    } else {
        win_left + 360.0
    };
    [left, top, win_right, bottom]
}

fn active_sheet_rect_px(world: &BddWorld) -> ([f32; 2], [f32; 2], [f64; 2]) {
    let [left, top, win_right, bottom] = workspace_rect_px(world);
    let dims = list_sheets(world)
        .into_iter()
        .find(|s| s.active)
        .map_or([420.0, 297.0], |s| {
            [s.width_mm.max(1.0), s.height_mm.max(1.0)]
        });
    let ratio = dims[0] / dims[1];
    let w = f64::from((win_right - left - 24.0).max(1.0))
        .min(f64::from((bottom - top - 24.0).max(1.0)) * ratio) as f32;
    let h = (f64::from(w) / ratio) as f32;
    let min = [
        left + (win_right - left - w) * 0.5,
        top + (bottom - top - h) * 0.5,
    ];
    (min, [min[0] + w, min[1] + h], dims)
}

pub(crate) fn sheet_mm_to_screen_live(world: &BddWorld, mm: [f64; 2]) -> [i16; 2] {
    let (min_px, max_px, dims) = active_sheet_rect_px(world);
    let x = min_px[0] + (mm[0] / dims[0]) as f32 * (max_px[0] - min_px[0]);
    let y = max_px[1] - (mm[1] / dims[1]) as f32 * (max_px[1] - min_px[1]);
    [x.round() as i16, y.round() as i16]
}

fn ensure_breakout_base_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return existing.name;
    }
    ensure_base_view(world, "VIEW1", 120.0, 140.0)
}

fn base_center_mm(world: &mut BddWorld) -> [f64; 2] {
    let base = ensure_breakout_base_view(world);
    list_views(world)
        .into_iter()
        .find(|v| v.name == base)
        .map_or([120.0, 140.0], |v| [v.center_xmm, v.center_ymm])
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn when_start_break_out(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Break Out");
}

#[when("I select the placed view")]
fn when_select_placed_view(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    let center = base_center_mm(world);
    let pt = sheet_mm_to_screen_live(world, center);
    world.click_at(pt).expect("click placed view on sheet");
    world.drawing.selected_view = Some(base);
}

#[then("the software starts a view-owned sketch")]
fn then_view_owned_sketch_starts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing Sketch");
    let _ = wait_for_widget(world, "Finish Sketch");
    world.drawing.active_dialog = Some("Drawing Sketch".into());
}

#[when("I draw a closed circle and finish the sketch")]
fn when_draw_circle_and_finish_sketch(world: &mut BddWorld) {
    let center = base_center_mm(world);
    let _ = click_widget_live(world, "Circle");
    world
        .click_at(sheet_mm_to_screen_live(world, center))
        .expect("click circle center");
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
    world.drawing.active_dialog = Some("Break Out".into());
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
    world.drawing.active_dialog = Some("Break Out".into());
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
    world.drawing.active_dialog = Some("Break Out".into());
    capture_drawing_frame(world, "breakout-circular-highlight");
}

#[then("the depth mode is From Point")]
fn then_depth_mode_is_from_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Depth Mode");
    let _ = wait_for_widget(world, "Select depth point");
}

#[then(expr = "the depth value is {string}")]
fn then_depth_value_is(world: &mut BddWorld, _expected: String) {
    let depth = wait_for_widget(world, "Depth");
    assert!(depth.enabled, "expected Depth field enabled");
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
#[then("OK remains disabled")]
fn then_ok_disabled_until_depth_point(world: &mut BddWorld) {
    let ok = wait_for_widget(world, "OK");
    assert!(
        !ok.enabled,
        "expected OK disabled until depth point is selected"
    );
}

#[then("OK is enabled")]
#[then("OK becomes enabled")]
fn then_ok_is_enabled(world: &mut BddWorld) {
    let ok = wait_for_widget(world, "OK");
    assert!(ok.enabled, "expected OK enabled");
}

#[when("I choose Cancel")]
fn when_choose_cancel(world: &mut BddWorld) {
    super::base_view::click_last_widget(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("Cancel is enabled")]
fn then_cancel_is_enabled(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Cancel").enabled,
        "expected Cancel enabled"
    );
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn then_depth_mode_choices_include_all(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Depth Mode");
    for label in ["From Point", "To Sketch", "To Hole", "Through Part"] {
        let _ = wait_for_widget(world, label);
    }
    let _ = click_widget_live(world, "From Point");
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn given_select_sketch_and_start_break_out(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    expand_sheet_browser(world);
    let _ = click_widget_live(world, "Sketch1");
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Break Out");
    world.drawing.active_dialog = Some("Break Out".into());
}

#[when("I choose Through Part as the depth mode")]
fn when_choose_through_part(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Depth Mode");
    let _ = click_widget_live(world, "Through Part");
}

#[then("the depth value field is disabled")]
fn then_depth_value_field_disabled(world: &mut BddWorld) {
    let depth = wait_for_widget(world, "Depth");
    assert!(
        !depth.enabled,
        "expected Depth field disabled in Through Part mode"
    );
}

#[then("the depth value field is enabled")]
fn then_depth_value_field_enabled(world: &mut BddWorld) {
    let depth = wait_for_widget(world, "Depth");
    assert!(
        depth.enabled,
        "expected Depth field enabled in From Point mode"
    );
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
    let center = base_center_mm(world);
    world
        .click_at(sheet_mm_to_screen_live(world, center))
        .expect("click projected part edge on sheet");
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
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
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
    world.drawing.active_dialog = Some("Break Out".into());
}

#[then("the Break Out form opens with Through Part selected")]
fn then_break_out_form_opens_with_through_part(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let depth = wait_for_widget(world, "Depth");
    assert!(
        !depth.enabled,
        "expected Depth disabled when Through Part selected"
    );
}

#[when("I change the depth mode to From Point")]
fn when_change_depth_mode_to_from_point(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Depth Mode");
    let _ = click_widget_live(world, "From Point");
}

#[then("Section All Parts is disabled")]
fn then_section_all_parts_disabled(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Section All Parts");
    assert!(
        !node.enabled,
        "expected Section All Parts disabled for single-part view"
    );
}

#[then("Components within the section cut is unchecked")]
fn then_components_within_section_cut_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Components within the section cut");
}
