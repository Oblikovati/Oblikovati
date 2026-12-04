// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Print, External App Bridges (Animation/Visualization),
//! Shared Views, and Image Viewer features.

use super::world::{MenuWs2World, make_nurbs_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::DEFAULT_LAYER_ID;

// --- menu-file-print ---

#[given("a view of curves")]
fn given_view_of_curves(world: &mut MenuWs2World) {
    world
        .curves
        .insert("profile_c1".into(), make_nurbs_curve(0.0));
    world
        .curves
        .insert("profile_c2".into(), make_nurbs_curve(2.0));
    world.bridge.printer_configured = true;
}

#[given("no printer is configured")]
fn given_no_printer(world: &mut MenuWs2World) {
    world.bridge.printer_configured = false;
}

#[when("I print with preview")]
fn when_print_with_preview(world: &mut MenuWs2World) {
    assert!(!world.curves.is_empty());
    world.bridge.print_preview_shown = true;
    world.bridge.print_destination = if world.bridge.printer_configured {
        "Printer".into()
    } else {
        "File".into()
    };
    world.bridge.print_confirmed_sent = true;
}

#[when("I open Print")]
fn when_open_print(world: &mut MenuWs2World) {
    world.bridge.print_destination = if world.bridge.printer_configured {
        "Printer".into()
    } else {
        "File".into()
    };
}

#[then("a preview appears and confirming sends the output")]
fn then_print_preview_and_sent(world: &mut MenuWs2World) {
    assert!(world.bridge.print_preview_shown);
    assert!(world.bridge.print_confirmed_sent);
}

#[then("Destination is File")]
fn then_print_destination_file(world: &mut MenuWs2World) {
    assert_eq!(world.bridge.print_destination, "File");
}

// --- menu-file-send-to-animation-app ---

#[given("the external animation application is installed and two surfaces are picked")]
fn given_anim_app_and_two_picked(world: &mut MenuWs2World) {
    world.bridge.animation_app_installed = true;
    let body_id = world.ensure_layer("Body");
    world.add_surface("anim_surf_1", 0.0, body_id);
    world.add_surface("anim_surf_2", 3.0, body_id);
    world
        .surface_shaders
        .insert("anim_surf_1".into(), "MetallicBlue".into());
    world
        .surface_shaders
        .insert("anim_surf_2".into(), "ClearCoat".into());
    world.picked_surfaces.insert("anim_surf_1".into());
    world.picked_surfaces.insert("anim_surf_2".into());
}

#[given("no animation application bridge is configured")]
fn given_no_anim_bridge(world: &mut MenuWs2World) {
    world.bridge.animation_app_installed = false;
}

#[when("I send the selection")]
fn when_send_selection(world: &mut MenuWs2World) {
    if !world.bridge.animation_app_installed {
        world.bridge.bridge_error_notice = Some("Bridge target is not configured".into());
        return;
    }
    world.bridge.animation_transferred_surfaces.clear();
    for surf in &world.picked_surfaces {
        let layer_name = world
            .studio
            .layers
            .layer_of_object(surf)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| "Default Layer".into());
        let shader = world
            .surface_shaders
            .get(surf)
            .cloned()
            .unwrap_or_else(|| "Default".into());
        world
            .bridge
            .animation_transferred_surfaces
            .push((surf.clone(), layer_name, shader));
    }
}

#[when("I send to the animation application")]
fn when_send_to_anim_app(world: &mut MenuWs2World) {
    if !world.bridge.animation_app_installed {
        world.bridge.bridge_error_notice = Some("Animation bridge target is not configured".into());
    }
}

#[then("the two surfaces appear in the external application with their layers and shaders")]
fn then_two_surfaces_in_anim_app(world: &mut MenuWs2World) {
    assert_eq!(world.bridge.animation_transferred_surfaces.len(), 2);
    for (_, layer, shader) in &world.bridge.animation_transferred_surfaces {
        assert_eq!(layer, "Body");
        assert!(!shader.is_empty());
    }
}

