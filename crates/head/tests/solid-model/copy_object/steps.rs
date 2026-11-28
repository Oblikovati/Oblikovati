// SPDX-License-Identifier: GPL-2.0-only
//! Live native Wayland BDD bindings for Part Modify Copy Object scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::feature::copy_object::{CopyObjectMethod, CopyObjectOutput};
use setup::{
    COMPOSITE1_WINDOW, COPY_OBJECT_WINDOW, click_copy_object_control, click_model_point,
    click_visible_solid_centroid, create_six_zero_offset_surfaces_from_block, expect_ready_preview,
    open_copy_object_fixture, open_copy_object_ribbon, pan_clear_of_panel,
    right_click_feature_and_choose_redefine, select_two_bodies_in_two_bodies_part,
    set_cylinder_visibility, set_delete_original,
};

#[given(expr = "the native fixture {string} is open in 3D Model")]
fn native_fixture_open_in_3d_model(world: &mut ApplicationWorld, relative: String) {
    open_copy_object_fixture(world, &relative);
}

#[when("Copy Object is selected from the expanded Modify panel")]
fn select_copy_object_from_expanded_modify(world: &mut ApplicationWorld) {
    open_copy_object_ribbon(world);
}

#[then("the body selector, output method and object options are displayed")]
fn body_selector_method_and_options_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(COPY_OBJECT_WINDOW));
    for expected in [
        "Bodies",
        "CreateObject",
        "JoinExisting",
        "Surface",
        "Composite",
        "Repair",
    ] {
        assert!(
            text.contains(expected),
            "expected {expected} in Copy Object panel, saw {text}"
        );
    }
}

#[then("OK is disabled before selection.")]
fn ok_disabled_before_selection(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before body selection"
    );
}

#[given("Copy Object is open with Delete Original cleared and Bodies active")]
fn copy_object_open_delete_cleared_bodies_active(world: &mut ApplicationWorld) {
    open_copy_object_ribbon(world);
    set_delete_original(world, false);
}

#[when("the cylindrical solid is selected")]
fn cylindrical_solid_is_selected(world: &mut ApplicationWorld) {
    click_visible_solid_centroid(world);
}

#[then("the panel shows “1 Body” and OK becomes available for Create Object.")]
fn panel_shows_1_body_and_ok_enabled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(COPY_OBJECT_WINDOW));
    assert!(text.contains("1Body"), "expected 1 Body, saw {text}");
    expect_ready_preview(world);
    assert!(
        world.run_is_enabled("OK"),
        "expected OK enabled for Create Object after selecting 1 body"
    );
}

#[given("Copy Object is open with its cylindrical solid selected")]
fn copy_object_open_with_cylindrical_solid_selected(world: &mut ApplicationWorld) {
    open_copy_object_ribbon(world);
    set_delete_original(world, false);
    click_visible_solid_centroid(world);
    expect_ready_preview(world);
}

#[when("Join Existing is selected")]
fn join_existing_is_selected(world: &mut ApplicationWorld) {
    click_copy_object_control(world, "JoinExisting");
}

#[then("an Existing selector appears")]
fn existing_selector_appears(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(COPY_OBJECT_WINDOW));
    assert!(
        text.contains("Existing") && text.contains("SelectExisting"),
        "expected Existing selector in Copy Object panel, saw {text}"
    );
}

#[then("OK is disabled until an existing target is selected.")]
fn ok_disabled_until_existing_selected(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .copy_object_preview
        .expect("expected Copy Object preview state");
    assert_eq!(preview.request.method, CopyObjectMethod::JoinExisting);
    assert!(preview.request.existing_target.is_none());
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled until an existing target is selected"
    );
}

#[given("the user hides the cylindrical solid")]
fn user_hides_cylindrical_solid(world: &mut ApplicationWorld) {
    set_cylinder_visibility(world, false);
}

#[given(
    "the user creates six separate zero-offset surface bodies, one from each face of the block"
)]
fn user_creates_six_zero_offset_surfaces(world: &mut ApplicationWorld) {
    create_six_zero_offset_surfaces_from_block(world);
}

#[given("the user makes the cylindrical solid visible again")]
fn user_makes_cylindrical_solid_visible_again(world: &mut ApplicationWorld) {
    set_cylinder_visibility(world, true);
}

#[given("the part has six existing surface bodies and the cylindrical solid remains selectable")]
fn part_has_six_surfaces_and_cylinder_selectable(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(
        browser.surface_bodies.len(),
        6,
        "expected 6 existing surface bodies, saw {:?}",
        browser.surface_bodies
    );
    assert!(
        browser.bodies.get(1).is_some_and(|b| b.visible),
        "expected cylindrical solid visible and selectable"
    );
}

