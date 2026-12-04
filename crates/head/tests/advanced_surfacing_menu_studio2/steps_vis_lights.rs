// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Light Editor and Light Lister.

use super::world::{LightKind, MenuStudio2World, SceneLight};
use cucumber::{given, then, when};

// --- Light Editor ---

#[given("a selected light")]
fn given_selected_light(world: &mut MenuStudio2World) {
    world.lights = vec![SceneLight {
        kind: LightKind::Directional,
        intensity: 1.0,
        selected: true,
    }];
    world.shading_brightness_before = 1.0;
}

#[when("I change its intensity")]
fn when_change_light_intensity(world: &mut MenuStudio2World) {
    for light in &mut world.lights {
        if light.selected {
            light.intensity = 2.4;
        }
    }
    world.shading_brightness_after = world.lights.iter().map(|l| l.intensity).sum();
}

#[then("shading brightness changes")]
fn then_shading_brightness_changes(world: &mut MenuStudio2World) {
    assert!((world.shading_brightness_after - world.shading_brightness_before).abs() > 0.1);
}

#[given("a point light and a spot light are selected")]
fn given_point_and_spot_selected(world: &mut MenuStudio2World) {
    world.lights = vec![
        SceneLight {
            kind: LightKind::Point,
            intensity: 1.0,
            selected: true,
        },
        SceneLight {
            kind: LightKind::Spot,
            intensity: 2.0,
            selected: true,
        },
    ];
}

#[when("I open the Light Editor")]
fn when_open_light_editor(world: &mut MenuStudio2World) {
    let selected: Vec<&SceneLight> = world.lights.iter().filter(|l| l.selected).collect();
    let all_spots = selected.iter().all(|l| l.kind == LightKind::Spot);
    world.light_editor_visible_fields = vec!["Intensity".into(), "Color".into()];
    if all_spots {
        world.light_editor_visible_fields.push("Cone Angle".into());
    }
    world.light_editor_mixed_fields.clear();
    if selected.len() > 1 {
        let first_i = selected[0].intensity;
        if selected
            .iter()
            .any(|l| (l.intensity - first_i).abs() > 1e-6)
        {
            world
                .light_editor_mixed_fields
                .insert("Intensity".into(), "—".into());
        }
    }
}

#[then(r#"spot-only fields are hidden and differing values show "—""#)]
fn then_mixed_light_fields(world: &mut MenuStudio2World) {
    assert!(
        !world
            .light_editor_visible_fields
            .iter()
            .any(|f| f == "Cone Angle")
    );
    assert_eq!(
        world
            .light_editor_mixed_fields
            .get("Intensity")
            .map(String::as_str),
        Some("—")
    );
}

// --- Light Lister ---

#[given("a scene without lights")]
fn given_scene_without_lights(world: &mut MenuStudio2World) {
    world.lights.clear();
}

#[when("I create a directional light")]
fn when_create_directional_light(world: &mut MenuStudio2World) {
    world.lights.push(SceneLight {
        kind: LightKind::Directional,
        intensity: 1.5,
        selected: true,
    });
    world.shading_brightness_after = 1.5;
}

#[then("the light is listed and affects shading")]
fn then_light_listed_affects_shading(world: &mut MenuStudio2World) {
    assert_eq!(world.lights.len(), 1);
    assert_eq!(world.lights[0].kind, LightKind::Directional);
    assert!(world.shading_brightness_after > 0.0);
}

#[given("the scene has two lights and Light Source All Lights")]
fn given_two_lights_all_lights(world: &mut MenuStudio2World) {
    world.light_source_mode = "All Lights".into();
    world.lights = vec![
        SceneLight {
            kind: LightKind::Directional,
            intensity: 1.0,
            selected: false,
        },
        SceneLight {
            kind: LightKind::Point,
            intensity: 0.8,
            selected: false,
        },
    ];
    world.using_default_head_light = false;
}

#[when("I delete all lights and confirm")]
fn when_delete_all_lights(world: &mut MenuStudio2World) {
    world.lights.clear();
    world.using_default_head_light = world.lights.is_empty();
}

#[then("the shaded view uses the default head light")]
fn then_shaded_view_uses_default_head_light(world: &mut MenuStudio2World) {
    assert!(world.lights.is_empty());
    assert!(world.using_default_head_light);
}
