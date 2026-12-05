// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Light Editor and Light Lister.

use super::world::MenuStudio2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{StudioLightKind, StudioSceneLight};

// --- Light Editor ---

#[given("a selected light")]
fn given_selected_light(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.lights = vec![StudioSceneLight {
        kind: StudioLightKind::Directional,
        intensity: 1.0,
        selected: true,
    }];
    vis.shading_brightness_before = 1.0;
}

#[when("I change its intensity")]
fn when_change_light_intensity(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .set_selected_lights_intensity(2.4);
}

#[then("shading brightness changes")]
fn then_shading_brightness_changes(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!((vis.shading_brightness_after - vis.shading_brightness_before).abs() > 0.1);
}

#[given("a point light and a spot light are selected")]
fn given_point_and_spot_selected(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().visualization.lights = vec![
        StudioSceneLight {
            kind: StudioLightKind::Point,
            intensity: 1.0,
            selected: true,
        },
        StudioSceneLight {
            kind: StudioLightKind::Spot,
            intensity: 2.0,
            selected: true,
        },
    ];
}

#[when("I open the Light Editor")]
fn when_open_light_editor(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .open_light_editor();
}

#[then(r#"spot-only fields are hidden and differing values show "—""#)]
fn then_mixed_light_fields(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!(
        !vis.light_editor_visible_fields
            .iter()
            .any(|f| f == "Cone Angle")
    );
    assert_eq!(
        vis.light_editor_mixed_fields
            .get("Intensity")
            .map(String::as_str),
        Some("—")
    );
}

// --- Light Lister ---

#[given("a scene without lights")]
fn given_scene_without_lights(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .lights
        .clear();
}

#[when("I create a directional light")]
fn when_create_directional_light(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .create_directional_light(1.5);
}

#[then("the light is listed and affects shading")]
fn then_light_listed_affects_shading(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert_eq!(vis.lights.len(), 1);
    assert_eq!(vis.lights[0].kind, StudioLightKind::Directional);
    assert!(vis.shading_brightness_after > 0.0);
}

#[given("the scene has two lights and Light Source All Lights")]
fn given_two_lights_all_lights(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.light_source_mode = "All Lights".into();
    vis.lights = vec![
        StudioSceneLight {
            kind: StudioLightKind::Directional,
            intensity: 1.0,
            selected: false,
        },
        StudioSceneLight {
            kind: StudioLightKind::Point,
            intensity: 0.8,
            selected: false,
        },
    ];
    vis.using_default_head_light = false;
}

#[when("I delete all lights and confirm")]
fn when_delete_all_lights(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .delete_all_lights();
}

#[then("the shaded view uses the default head light")]
fn then_shaded_view_uses_default_head_light(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!(vis.lights.is_empty());
    assert!(vis.using_default_head_light);
}
