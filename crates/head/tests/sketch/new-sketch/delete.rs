// SPDX-License-Identifier: GPL-2.0-only
//! Browser sketch deletion and dependent-feature confirmation in `features/sketch/new-sketch`.
use super::super::super::{ApplicationWorld, diagnostics, workspace_layout::browser_feature};
use cucumber::{given, then, when};

const DELETE_SKETCH_WINDOW: &str = "Delete Sketch";

#[given("a part with a sketch that no feature uses")]
fn part_with_unused_sketch(world: &mut ApplicationWorld) {
    world.add_part();
    world.add_finished_sketch();
    let browser = world.state().browser.expect("expected a model browser");
    assert_eq!(browser.sketches.len(), 1);
    assert!(browser.sketches[0].consumed_by.is_none());
    world.expect_text("Sketch1");
}

#[when("the user right-clicks the sketch in the browser and chooses Delete")]
fn right_click_sketch_and_delete(world: &mut ApplicationWorld) {
    browser_feature::right_click_row(world, "Sketch1");
    browser_feature::choose_menu_row(world, "Delete");
    world.pump(Vec::new());
}

#[then("the sketch is removed from the browser and the viewport")]
fn sketch_removed_from_browser_and_viewport(world: &mut ApplicationWorld) {
    assert_eq!(world.browser_sketch_count(), 0);
    world.expect_no_text("Sketch1");
    let browser = world.state().browser.expect("expected a model browser");
    assert!(browser.sketches.is_empty());
}

#[then("Undo restores it")]
fn undo_restores_deleted_sketch(world: &mut ApplicationWorld) {
    world.undo();
    assert_eq!(world.browser_sketch_count(), 1);
    world.expect_text("Sketch1");
}

#[given("a part whose first extrusion consumes a sketch")]
fn part_with_extrusion_consuming_sketch(world: &mut ApplicationWorld) {
    browser_feature::open_extruded_part_for_face_sketch(world);
    let browser = world.state().browser.expect("expected a model browser");
    assert_eq!(browser.features.len(), 1);
    assert_eq!(browser.sketches.len(), 1);
    assert_eq!(
        browser.sketches[0].consumed_by,
        Some(browser.features[0].id)
    );
    if !world.shows(&browser.sketches[0].name) {
        browser_feature::click_branch_arrow(world, &browser.features[0].name);
    }
    world.expect_text(&browser.sketches[0].name);
}

#[when("the user deletes that sketch")]
fn delete_consumed_sketch(world: &mut ApplicationWorld) {
    let sketch_name = world
        .state()
        .browser
        .expect("expected a model browser")
        .sketches[0]
        .name
        .clone();
    browser_feature::right_click_row(world, &sketch_name);
    browser_feature::choose_menu_row(world, "Delete");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(
    "the application states that the dependent feature will be affected and asks for confirmation"
)]
fn dependent_feature_confirmation_shown(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(DELETE_SKETCH_WINDOW).is_some(),
        "expected {DELETE_SKETCH_WINDOW:?} confirmation dialog"
    );
    let text = world.window_text(DELETE_SKETCH_WINDOW);
    assert!(
        text.contains("Extrusion1") && text.contains("affect"),
        "expected dependent feature warning in {text:?}"
    );
    assert!(
        text.contains("OK") && text.contains("Cancel"),
        "expected OK and Cancel buttons in {text:?}"
    );
}

#[then("cancelling leaves the sketch and the feature unchanged")]
fn cancelling_leaves_sketch_and_feature_unchanged(world: &mut ApplicationWorld) {
    let position =
        diagnostics::pointer_pixels(world.run_in_window(DELETE_SKETCH_WINDOW, "Cancel").center());
    world.click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(DELETE_SKETCH_WINDOW).is_none(),
        "expected {DELETE_SKETCH_WINDOW:?} dialog to close after Cancel"
    );
    let browser = world.state().browser.expect("expected a model browser");
    assert_eq!(browser.sketches.len(), 1);
    assert_eq!(browser.features.len(), 1);
    assert_eq!(
        browser.sketches[0].consumed_by,
        Some(browser.features[0].id)
    );
}
