// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Freeform Add Distance scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    ADD_DISTANCE_WINDOW, TEAL_ANNOTATION, assert_add_distance_preview_ready,
    click_control_in_window, count_color_triangles, create_and_accept_default_box_on_xy,
    open_add_distance_command, reopen_form1, select_box_point_and_yz_plane,
};

#[given("the user creates and accepts a default freeform Box on the XY origin plane")]
fn given_creates_default_box_on_xy(world: &mut ApplicationWorld) {
    create_and_accept_default_box_on_xy(world);
}

#[given("Form1 is open in the Freeform environment")]
fn given_form1_open_in_freeform(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context"
    );
    let browser = state.browser.expect("expected model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Form1"),
        "expected Form1 in browser: {:?}",
        browser.features
    );
}

#[when("Add Distance is opened")]
fn when_add_distance_opened(world: &mut ApplicationWorld) {
    open_add_distance_command(world);
}

#[then("Entity and Plane selectors and entity filters are displayed")]
fn then_selectors_and_filters_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(ADD_DISTANCE_WINDOW));
    for expected in ["Entity", "Plane", "All", "Point", "Edge", "Face", "Body"] {
        assert!(
            text.contains(expected),
            "expected {expected} in Add Distance dialog, saw {text}"
        );
    }
}

#[given("Add Distance is open with the All filter")]
#[given("the Add Distance dialog is open")]
fn given_add_distance_open(world: &mut ApplicationWorld) {
    open_add_distance_command(world);
    let text = super::super::world::squeezed(&world.window_text(ADD_DISTANCE_WINDOW));
    assert!(
        text.contains("Filter:All"),
        "expected All filter active initially, saw {text}"
    );
}

#[when(
    "a freeform box point away from the YZ plane is selected and the YZ origin plane is selected as Plane"
)]
fn when_select_point_and_yz_plane(world: &mut ApplicationWorld) {
    select_box_point_and_yz_plane(world);
}

#[given(
    "Add Distance is open with a box point away from the YZ plane and the YZ origin plane selected"
)]
fn given_add_distance_open_with_selections(world: &mut ApplicationWorld) {
    open_add_distance_command(world);
    select_box_point_and_yz_plane(world);
    assert_add_distance_preview_ready(world);
}

#[then("a distance annotation appears")]
fn then_distance_annotation_appears(world: &mut ApplicationWorld) {
    let annotations = world.state().freeform_distance_annotations;
    assert!(
        !annotations.is_empty(),
        "expected at least one committed distance annotation"
    );
    assert!(
        annotations[0].distance_cm > 0.1,
        "expected positive distance, got {:?}",
        annotations[0]
    );
    let tris = count_color_triangles(world, TEAL_ANNOTATION);
    assert!(
        tris >= 10,
        "expected teal distance annotation triangles in viewport, saw {tris}"
    );
}

#[then("the dialog remains open with Entity active for another selection.")]
fn then_dialog_remains_open_entity_active(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ADD_DISTANCE_WINDOW).is_some(),
        "expected Add Distance dialog to remain open after OK"
    );
    let text = super::super::world::squeezed(&world.window_text(ADD_DISTANCE_WINDOW));
    assert!(
        text.contains("Selectafreeformentity"),
        "expected Entity selector active after OK reset, saw {text}"
    );
    assert!(
        world.run_in_window(ADD_DISTANCE_WINDOW, "OK").alpha < 200,
        "expected OK disabled again after reset"
    );
}

#[when("the Point, Edge, Face or Body filter is clicked")]
fn when_entity_filters_clicked(world: &mut ApplicationWorld) {
    for filter in ["Point", "Edge", "Face", "Body"] {
        click_control_in_window(world, ADD_DISTANCE_WINDOW, filter);
        let text = super::super::world::squeezed(&world.window_text(ADD_DISTANCE_WINDOW));
        let expected = format!("Filter:{filter}");
        assert!(
            text.contains(&expected),
            "expected {expected} after clicking {filter}, saw {text}"
        );
    }
}

#[then("the dialog displays the corresponding filter name.")]
fn then_dialog_displays_filter_name(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(ADD_DISTANCE_WINDOW));
    assert!(
        text.contains("Filter:Body"),
        "expected displayed filter name in Add Distance dialog, saw {text}"
    );
}

#[given(
    "the user adds a distance annotation between a box point away from the YZ plane and the YZ origin plane"
)]
fn given_user_adds_distance_annotation(world: &mut ApplicationWorld) {
    open_add_distance_command(world);
    select_box_point_and_yz_plane(world);
    assert_add_distance_preview_ready(world);
    click_control_in_window(world, ADD_DISTANCE_WINDOW, "OK");
    world.pump(Vec::new());
    then_distance_annotation_appears(world);
}

#[given("the Add Distance dialog has reset for another selection")]
fn given_dialog_has_reset(world: &mut ApplicationWorld) {
    then_dialog_remains_open_entity_active(world);
}

#[when("Cancel is clicked in the reset dialog")]
#[given("the user closes the Add Distance dialog")]
fn when_cancel_clicked_in_reset_dialog(world: &mut ApplicationWorld) {
    click_control_in_window(world, ADD_DISTANCE_WINDOW, "Cancel");
    world.pump(Vec::new());
}

#[then("the dialog closes and the annotation remains visible in the freeform workspace.")]
fn then_dialog_closes_annotation_remains(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ADD_DISTANCE_WINDOW).is_none(),
        "expected Add Distance dialog closed after Cancel"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform workspace to remain open"
    );
    then_distance_annotation_appears(world);
}

#[when("I finish Freeform")]
fn when_i_finish_freeform(world: &mut ApplicationWorld) {
    let center = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the annotation is no longer visible in the 3D Model view")]
fn then_annotation_not_visible_in_3d_model(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Part,
        "expected Part 3D Model view after Finish Freeform"
    );
    assert!(
        state.freeform_distance_annotations.is_empty(),
        "expected no distance annotations visible in 3D Model view"
    );
    assert_eq!(
        count_color_triangles(world, TEAL_ANNOTATION),
        0,
        "expected 0 teal distance annotation triangles in 3D Model view"
    );
}

#[when("I reopen the form")]
fn when_i_reopen_the_form(world: &mut ApplicationWorld) {
    reopen_form1(world);
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment after reopening Form1"
    );
}

#[then("the distance annotation is visible again")]
fn then_distance_annotation_visible_again(world: &mut ApplicationWorld) {
    then_distance_annotation_appears(world);
}
