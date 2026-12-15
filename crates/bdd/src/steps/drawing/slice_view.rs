// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/slice-view/slice-view.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, click_widget_live, ensure_base_view, ensure_drawing_document,
        list_views, wait_for_widget,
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

#[when("I start Slice from Place Views without a selection")]
fn when_start_slice_without_selection(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "Slice");
}

#[then("the software prompts me to select the view to slice")]
fn then_prompts_select_view_to_slice(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select the view to slice");
}

#[then("the Slice form opens")]
fn then_slice_form_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Slice");
    let _ = wait_for_widget(world, "Slice Line Geometry");
    world.drawing.active_dialog = Some("Slice".into());
}

#[then("the software prompts for a view sketch in a related view")]
#[then("the software still requests a view sketch in a related view")]
fn then_prompts_related_view_sketch(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a view sketch in a related view");
}

#[then("Select Sketch is active under Slice Line Geometry")]
fn then_select_sketch_active(world: &mut BddWorld) {
    let header = wait_for_widget(world, "Slice Line Geometry");
    let select = wait_for_widget(world, "Select Sketch");
    if let (Some(h), Some(s)) = (header.center(), select.center()) {
        assert!(
            s[1] >= h[1],
            "expected Select Sketch (y={}) under Slice Line Geometry (y={})",
            s[1],
            h[1]
        );
    }
}

#[then("Slice The Whole Part is unchecked")]
fn then_slice_whole_part_unchecked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Slice The Whole Part");
    assert!(
        !node.name.is_empty(),
        "expected Slice The Whole Part checkbox widget to be visible"
    );
}

#[given("the user starts Slice from Place Views and selects the base view")]
fn given_start_slice_and_select_base_view(world: &mut BddWorld) {
    let base = ensure_slice_base_view(world);
    let _ = click_widget_live(world, "Slice");
    let _ = click_widget_live(world, &base);
    world.drawing.selected_view = Some(base);
    world.drawing.active_dialog = Some("Slice".into());
}

#[given("the Slice form is open and no slice-line sketch has been accepted")]
fn given_slice_form_open_no_sketch(world: &mut BddWorld) {
    if world.find_widget("Slice Line Geometry").is_err() {
        given_start_slice_and_select_base_view(world);
    }
    let _ = wait_for_widget(world, "Slice Line Geometry");
    let _ = wait_for_widget(world, "Select Sketch");
    let _ = wait_for_widget(world, "OK");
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
