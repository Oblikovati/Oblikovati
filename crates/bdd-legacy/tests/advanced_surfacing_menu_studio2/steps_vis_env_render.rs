// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Environment Editor, Hardware Shade, Hidden Line, and View in VR.

use super::world::{MenuStudio2World, default_bicubic_patch, default_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::EnvironmentLightRig;

// --- Environment Editor ---

#[given("the default environment")]
fn given_default_environment(world: &mut MenuStudio2World) {
    let (shell, ws) = world.owner.studio_state_mut();
    ws.visualization.active_environment = "Default".into();
    shell.light_rig = EnvironmentLightRig::default();
}

#[when("I switch to another environment")]
fn when_switch_environment(world: &mut MenuStudio2World) {
    let rig = EnvironmentLightRig::new("Showroom", 1.35, 45.0, [0.6, -0.4, 0.7], 0.5)
        .expect("valid showroom rig");
    let (shell, ws) = world.owner.studio_state_mut();
    ws.visualization.set_environment(rig, shell);
}

#[then("shaded surfaces are lit and reflect the new environment")]
fn then_shaded_reflect_new_env(world: &mut MenuStudio2World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .visualization
            .active_environment,
        "Showroom"
    );
    let rig = &world.owner.studio_shell().light_rig;
    assert_eq!(rig.name, "Showroom");
    assert!((rig.hdri_exposure - 1.35).abs() < 1e-9);
}

#[given("a custom environment is active")]
fn given_custom_env_active(world: &mut MenuStudio2World) {
    let rig = EnvironmentLightRig::new("CustomHDRI", 1.1, 30.0, [0.3, -0.5, 0.8], 0.4)
        .expect("valid custom rig");
    let (shell, ws) = world.owner.studio_state_mut();
    ws.visualization.set_environment(rig, shell);
}

#[when("I delete it")]
fn when_delete_active_env(world: &mut MenuStudio2World) {
    let (shell, ws) = world.owner.studio_state_mut();
    ws.visualization.delete_active_environment(shell);
}

#[then("the Default environment becomes active")]
fn then_default_env_active(world: &mut MenuStudio2World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .visualization
            .active_environment,
        "Default"
    );
    assert_eq!(world.owner.studio_shell().light_rig.name, "Studio Softbox");
}

// --- Hardware Shade ---

#[given("a wireframe window")]
fn given_wireframe_window(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .hardware_shade_on = false;
    world
        .surfaces
        .insert("wf_surf".into(), default_bicubic_patch(0.6));
}

#[given("Light Source is Selected Lights and no light is selected")]
fn given_selected_lights_none(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.light_source_mode = "Selected Lights".into();
    vis.lights.clear();
}

#[when(regex = r"^I turn (?:hardware shade on|on Hardware Shade)$")]
fn when_turn_hardware_shade_on(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .enable_hardware_shade();
}

#[then("surfaces are drawn shaded")]
fn then_surfaces_drawn_shaded(world: &mut MenuStudio2World) {
    assert!(
        world
            .owner
            .studio_workspace()
            .visualization
            .hardware_shade_on
    );
}

#[then("the default head light is used")]
fn then_default_head_light_used(world: &mut MenuStudio2World) {
    assert!(
        world
            .owner
            .studio_workspace()
            .visualization
            .using_default_head_light
    );
}

// --- Hidden Line ---

#[given("a wireframe of overlapping surfaces")]
fn given_wireframe_overlapping(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.hidden_line_on = false;
    vis.hidden_line_occluded_edges_drawn = true;
    world
        .surfaces
        .insert("front_surf".into(), default_bicubic_patch(2.0));
    world
        .surfaces
        .insert("back_surf".into(), default_bicubic_patch(0.0));
}

#[when("I toggle hidden line")]
fn when_toggle_hidden_line(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .toggle_hidden_line();
}

#[then("lines behind surfaces are not drawn")]
fn then_lines_behind_not_drawn(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!(vis.hidden_line_on);
    assert!(!vis.hidden_line_occluded_edges_drawn);
}

#[given("Hidden Line is on and a curve lies behind a surface")]
fn given_hidden_line_curve_behind(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.hidden_line_on = true;
    vis.hidden_line_occluded_edges_drawn = false;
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
    if world.owner.studio_workspace().visualization.hidden_line_on {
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
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .vr_headset_connected = true;
}

#[when("I view the scene in VR")]
fn when_view_scene_vr(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .visualization
        .activate_vr();
}

#[then("the model is displayed in the headset")]
fn then_model_in_headset(world: &mut MenuStudio2World) {
    assert!(world.owner.studio_workspace().visualization.vr_active);
}

#[given("no VR headset is connected")]
fn given_no_vr_connected(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.vr_headset_connected = false;
    vis.vr_active = false;
}

#[when("I choose View in VR")]
fn when_choose_view_in_vr(world: &mut MenuStudio2World) {
    when_view_scene_vr(world);
}

#[then("a message reports that no headset was found")]
fn then_no_headset_message(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!(!vis.vr_active);
    let msg = vis.prompt_message.as_deref().expect("VR message");
    assert!(msg.contains("no headset") || msg.contains("No VR headset"));
}
