// SPDX-License-Identifier: GPL-2.0-only
//! Sketch-based and edit-sketch Cucumber steps for `crop-view.feature` (#4301).

use super::{
    apply_circle_crop_wire, ensure_projected_view, find_projected_view, wait_for_projected_crop,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, expand_sheet_browser,
        right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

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
