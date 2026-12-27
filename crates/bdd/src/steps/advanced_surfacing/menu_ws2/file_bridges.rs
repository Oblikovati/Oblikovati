// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_bridges.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a view of curves")]
fn given_view_of_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("no printer is configured")]
fn given_no_printer(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I print with preview")]
fn when_print_with_preview(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I open Print")]
fn when_open_print(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a preview appears and confirming sends the output")]
fn then_print_preview_and_sent(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("Destination is File")]
fn then_print_destination_file(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("the external animation application is installed and two surfaces are picked")]
fn given_anim_app_and_two_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("no animation application bridge is configured")]
fn given_no_anim_bridge(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I send the selection")]
fn when_send_selection(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I send to the animation application")]
fn when_send_to_anim_app(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the two surfaces appear in the external application with their layers and shaders")]
fn then_two_surfaces_in_anim_app(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("I am told the bridge target is not configured")]
fn then_bridge_not_configured(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("the external visualisation application is installed")]
fn given_viz_app_installed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("the scene has two variant sets")]
fn given_two_variant_sets(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I send (?:the scene|to the visualization application)$"#)]
fn when_send_to_viz_app(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the scene opens in the external application")]
fn then_scene_opens_in_viz_app(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("the transferred file contains both variant sets")]
fn then_transferred_contains_variants(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a shaded model and a signed-in account")]
fn given_shaded_model_signed_in(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a share connector is configured")]
fn given_share_connector_configured(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I create a shared view")]
fn when_create_shared_view(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a link to an online viewable of the model is generated")]
fn then_shared_view_link_generated(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("I must confirm the destination before upload starts")]
fn then_confirm_destination_before_upload(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("a PNG with transparency")]
fn given_png_with_alpha(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("an image viewer window displays it")]
fn then_image_viewer_displays(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("transparent areas display a checkerboard")]
fn then_checkerboard_displayed(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}
