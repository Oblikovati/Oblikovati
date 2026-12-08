// SPDX-License-Identifier: GPL-2.0-only
//! Wayland desktop BDD step bindings for Part Surface Sculpt (`sculpt.feature`, #3918).
#[path = "setup.rs"]
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::feature::sculpt::SculptOperation;
use setup::*;

#[given("the user creates and finishes a default freeform Box as Form1")]
fn given_create_default_freeform_box(world: &mut ApplicationWorld) {
    click_freeform_command(world, "Box");
    expand_origin_and_click_xy(world);
    click_origin_in_viewport(world);
    click_window_control(world, "Box", "OK");
    finish_freeform(world);
}

#[given(
    "the user creates and finishes a separate freeform Sphere of radius 60 mm centered at the origin"
)]
fn given_create_freeform_sphere_60mm(world: &mut ApplicationWorld) {
    click_freeform_command(world, "Sphere");
    expand_origin_and_click_xy(world);
    click_origin_in_viewport(world);
    replace_dialog_field(world, "Sphere", "Radius", "60 mm");
    click_window_control(world, "Sphere", "OK");
    finish_freeform(world);
}

#[given(
    "the user creates and finishes a separate uncapped freeform Cylinder of radius 50 mm and height 50 mm on XY Plane centered at the origin"
)]
fn given_create_uncapped_freeform_cylinder(world: &mut ApplicationWorld) {
    click_freeform_command(world, "Cylinder");
    expand_origin_and_click_xy(world);
    click_origin_in_viewport(world);
    click_window_control(world, "Cylinder", "Direction 1");
    click_window_control(world, "Cylinder", "Capped");
    click_window_control(world, "Cylinder", "OK");
    finish_freeform(world);
}

#[given("the open cylindrical Form3 surface and the spherical solid are selectable")]
fn given_form3_and_sphere_selectable(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Form1"),
        "expected Form1 in browser"
    );
    assert!(
        browser.features.iter().any(|f| f.name == "Form2"),
        "expected Form2 in browser"
    );
    assert!(
        browser.features.iter().any(|f| f.name == "Form3"),
        "expected Form3 in browser"
    );
    assert!(
        !browser.surface_bodies.is_empty(),
        "expected open cylindrical Form3 surface body"
    );
    assert!(
        browser.bodies.len() >= 2,
        "expected Box and Sphere solid bodies"
    );
}

#[given("Sculpt is open with no selections")]
fn given_sculpt_open_empty(world: &mut ApplicationWorld) {
    open_sculpt_command(world);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled when Sculpt has no selections"
    );
}

#[when("the user selects the Form3 surface and an existing solid")]
fn when_select_form3_and_solid(world: &mut ApplicationWorld) {
    select_form3_surface(world);
    select_spherical_solid(world);
}

#[then("Form3 appears in Side Selection and OK becomes available")]
fn then_form3_in_side_selection_and_ok_enabled(world: &mut ApplicationWorld) {
    expand_side_selection(world);
    let text = super::super::world::squeezed(&world.window_text(SCULPT_WINDOW));
    assert!(
        text.contains("SideSelection") && text.contains("Form3"),
        "expected Form3 in Side Selection, saw {text}"
    );
    assert_sculpt_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[given("the user opens Sculpt, selects Form3 and expands the dialog")]
fn given_open_sculpt_select_form3_expand(world: &mut ApplicationWorld) {
    open_sculpt_command(world);
    select_form3_surface(world);
    expand_side_selection(world);
}

#[when("the user opens its side selector")]
fn when_open_side_selector(world: &mut ApplicationWorld) {
    click_window_control(world, SCULPT_WINDOW, "Direction 1");
}

#[then("three icon choices are displayed")]
fn then_three_side_choices_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    assert!(
        text.contains("Direction1") && text.contains("Direction2") && text.contains("Both"),
        "expected three side choices (Direction 1, Direction 2, Both), saw {text}"
    );
}

#[given("the user opens Sculpt and selects Form3 and the spherical solid")]
fn given_open_sculpt_select_form3_and_sphere(world: &mut ApplicationWorld) {
    open_sculpt_command(world);
    select_form3_surface(world);
    select_spherical_solid(world);
}

#[when(
    "the user selects the second operation icon and chooses the first surface-side option for Form3"
)]
fn when_select_second_op_and_first_side(world: &mut ApplicationWorld) {
    click_window_control(world, SCULPT_WINDOW, "Remove");
    expand_side_selection(world);
    click_window_control(world, SCULPT_WINDOW, "Direction 1");
    let choice = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| world.frame.is_popup_row(r) && r.text == "Direction1")
        .expect("expected Direction 1 popup choice")
        .center();
    world.click(super::super::diagnostics::pointer_pixels(choice));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_sculpt_preview_ready(world);
}

