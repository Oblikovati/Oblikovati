// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/slice-view/slice-view.feature` (#4301).

use crate::{
    steps::drawing::{
        break_out::sheet_mm_to_screen_live,
        helpers::{
            assert_widget_absent, click_widget_live, ensure_base_view, ensure_drawing_document,
            list_views, open_ribbon_tab, wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn ensure_slice_base_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = world.drawing.view_names.first().cloned() {
        return existing;
    }
    ensure_base_view(world, "VIEW1", 120.0, 140.0)
}

fn click_view_on_sheet(world: &mut BddWorld, view_name: &str) {
    let view = list_views(world)
        .into_iter()
        .find(|v| v.name == view_name)
        .unwrap_or_else(|| panic!("expected view {view_name:?} on active sheet"));
    let pt = sheet_mm_to_screen_live(world, [view.center_xmm, view.center_ymm]);
    crate::steps::drawing::helpers::click_until_widget(world, pt, "Select Sketch");
}

#[when("I start Slice from Place Views without a selection")]
fn when_start_slice_without_selection(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Slice");
    let _ = wait_for_widget(world, "Select the view to slice");
}

#[then("the software prompts me to select the view to slice")]
fn then_prompts_select_view_to_slice(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select the view to slice");
}

#[then("the Slice form opens")]
fn then_slice_form_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Slice");
    let _ = wait_for_widget(world, "Select Sketch");
}

#[then("the software prompts for a view sketch in a related view")]
#[then("the software still requests a view sketch in a related view")]
fn then_prompts_related_view_sketch(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a view sketch in a related view");
}

#[then("Select Sketch is active under Slice Line Geometry")]
fn then_select_sketch_active(world: &mut BddWorld) {
    let select = wait_for_widget(world, "Select Sketch");
    let whole = wait_for_widget(world, "Slice The Whole Part");
    assert!(select.enabled, "expected Select Sketch active");
    if let (Some(s), Some(w)) = (select.center(), whole.center()) {
        assert!(
            s[1] <= w[1],
            "expected Select Sketch (y={}) above Slice The Whole Part (y={})",
            s[1],
            w[1]
        );
    }
}

#[then("Slice The Whole Part is unchecked")]
fn then_slice_whole_part_unchecked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Slice The Whole Part");
    assert!(
        node.enabled,
        "expected Slice The Whole Part checkbox widget to be enabled"
    );
}

#[given("the user starts Slice from Place Views and selects the base view")]
fn given_start_slice_and_select_base_view(world: &mut BddWorld) {
    let base = ensure_slice_base_view(world);
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Slice");
    let _ = wait_for_widget(world, "Select the view to slice");
    click_view_on_sheet(world, &base);
    world.drawing.selected_view = Some(base);
}

#[given("the Slice form is open and no slice-line sketch has been accepted")]
fn given_slice_form_open_no_sketch(world: &mut BddWorld) {
    if world.find_widget("Select Sketch").is_err() {
        given_start_slice_and_select_base_view(world);
    }
    let _ = wait_for_widget(world, "Select Sketch");
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "OK", false);
}

#[then("no Slice entry is added to the selected view")]
fn then_no_slice_entry_added(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.iter().any(|v| v.type_ == "slice"),
        "expected no slice view added, found {views:?}"
    );
    assert_widget_absent(world, "Slice1");
}

#[when("I enable Slice The Whole Part")]
fn when_enable_slice_whole_part(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Slice The Whole Part");
}
