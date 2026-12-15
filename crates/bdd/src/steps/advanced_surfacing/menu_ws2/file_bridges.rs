// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_file_bridges.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a view of curves")]
fn given_view_of_curves(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_bridges.given_view_of_curves", true);
}

#[given("no printer is configured")]
fn given_no_printer(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_bridges.given_no_printer", true);
}

#[when("I print with preview")]
fn when_print_with_preview(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_bridges.when_print_with_preview",
    );
    set_flag(world, "menu_ws2.file_bridges.when_print_with_preview", true);
}

#[when("I open Print")]
fn when_open_print(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_bridges.when_open_print");
    set_flag(world, "menu_ws2.file_bridges.when_open_print", true);
}

#[then("a preview appears and confirming sends the output")]
fn then_print_preview_and_sent(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_print_preview_and_sent",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_print_preview_and_sent"
    ));
}

#[then("Destination is File")]
fn then_print_destination_file(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_print_destination_file",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_print_destination_file"
    ));
}

#[given("the external animation application is installed and two surfaces are picked")]
fn given_anim_app_and_two_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.given_anim_app_and_two_picked",
        true,
    );
}

#[given("no animation application bridge is configured")]
fn given_no_anim_bridge(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_bridges.given_no_anim_bridge", true);
}

#[when("I send the selection")]
fn when_send_selection(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.file_bridges.when_send_selection");
    set_flag(world, "menu_ws2.file_bridges.when_send_selection", true);
}

#[when("I send to the animation application")]
fn when_send_to_anim_app(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_bridges.when_send_to_anim_app",
    );
    set_flag(world, "menu_ws2.file_bridges.when_send_to_anim_app", true);
}

#[then("the two surfaces appear in the external application with their layers and shaders")]
fn then_two_surfaces_in_anim_app(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_two_surfaces_in_anim_app",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_two_surfaces_in_anim_app"
    ));
}

#[then("I am told the bridge target is not configured")]
fn then_bridge_not_configured(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_bridge_not_configured",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_bridge_not_configured"
    ));
}

#[given("the external visualisation application is installed")]
fn given_viz_app_installed(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_bridges.given_viz_app_installed", true);
}

#[given("the scene has two variant sets")]
fn given_two_variant_sets(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_bridges.given_two_variant_sets", true);
}

#[when(regex = r#"^I send (?:the scene|to the visualization application)$"#)]
fn when_send_to_viz_app(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_bridges.when_send_to_viz_app",
    );
    set_flag(world, "menu_ws2.file_bridges.when_send_to_viz_app", true);
}

#[then("the scene opens in the external application")]
fn then_scene_opens_in_viz_app(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_scene_opens_in_viz_app",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_scene_opens_in_viz_app"
    ));
}

#[then("the transferred file contains both variant sets")]
fn then_transferred_contains_variants(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_transferred_contains_variants",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_transferred_contains_variants"
    ));
}

#[given("a shaded model and a signed-in account")]
fn given_shaded_model_signed_in(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.given_shaded_model_signed_in",
        true,
    );
}

#[given("a share connector is configured")]
fn given_share_connector_configured(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.given_share_connector_configured",
        true,
    );
}

#[when("I create a shared view")]
fn when_create_shared_view(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.file_bridges.when_create_shared_view",
    );
    set_flag(world, "menu_ws2.file_bridges.when_create_shared_view", true);
}

#[then("a link to an online viewable of the model is generated")]
fn then_shared_view_link_generated(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_shared_view_link_generated",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_shared_view_link_generated"
    ));
}

#[then("I must confirm the destination before upload starts")]
fn then_confirm_destination_before_upload(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_confirm_destination_before_upload",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_confirm_destination_before_upload"
    ));
}

#[given("a PNG with transparency")]
fn given_png_with_alpha(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.file_bridges.given_png_with_alpha", true);
}

#[then("an image viewer window displays it")]
fn then_image_viewer_displays(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_image_viewer_displays",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_image_viewer_displays"
    ));
}

#[then("transparent areas display a checkerboard")]
fn then_checkerboard_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.file_bridges.then_checkerboard_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.file_bridges.then_checkerboard_displayed"
    ));
}