#[then("Sculpt1 appears in the browser and Form3 is greyed")]
fn then_sculpt1_in_browser_and_form3_greyed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Sculpt1"),
        "expected Sculpt1 in browser"
    );
    let form3 = browser
        .features
        .iter()
        .find(|f| f.name == "Form3")
        .expect("expected Form3 in browser");
    assert!(
        browser.hidden_datums.contains(&form3.id),
        "expected Form3 to be greyed/hidden after Sculpt1"
    );
}

#[then("the selected sphere and surface are no longer visible in the canvas")]
fn then_sphere_and_surface_no_longer_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.surface_bodies.is_empty(),
        "expected Form3 surface body to be consumed, found {:?}",
        browser.surface_bodies
    );
    assert_eq!(
        browser.bodies.len(),
        1,
        "expected only Form1 box solid remaining after Sculpt1 removed sphere, found {}",
        browser.bodies.len()
    );
}

#[given(
    "the user creates Sculpt1 from Form3 and the spherical solid using the second operation and first surface-side option"
)]
fn given_create_sculpt1(world: &mut ApplicationWorld) {
    open_sculpt_command(world);
    select_form3_surface(world);
    select_spherical_solid(world);
    click_window_control(world, SCULPT_WINDOW, "Remove");
    assert_sculpt_preview_ready(world);
    click_window_control(world, SCULPT_WINDOW, "OK");
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Sculpt1"),
        "expected Sculpt1 created in browser"
    );
}

#[when("the user double-clicks Sculpt1 and expands Side Selection")]
fn when_double_click_sculpt1_and_expand(world: &mut ApplicationWorld) {
    let row = world.run_in_window("Model", "Sculpt1").center();
    world.double_click(super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(SCULPT_WINDOW).is_some(),
        "expected Sculpt dialog to reopen on double-click"
    );
    expand_side_selection(world);
}

#[then("Form3 is listed.")]
fn then_form3_is_listed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SCULPT_WINDOW));
    assert!(
        text.contains("Form3"),
        "expected Form3 listed in Side Selection, saw {text}"
    );
}

#[when("the user clears and reselects the preview checkbox")]
fn when_toggle_preview_checkbox(world: &mut ApplicationWorld) {
    let before = count_red_preview_triangles(world);
    assert!(
        before > 0,
        "expected red preview curves visible before clearing Preview checkbox"
    );
    click_window_control(world, SCULPT_WINDOW, "Preview");
    let after_clear = count_red_preview_triangles(world);
    click_window_control(world, SCULPT_WINDOW, "Preview");
    let after_reselect = count_red_preview_triangles(world);
    world.observed_counts = vec![before, after_clear, after_reselect];
}

#[then("the red preview curves disappear and reappear.")]
fn then_red_preview_curves_disappear_and_reappear(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts.len(), 3);
    assert!(world.observed_counts[0] > 0, "expected initial red curves");
    assert_eq!(
        world.observed_counts[1], 0,
        "expected red curves hidden when Preview is unchecked"
    );
    assert!(
        world.observed_counts[2] > 0,
        "expected red curves restored when Preview is rechecked"
    );
}

#[when("the user selects the third operation icon")]
fn when_select_third_operation(world: &mut ApplicationWorld) {
    click_window_control(world, SCULPT_WINDOW, "New Solid");
}

#[then("the Solid selector is disabled in the configuration.")]
fn then_solid_selector_disabled(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .sculpt_preview
        .expect("expected sculpt_preview");
    assert_eq!(preview.request.operation, SculptOperation::NewSolid);
    assert!(
        preview.request.target_solid.is_none(),
        "expected target_solid cleared when New Solid is active"
    );
    assert!(
        !preview.solid_highlighted,
        "expected sphere highlight cleared when New Solid is active"
    );
    assert!(
        !world.run_is_enabled("Solid"),
        "expected Solid selector disabled for third operation"
    );
}

#[when("the user edits it, selects the third operation, and cancels")]
fn when_edit_select_third_and_cancel(world: &mut ApplicationWorld) {
    let row = world.run_in_window("Model", "Sculpt1").center();
    world.double_click(super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_window_control(world, SCULPT_WINDOW, "New Solid");
    click_window_control(world, SCULPT_WINDOW, "Cancel");
}

#[then("reopening shows the second operation and Form3 again.")]
fn then_reopening_shows_second_op_and_form3(world: &mut ApplicationWorld) {
    let row = world.run_in_window("Model", "Sculpt1").center();
    world.double_click(super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    expand_side_selection(world);
    let preview = world
        .state()
        .sculpt_preview
        .expect("expected sculpt_preview on reopen");
    assert_eq!(
        preview.request.operation,
        SculptOperation::Remove,
        "expected second operation (Remove) restored after Cancel"
    );
    assert!(
        preview.solid_highlighted,
        "expected spherical solid highlighted on reopen"
    );
    let text = super::super::world::squeezed(&world.window_text(SCULPT_WINDOW));
    assert!(
        text.contains("Form3"),
        "expected Form3 in Side Selection on reopen, saw {text}"
    );
}
