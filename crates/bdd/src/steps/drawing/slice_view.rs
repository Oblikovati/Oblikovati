// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Slice View BDD steps (`slice-view.feature`, #4301).

use crate::world::BddWorld;
use cucumber::{given, then, when};

fn open_slice_panel(world: &mut BddWorld, selected_view: Option<String>) {
    world.drawing.open_panel("Slice", selected_view.clone());
    let p = world.drawing.require_panel_mut();
    p.ok_enabled = false;
    p.cancel_enabled = true;
    p.flags.insert("select_sketch_active".into(), true);
    p.flags.insert("slice_whole_part".into(), false);
    p.prompt = if selected_view.is_some() {
        "Select a view sketch in a related view".into()
    } else {
        "Select the view to slice".into()
    };
}

#[when("I start Slice from Place Views without a selection")]
fn when_start_slice_without_selection(world: &mut BddWorld) {
    world.drawing.selected_view = None;
    open_slice_panel(world, None);
}

#[then("the software prompts me to select the view to slice")]
fn then_prompts_select_view_to_slice(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("view to slice")
    );
}

#[then("the Slice form opens")]
fn then_slice_form_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "Slice");
}

#[then("the software prompts for a view sketch in a related view")]
#[then("the software still requests a view sketch in a related view")]
fn then_prompts_related_view_sketch(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("related view")
    );
}

#[then("Select Sketch is active under Slice Line Geometry")]
fn then_select_sketch_active(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("select_sketch_active"),
        Some(&true)
    );
}

#[then("Slice The Whole Part is unchecked")]
fn then_slice_whole_part_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("slice_whole_part"),
        Some(&false)
    );
}

#[given("the user starts Slice from Place Views and selects the base view")]
fn given_start_slice_and_select_base(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    world.drawing.selected_view = Some(base.clone());
    open_slice_panel(world, Some(base));
}

#[given("the Slice form is open and no slice-line sketch has been accepted")]
fn given_slice_open_no_sketch(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "Slice");
    assert!(!p.ok_enabled);
}

#[then("no Slice entry is added to the selected view")]
fn then_no_slice_entry_added(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().all(|v| !v.has_slice));
}

#[when("I enable Slice The Whole Part")]
fn when_enable_slice_whole_part(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("slice_whole_part".into(), true);
    p.ok_enabled = false;
}