#[given("Copy Object is open with the cylindrical solid selected")]
fn copy_object_open_with_two_bodies_cylinder_selected(world: &mut ApplicationWorld) {
    open_copy_object_ribbon(world);
    pan_clear_of_panel(world);
    // Cylinder top face protrudes above block at (1.0, 1.5, 3.0).
    click_model_point(world, [1.0, 1.5, 3.0]);
    let preview = world
        .state()
        .copy_object_preview
        .expect("expected Copy Object preview after picking cylinder");
    assert_eq!(preview.request.source_bodies.len(), 1);
}

#[given("Create Object and its first Object option are selected")]
fn create_object_and_first_option_selected(world: &mut ApplicationWorld) {
    click_copy_object_control(world, "CreateObject");
    click_copy_object_control(world, "Surface");
    let preview = world
        .state()
        .copy_object_preview
        .expect("expected Copy Object preview");
    assert_eq!(preview.request.method, CopyObjectMethod::CreateObject);
    assert_eq!(preview.request.output, CopyObjectOutput::Surface);
}

#[given("Delete Original is cleared")]
fn delete_original_is_cleared(world: &mut ApplicationWorld) {
    set_delete_original(world, false);
    expect_ready_preview(world);
}

#[then("the panel closes and the displayed Surface Bodies count increases from 6 to 7")]
fn panel_closes_and_surface_count_7(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(COPY_OBJECT_WINDOW).is_none(),
        "expected Copy Object panel closed after OK"
    );
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(
        browser.surface_bodies.len(),
        7,
        "expected 7 surface bodies, saw {:?}",
        browser.surface_bodies
    );
    let model = super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("SurfaceBodies(7)"),
        "expected Surface Bodies (7) in Model browser, saw {model}"
    );
}

#[then("Srf7 appears in the browser")]
fn srf7_appears_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.surface_bodies.iter().any(|s| s.name == "Srf7"),
        "expected Srf7 in surface bodies, saw {:?}",
        browser.surface_bodies
    );
    let model = super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("Srf7"),
        "expected Srf7 in Model browser text, saw {model}"
    );
}

#[given("the block and cylindrical solid are selectable")]
fn block_and_cylindrical_solid_selectable(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 2, "expected 2 solid bodies");
    assert!(browser.bodies.iter().all(|b| b.visible));
}

#[given("the user opens Copy Object")]
fn user_opens_copy_object(world: &mut ApplicationWorld) {
    open_copy_object_ribbon(world);
}

#[when("both bodies are selected in Copy Object")]
fn both_bodies_selected_in_copy_object(world: &mut ApplicationWorld) {
    select_two_bodies_in_two_bodies_part(world);
}

#[then("the selector displays “2 Bodies”")]
fn selector_displays_2_bodies(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(COPY_OBJECT_WINDOW));
    assert!(text.contains("2Bodies"), "expected 2 Bodies, saw {text}");
}

#[when("the second Object option is selected and OK is clicked with Delete Original cleared")]
fn second_object_option_and_ok_with_delete_cleared(world: &mut ApplicationWorld) {
    click_copy_object_control(world, "Composite");
    set_delete_original(world, false);
    expect_ready_preview(world);
    click_copy_object_control(world, "OK");
    world.pump(Vec::new());
}

#[then(
    "Composite1 appears in the browser and the browser shows two solid bodies and one surface body."
)]
fn composite1_and_body_counts_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Composite1"),
        "expected Composite1 in browser features, saw {:?}",
        browser.features
    );
    assert_eq!(
        browser.bodies.len(),
        2,
        "expected 2 solid bodies, saw {:?}",
        browser.bodies
    );
    assert_eq!(
        browser.surface_bodies.len(),
        1,
        "expected 1 surface body, saw {:?}",
        browser.surface_bodies
    );
}

#[given(
    "the user creates Composite1 by copying both bodies using the second Object option with Delete Original cleared"
)]
fn user_creates_composite1(world: &mut ApplicationWorld) {
    open_copy_object_ribbon(world);
    select_two_bodies_in_two_bodies_part(world);
    click_copy_object_control(world, "Composite");
    set_delete_original(world, false);
    expect_ready_preview(world);
    click_copy_object_control(world, "OK");
    world.pump(Vec::new());
    composite1_and_body_counts_in_browser(world);
}

#[when("Redefine is selected from its context menu")]
fn redefine_selected_from_context_menu(world: &mut ApplicationWorld) {
    right_click_feature_and_choose_redefine(world, "Composite1");
}

#[then("a Composite1 panel displays an empty Bodies selector and checked Delete Original")]
fn composite1_panel_displays_empty_bodies_and_checked_delete(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(COMPOSITE1_WINDOW).is_some(),
        "expected Composite1 Redefine panel open"
    );
    let text = super::super::world::squeezed(&world.window_text(COMPOSITE1_WINDOW));
    assert!(
        text.contains("SelectBodies"),
        "expected empty Bodies selector (Select Bodies), saw {text}"
    );
    let preview = world
        .state()
        .copy_object_preview
        .expect("expected Copy Object preview state in Redefine");
    assert!(preview.request.source_bodies.is_empty());
    assert!(preview.request.delete_original);
}
