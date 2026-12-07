// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01-04 and 18 (Constraint Settings > General edit-on-creation preferences).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{CONSTRAINT_WIN, all_annotations, left_click};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

const EDIT_WHEN_CREATED: &str = "Edit dimension when created";
const CREATE_FROM_INPUT: &str = "Create dimensions from input values";
const WARN_OVERCONSTRAINED: &str = "Warn of overconstrained condition";

fn open_constraint_settings_general(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Application Options").is_none() {
        world.open_application_options();
    }
    if diagnostics::window_geometry(CONSTRAINT_WIN).is_none() {
        world.click_text(CONSTRAINT_WIN);
    }
    world.click_text("General");
    world.pump(Vec::new());
}

fn accept_constraint_settings(world: &mut ApplicationWorld) {
    let point = world.run_in_window(CONSTRAINT_WIN, "OK").center();
    world.click(diagnostics::pointer_pixels(point));
    world.pump(Vec::new());
}

fn close_options_and_return_to_sketch(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Application Options").is_some() {
        let point = world.run_in_window("Application Options", "OK").center();
        world.click(diagnostics::pointer_pixels(point));
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

fn set_checkbox(world: &mut ApplicationWorld, label: &str, wanted: bool) {
    if world.checked(label) != wanted {
        world.click_text(label);
        world.pump(Vec::new());
    }
}

fn circle_geometry(world: &mut ApplicationWorld) -> ([f64; 2], f64) {
    let sketch = world.edited_geometry();
    let circle = sketch
        .circles()
        .last()
        .copied()
        .expect("expected circle in active sketch");
    let center = sketch.point(circle.center).expect("circle center").position;
    (center, circle.radius)
}

fn place_circle_diameter(world: &mut ApplicationWorld) {
    close_options_and_return_to_sketch(world);
    let (center, radius) = circle_geometry(world);
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let hit = world.sketch_pixel_of([center[0] + radius, center[1]]);
    left_click(world, hit);
    let place = world.sketch_pixel_of([center[0] + radius * 1.6, center[1] + radius * 1.3]);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("Constraint Settings > General is open")]
fn constraint_settings_general_open(world: &mut ApplicationWorld) {
    open_constraint_settings_general(world);
}

#[given(
    "the user has accepted the preferences Edit dimension when created and Create dimensions from input values checked and Warn of overconstrained condition selected"
)]
fn accept_default_general_preferences(world: &mut ApplicationWorld) {
    open_constraint_settings_general(world);
    set_checkbox(world, EDIT_WHEN_CREATED, true);
    set_checkbox(world, CREATE_FROM_INPUT, true);
    world.click_text(WARN_OVERCONSTRAINED);
    accept_constraint_settings(world);
    close_options_and_return_to_sketch(world);
}

#[given("Constraint Settings > General shows Edit dimension when created checked")]
fn general_shows_edit_checked(world: &mut ApplicationWorld) {
    open_constraint_settings_general(world);
    assert!(world.checked(EDIT_WHEN_CREATED));
}

#[when("the user enable Edit dimension when created and accept")]
#[when("the user check Edit dimension when created and accept")]
fn enable_edit_when_created_and_accept(world: &mut ApplicationWorld) {
    set_checkbox(world, EDIT_WHEN_CREATED, true);
    accept_constraint_settings(world);
}

#[when("the user disable Edit dimension when created and accept")]
#[when("the user clear Edit dimension when created and accept")]
fn disable_edit_when_created_and_accept(world: &mut ApplicationWorld) {
    set_checkbox(world, EDIT_WHEN_CREATED, false);
    accept_constraint_settings(world);
}

#[when("the user clear Edit dimension when created")]
fn clear_edit_when_created(world: &mut ApplicationWorld) {
    set_checkbox(world, EDIT_WHEN_CREATED, false);
}

#[when("the user reopen Constraint Settings > General")]
#[when("the user reopen Constraint Settings")]
fn reopen_constraint_settings_general(world: &mut ApplicationWorld) {
    open_constraint_settings_general(world);
}

#[then("Edit dimension when created is checked")]
fn edit_when_created_checked(world: &mut ApplicationWorld) {
    assert!(world.checked(EDIT_WHEN_CREATED));
}

#[then("Edit dimension when created is unchecked")]
#[then("Edit dimension when created remains unchecked")]
fn edit_when_created_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked(EDIT_WHEN_CREATED));
}

#[then("Create dimensions from input values remains checked")]
fn create_from_input_checked(world: &mut ApplicationWorld) {
    assert!(world.checked(CREATE_FROM_INPUT));
}

#[then("Warn of overconstrained condition remains selected")]
fn warn_overconstrained_selected(world: &mut ApplicationWorld) {
    assert!(world.radio_selected(WARN_OVERCONSTRAINED));
}

#[then("the checked setting is restored")]
fn checked_setting_restored(world: &mut ApplicationWorld) {
    open_constraint_settings_general(world);
    assert!(world.checked(EDIT_WHEN_CREATED));
    accept_constraint_settings(world);
    close_options_and_return_to_sketch(world);
}

#[when("the user place a circle diameter dimension")]
#[when("the user place a diameter annotation")]
fn user_places_circle_diameter(world: &mut ApplicationWorld) {
    place_circle_diameter(world);
}

#[then("the dimension value editor opens when the annotation is placed")]
fn value_editor_opens_on_placement(world: &mut ApplicationWorld) {
    let draft = world
        .state()
        .dimension_draft
        .expect("expected active dimension draft with value editor");
    assert!(
        draft.committed.is_some(),
        "expected Edit Dimension value editor to open after placement"
    );
}

#[then("the diameter annotation is placed without automatically opening the value editor")]
#[then("the 6 mm annotation appears without opening a value editor")]
fn diameter_placed_without_editor(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .dimension_draft
            .as_ref()
            .is_none_or(|d| d.committed.is_none()),
        "expected no automatic value editor after placement"
    );
    world.expect_annotation("6");
}

#[given("the user has accepted Edit dimension when created unchecked")]
fn accepted_edit_when_created_unchecked(world: &mut ApplicationWorld) {
    open_constraint_settings_general(world);
    set_checkbox(world, EDIT_WHEN_CREATED, false);
    accept_constraint_settings(world);
    close_options_and_return_to_sketch(world);
}

#[given("the separate circle is available for dimensioning")]
fn separate_circle_available_for_dim(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    assert!((radius * 20.0 - 6.0).abs() < 1e-3);
}

#[when("the user press Escape and then Undo")]
fn escape_then_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the placed annotation disappears")]
fn placed_annotation_disappears(world: &mut ApplicationWorld) {
    assert!(
        all_annotations(world).is_empty(),
        "expected placed diameter annotation to disappear after Undo"
    );
}

#[when("the user check it, accept and place the same circle diameter again")]
fn check_accept_and_place_again(world: &mut ApplicationWorld) {
    set_checkbox(world, EDIT_WHEN_CREATED, true);
    accept_constraint_settings(world);
    place_circle_diameter(world);
}

#[then("the dimension is accepted and the command ends")]
fn dimension_accepted_command_ends(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_ready();
    world.expect_annotation("6");
    assert!(!world.state().dimension_tool_active);
}