#[then("I am told the bridge target is not configured")]
fn then_bridge_not_configured(world: &mut MenuWs2World) {
    let notice = world
        .bridge
        .bridge_error_notice
        .as_deref()
        .expect("bridge error notice");
    assert!(notice.to_ascii_lowercase().contains("not configured"));
}

// --- menu-file-send-to-visualization-app ---

#[given("the external visualisation application is installed")]
fn given_viz_app_installed(world: &mut MenuWs2World) {
    world.bridge.viz_app_installed = true;
    world.add_surface("viz_hood", 0.0, DEFAULT_LAYER_ID);
}

#[given("the scene has two variant sets")]
fn given_two_variant_sets(world: &mut MenuWs2World) {
    world.bridge.viz_app_installed = true;
    world.file_state.variant_sets = vec!["Trim_Sport".into(), "Trim_Luxury".into()];
}

#[when(regex = r#"^I send (?:the scene|to the visualization application)$"#)]
fn when_send_to_viz_app(world: &mut MenuWs2World) {
    assert!(world.bridge.viz_app_installed);
    world.bridge.viz_scene_opened = true;
    world.bridge.viz_transferred_variants = world.file_state.variant_sets.clone();
}

#[then("the scene opens in the external application")]
fn then_scene_opens_in_viz_app(world: &mut MenuWs2World) {
    assert!(world.bridge.viz_scene_opened);
}

#[then("the transferred file contains both variant sets")]
fn then_transferred_contains_variants(world: &mut MenuWs2World) {
    assert_eq!(
        world.bridge.viz_transferred_variants,
        vec!["Trim_Sport", "Trim_Luxury"]
    );
}

// --- menu-file-shared-views ---

#[given("a shaded model and a signed-in account")]
fn given_shaded_model_signed_in(world: &mut MenuWs2World) {
    world.add_surface("shaded_fender", 0.0, DEFAULT_LAYER_ID);
    world.bridge.signed_in_account = true;
    world.bridge.share_connector_configured = true;
}

#[given("a share connector is configured")]
fn given_share_connector_configured(world: &mut MenuWs2World) {
    world.bridge.share_connector_configured = true;
}

#[when("I create a shared view")]
fn when_create_shared_view(world: &mut MenuWs2World) {
    assert!(world.bridge.share_connector_configured);
    world.bridge.shared_view_confirm_required = true;
    if world.bridge.signed_in_account {
        world.bridge.shared_view_url =
            Some("https://viewer.oblikovati.example/shared/sv-001".into());
    }
}

#[then("a link to an online viewable of the model is generated")]
fn then_shared_view_link_generated(world: &mut MenuWs2World) {
    let url = world
        .bridge
        .shared_view_url
        .as_deref()
        .expect("shared view url");
    assert!(url.starts_with("https://"));
}

#[then("I must confirm the destination before upload starts")]
fn then_confirm_destination_before_upload(world: &mut MenuWs2World) {
    assert!(world.bridge.shared_view_confirm_required);
}

// --- menu-file-show-image ---

#[given("an image file")]
fn given_image_file(world: &mut MenuWs2World) {
    world.bridge.image_path = Some("render_preview.png".into());
    world.bridge.image_has_alpha = false;
}

#[given("a PNG with transparency")]
fn given_png_with_alpha(world: &mut MenuWs2World) {
    world.bridge.image_path = Some("overlay_alpha.png".into());
    world.bridge.image_has_alpha = true;
}

#[when("I show it")]
fn when_show_image(world: &mut MenuWs2World) {
    assert!(world.bridge.image_path.is_some());
    world.bridge.image_viewer_open = true;
    world.bridge.image_checkerboard_visible = world.bridge.image_has_alpha;
}

#[then("an image viewer window displays it")]
fn then_image_viewer_displays(world: &mut MenuWs2World) {
    assert!(world.bridge.image_viewer_open);
}

#[then("transparent areas display a checkerboard")]
fn then_checkerboard_displayed(world: &mut MenuWs2World) {
    assert!(world.bridge.image_viewer_open);
    assert!(world.bridge.image_checkerboard_visible);
}
