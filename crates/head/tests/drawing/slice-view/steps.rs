// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/slice-view/slice-view.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::DRAWING_VIEW_BASE;
use oblikovati_model::drawing::DrawingBaseViewDefinition;

pub(in super::super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if window_geometry("Slice").is_some() {
        click_label_in_window(world, "Slice", label);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    false
}

fn base_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .rev()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .cloned()
        .unwrap_or_else(|| panic!("base view: expected placed on active sheet"))
}

fn view_center_px(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let proj = active_projection(world);
    let [a, b] = proj
        .view_bounds_mm
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("view {name:?}: expected projected bounds"));
    sheet_mm_to_pixels(world, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

#[when("I start Slice from Place Views without a selection")]
fn when_start_slice_without_selection(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Slice");
    world.pump(Vec::new());
}

#[then("the software prompts me to select the view to slice")]
fn then_prompts_select_view_to_slice(world: &mut ApplicationWorld) {
    world.expect_text("Select the view to slice");
}

#[then("the Slice form opens")]
fn then_slice_form_opens(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Slice").is_some(),
        "expected Slice form window to open"
    );
    world.expect_text("Slice Line Geometry");
}

#[then("the software prompts for a view sketch in a related view")]
#[then("the software still requests a view sketch in a related view")]
fn then_prompts_related_view_sketch(world: &mut ApplicationWorld) {
    world.expect_text("Select a view sketch in a related view");
}

#[then("Select Sketch is active under Slice Line Geometry")]
fn then_select_sketch_active(world: &mut ApplicationWorld) {
    let (pos, size) =
        window_geometry("Slice").unwrap_or_else(|| panic!("Slice form: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let header_y = world.run("Slice Line Geometry").center()[1];
    let select_run = world.run("Select Sketch").clone();
    assert!(
        select_run.center()[1] > header_y
            && select_run.center()[0] >= pos[0]
            && select_run.center()[0] <= max[0],
        "expected Select Sketch under Slice Line Geometry in Slice window"
    );
    assert!(
        world.run_is_enabled("Select Sketch"),
        "expected Select Sketch control to be enabled"
    );
    assert!(
        world.row_accented_beside("Select Sketch", "Slice Line Geometry"),
        "expected Select Sketch to be visually active/selected"
    );
}

#[then("Slice The Whole Part is unchecked")]
fn then_slice_whole_part_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Slice The Whole Part");
    assert!(
        !world.checked("Slice The Whole Part"),
        "expected Slice The Whole Part checkbox to be unchecked"
    );
}

#[given("the user starts Slice from Place Views and selects the base view")]
fn given_start_slice_and_select_base_view(world: &mut ApplicationWorld) {
    when_start_slice_without_selection(world);
    let base = base_view(world);
    let px = view_center_px(world, &base.name);
    click_wayland(world, px);
    world.pump(Vec::new());
}

#[given("the Slice form is open and no slice-line sketch has been accepted")]
fn given_slice_form_open_no_sketch(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Slice").is_some(),
        "expected Slice form to be open"
    );
    world.expect_text("Select Sketch");
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK to be disabled before a slice-line sketch is accepted"
    );
}

#[then("no Slice entry is added to the selected view")]
fn then_no_slice_entry_added(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(
        base.slices.is_empty(),
        "expected no Slice entries on view {:?}, found {:?}",
        base.name,
        base.slices
    );
    world.expect_no_text("Slice1");
}

#[when("I enable Slice The Whole Part")]
fn when_enable_slice_whole_part(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Slice", "Slice The Whole Part");
    world.pump(Vec::new());
    assert!(
        world.checked("Slice The Whole Part"),
        "expected Slice The Whole Part checkbox to become checked"
    );
}
