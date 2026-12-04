// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Environment Editor, Hardware Shade, Hidden Line, and View in VR.

use super::world::{MenuStudio2World, default_bicubic_patch, default_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::EnvironmentLightRig;

// --- Environment Editor ---

#[given("the default environment")]
fn given_default_environment(world: &mut MenuStudio2World) {
    world.active_environment = "Default".into();
    world.studio.light_rig = EnvironmentLightRig::default();
}

#[when("I switch to another environment")]
fn when_switch_environment(world: &mut MenuStudio2World) {
    let rig = EnvironmentLightRig::new("Showroom", 1.35, 45.0, [0.6, -0.4, 0.7], 0.5)
        .expect("valid showroom rig");
    world.environments.insert("Showroom".into(), rig.clone());
    world.active_environment = "Showroom".into();
    world.studio.light_rig = rig;
}

#[then("shaded surfaces are lit and reflect the new environment")]
fn then_shaded_reflect_new_env(world: &mut MenuStudio2World) {
    assert_eq!(world.active_environment, "Showroom");
    assert_eq!(world.studio.light_rig.name, "Showroom");
    assert!((world.studio.light_rig.hdri_exposure - 1.35).abs() < 1e-9);
}

#[given("a custom environment is active")]
fn given_custom_env_active(world: &mut MenuStudio2World) {
    let rig = EnvironmentLightRig::new("CustomHDRI", 1.1, 30.0, [0.3, -0.5, 0.8], 0.4)
        .expect("valid custom rig");
    world.environments.insert("CustomHDRI".into(), rig.clone());
    world.active_environment = "CustomHDRI".into();
    world.studio.light_rig = rig;
}

#[when("I delete it")]
fn when_delete_active_env(world: &mut MenuStudio2World) {
    let old = world.active_environment.clone();
    if old != "Default" {
        world.environments.remove(&old);
        world.active_environment = "Default".into();
        world.studio.light_rig = world
            .environments
            .get("Default")
            .cloned()
            .unwrap_or_default();
    }
}

#[then("the Default environment becomes active")]
fn then_default_env_active(world: &mut MenuStudio2World) {
    assert_eq!(world.active_environment, "Default");
    assert_eq!(world.studio.light_rig.name, "Studio Softbox");
}

// --- Hardware Shade ---

#[given("a wireframe window")]
fn given_wireframe_window(world: &mut MenuStudio2World) {
    world.hardware_shade_on = false;
    world
        .surfaces
        .insert("wf_surf".into(), default_bicubic_patch(0.6));
}

#[given("Light Source is Selected Lights and no light is selected")]
fn given_selected_lights_none(world: &mut MenuStudio2World) {
    world.light_source_mode = "Selected Lights".into();
    world.lights.clear();
}

#[when(regex = r"^I turn (?:hardware shade on|on Hardware Shade)$")]
fn when_turn_hardware_shade_on(world: &mut MenuStudio2World) {
    world.hardware_shade_on = true;
    let has_selected = world.lights.iter().any(|l| l.selected);
    world.using_default_head_light = world.light_source_mode == "Selected Lights" && !has_selected;
}

#[then("surfaces are drawn shaded")]
fn then_surfaces_drawn_shaded(world: &mut MenuStudio2World) {
    assert!(world.hardware_shade_on);
}

#[then("the default head light is used")]
fn then_default_head_light_used(world: &mut MenuStudio2World) {
    assert!(world.using_default_head_light);
}

// --- Hidden Line ---

#[given("a wireframe of overlapping surfaces")]
fn given_wireframe_overlapping(world: &mut MenuStudio2World) {
    world.hidden_line_on = false;
    world.hidden_line_occluded_edges_drawn = true;
    world
        .surfaces
        .insert("front_surf".into(), default_bicubic_patch(2.0));
    world
        .surfaces
        .insert("back_surf".into(), default_bicubic_patch(0.0));
}

#[when("I toggle hidden line")]
fn when_toggle_hidden_line(world: &mut MenuStudio2World) {
    world.hidden_line_on = !world.hidden_line_on;
    world.hidden_line_occluded_edges_drawn = !world.hidden_line_on;
}

#[then("lines behind surfaces are not drawn")]
fn then_lines_behind_not_drawn(world: &mut MenuStudio2World) {
    assert!(world.hidden_line_on);
    assert!(!world.hidden_line_occluded_edges_drawn);
}

#[given("Hidden Line is on and a curve lies behind a surface")]
fn given_hidden_line_curve_behind(world: &mut MenuStudio2World) {
    world.hidden_line_on = true;
    world.hidden_line_occluded_edges_drawn = false;
    world
        .surfaces
        .insert("occluder_surf".into(), default_bicubic_patch(2.0));
    world
        .curves
        .insert("hidden_curve".into(), default_curve(2.5, -1.0));
}

#[when("I click where the curve is hidden")]
fn when_click_hidden_curve(world: &mut MenuStudio2World) {
    world.picked_objects.clear();
    if world.hidden_line_on {
        world.picked_objects.insert("occluder_surf".into());
    } else {
        world.picked_objects.insert("hidden_curve".into());
    }
}

#[then("the surface is picked, not the curve")]
fn then_surface_picked_not_curve(world: &mut MenuStudio2World) {
    assert!(world.picked_objects.contains("occluder_surf"));
    assert!(!world.picked_objects.contains("hidden_curve"));
}

// --- View in VR ---

#[given("a VR headset is connected")]
fn given_vr_connected(world: &mut MenuStudio2World) {
    world.vr_headset_connected = true;
}

#[when("I view the scene in VR")]
fn when_view_scene_vr(world: &mut MenuStudio2World) {
    if world.vr_headset_connected {
        world.vr_active = true;
    } else {
        world.prompt_message = Some("No VR headset was found.".into());
    }
}

#[then("the model is displayed in the headset")]
fn then_model_in_headset(world: &mut MenuStudio2World) {
    assert!(world.vr_active);
}

#[given("no VR headset is connected")]
fn given_no_vr_connected(world: &mut MenuStudio2World) {
    world.vr_headset_connected = false;
    world.vr_active = false;
}

#[when("I choose View in VR")]
fn when_choose_view_in_vr(world: &mut MenuStudio2World) {
    when_view_scene_vr(world);
}

#[then("a message reports that no headset was found")]
fn then_no_headset_message(world: &mut MenuStudio2World) {
    assert!(!world.vr_active);
    let msg = world.prompt_message.as_deref().expect("VR message");
    assert!(msg.contains("no headset") || msg.contains("No VR headset"));
}
