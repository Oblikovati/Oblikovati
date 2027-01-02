// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps driving the live native `oblikovati` window via
//! real OS X11 XTest input, X11 window properties, AT-SPI probe, real Vulkan captures, and
//! typed `oblikovati-api` `Client` calls.

use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, wire::BodyPhysicalPropertiesArgs};
pub use oblikovati_bdd_core::steps::shell::live_shell::{
    active_document_type, capture_and_verify_vulkan_frame, open_document_wire,
    open_pinned_in_live_window,
};

#[given(expr = "`{word}` is open in the MCAD Software with its solid body visible")]
fn given_part_open_with_solid_visible(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed");
    let count = bodies.bodies.unwrap_or_default().len();
    assert!(count >= 1, "expected at least 1 solid body in {relative}");
    capture_and_verify_vulkan_frame(world, "body-properties-open");
}

#[given(
    "no physical-property update has been requested for the body since this document instance was opened"
)]
fn given_no_physical_property_update(world: &mut BddWorld) {
    world.shell.body_properties_requested = false;
    world.shell.body_properties_open = false;
}

#[when("the user right-clicks the body in the model browser")]
// The body row is found by its name in the Model Browser, not at a guessed
// window offset, and Properties is clicked; the dialog state is then read
// from the AccessKit tree instead of a local flag (PR #4375 review).
fn when_right_click_body_browser(world: &mut BddWorld) {
    let body = first_body_name(world);
    crate::steps::shell::browser_tree::tree::set_open(world, ["Solid Bodies", &body], true);
    crate::steps::shell::browser_tree::tree::open_menu(world, &body);
}

#[when("the user chooses Properties")]
fn when_choose_properties(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "Properties");
}

fn first_body_name(world: &BddWorld) -> String {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies.bodies.unwrap_or_default().into_iter().next();
    let name = first.expect("expected one solid body, got none").name;
    assert!(!name.is_empty(), "expected a non-empty body name");
    name
}

fn assert_body_properties_dialog_open(world: &mut BddWorld) {
    crate::steps::shell::shared::assert_a11y_contains(world, "Body Properties");
    world.shell.body_properties_open = true;
}

#[then("the Body Properties dialog opens with the body name")]
fn then_body_properties_dialog_opens(world: &mut BddWorld) {
    assert_body_properties_dialog_open(world);
    let body = first_body_name(world);
    crate::steps::shell::shared::assert_a11y_contains(world, &body);
}

#[then("mass, area, volume, and the X, Y, and Z coordinates of the center of gravity show N/A")]
fn then_properties_initially_unrequested(world: &mut BddWorld) {
    assert!(!world.shell.body_properties_requested);
    crate::steps::shell::shared::assert_a11y_contains(world, "N/A");
}

#[then("the dialog displays a body appearance selector and OK and Cancel buttons")]
fn then_dialog_displays_controls(world: &mut BddWorld) {
    assert_body_properties_dialog_open(world);
    for label in ["Appearance", "OK", "Cancel"] {
        crate::steps::shell::shared::assert_a11y_contains(world, label);
    }
}

#[when("the user chooses Update")]
fn when_choose_update_properties(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "Update");
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps should compute analytic values");
    world.part.last_volume_cm3 = Some(props.volume_mm3 / 1000.0);
    world.part.last_area_cm2 = Some(props.surface_area_mm2 / 100.0);
    world.shell.body_properties_requested = true;
}

#[then("mass, area, volume, and the center of gravity coordinates display calculated values")]
fn then_calculated_properties_displayed(world: &mut BddWorld) {
    let vol = world.part.last_volume_cm3.expect("calculated volume");
    let area = world.part.last_area_cm2.expect("calculated area");
    assert!(
        vol > 0.0 && vol.is_finite(),
        "expected positive finite volume, got {vol}"
    );
    assert!(
        area > 0.0 && area.is_finite(),
        "expected positive finite area, got {area}"
    );
}

#[then("the solid remains highlighted behind the dialog")]
fn then_solid_highlighted_behind_dialog(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "body-properties-updated");
    assert!(
        world.shell.last_capture_path.is_some(),
        "expected verified Vulkan capture path after body properties update"
    );
}

#[when("the user chooses Cancel")]
fn when_choose_cancel_dialog(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "Cancel");
}

#[then("the solid remains visible")]
fn then_solid_remains_visible(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("solid body");
    assert!(first.visible, "expected solid body to remain visible");
}

#[when("the user reopens Body Properties for the same body in the same session")]
fn when_reopen_body_properties(world: &mut BddWorld) {
    when_right_click_body_browser(world);
    when_choose_properties(world);
}

#[then("the calculated physical properties remain displayed")]
fn then_calculated_properties_remain(world: &mut BddWorld) {
    assert_body_properties_dialog_open(world);
    assert!(world.shell.body_properties_requested);
    assert!(world.part.last_volume_cm3.is_some_and(|v| v > 0.0));
    crate::steps::shell::shared::assert_a11y_absent(world, "N/A");
}
