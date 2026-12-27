// SPDX-License-Identifier: GPL-2.0-only
//! Built-in lighting styles of `lighting.setStyle`: style values, light rig, and shadows.

use oblikovati_api::{
    types::{
        ABOVE_SHADOW, DIRECTIONAL_LIGHT, MODEL_SPACE_LIGHT, NO_GROUND_SHADOW, Point, Rgba,
        STANDARD_LIGHTING_STYLE, VIEW_SPACE_LIGHT, Vector,
    },
    wire::{LightInfo, LightingStyleView, ShadowSettings},
};

/// One gallery style with the lights and shadows that it sets.
pub(super) struct LightingPreset {
    pub(super) style: LightingStyleView,
    pub(super) lights: Vec<LightInfo>,
    pub(super) shadows: ShadowSettings,
}

/// Gallery order of the built-in styles.
pub(super) fn gallery_names() -> [&'static str; 6] {
    [
        "Default",
        "Cool Light",
        "Warm Light",
        "Three Point",
        "Sun",
        "Outdoors",
    ]
}

fn rgb([r, g, b]: [f32; 3]) -> Rgba {
    Rgba { r, g, b, a: 1.0 }
}

fn dir_vec([x, y, z]: [f64; 3]) -> Vector {
    Vector { x, y, z }
}

pub(super) fn directional_light(
    index: i64,
    dir: [f64; 3],
    color: [f32; 3],
    intensity: f64,
) -> LightInfo {
    LightInfo {
        index,
        light_type: MODEL_SPACE_LIGHT,
        light_definition_type: DIRECTIONAL_LIGHT,
        on: true,
        color: rgb(color),
        intensity,
        direction: dir_vec(dir),
        position: Point::default(),
        spot_inner_angle: 0.0,
        spot_outer_angle: 0.0,
        attenuation: [1.0, 0.0, 0.0],
    }
}

/// The shadows of a face on another one. The view has no shadows on the ground, no ambient
/// shadows, and no soft border, thus a style does not promise them (#4423).
fn object_shadows(density: f64) -> ShadowSettings {
    ShadowSettings {
        ground_shadow: NO_GROUND_SHADOW,
        object_shadows: true,
        ambient_shadows: false,
        density,
        softness: 0.0,
    }
}

fn standard_style(name: &str, ambience: f64, shadow_density: f64) -> LightingStyleView {
    LightingStyleView {
        name: name.into(),
        style_type: STANDARD_LIGHTING_STYLE,
        ambience,
        brightness: 1.0,
        exposure: 1.0,
        ibl_brightness: 0.0,
        ibl_rotation: 0.0,
        shadow_density,
        shadow_softness: 0.0,
        shadow_dir: ABOVE_SHADOW,
    }
}

fn gallery_preset(
    name: &str,
    ambience: f64,
    shadow_density: f64,
    lights: Vec<LightInfo>,
) -> LightingPreset {
    LightingPreset {
        style: standard_style(name, ambience, shadow_density),
        lights,
        shadows: object_shadows(shadow_density),
    }
}

/// The style that is active before any `lighting.setStyle`: a light that follows the camera.
pub(super) fn default_preset() -> LightingPreset {
    let mut light = directional_light(0, [0.4, 0.6, 0.8], [1.0, 1.0, 1.0], 3.0);
    light.light_type = VIEW_SPACE_LIGHT;
    LightingPreset {
        style: standard_style("Default", 0.18, 0.0),
        lights: vec![light],
        shadows: ShadowSettings {
            ground_shadow: NO_GROUND_SHADOW,
            object_shadows: false,
            ambient_shadows: false,
            density: 0.0,
            softness: 0.0,
        },
    }
}

/// Find a gallery style by its exact name. Example: `preset_by_name("Sun")`.
pub(super) fn preset_by_name(name: &str) -> Option<LightingPreset> {
    match name {
        "Default" => Some(default_preset()),
        "Cool Light" => Some(cool_light_preset()),
        "Warm Light" => Some(warm_light_preset()),
        "Three Point" => Some(three_point_preset()),
        "Sun" => Some(sun_preset()),
        "Outdoors" => Some(outdoors_preset()),
        _ => None,
    }
}

fn cool_light_preset() -> LightingPreset {
    let lights = vec![
        directional_light(0, [0.5, 0.7, 0.8], [0.85, 0.92, 1.0], 2.6),
        directional_light(1, [-0.6, 0.3, 0.5], [0.7, 0.78, 0.9], 1.0),
    ];
    gallery_preset("Cool Light", 0.22, 0.5, lights)
}

fn warm_light_preset() -> LightingPreset {
    let lights = vec![
        directional_light(0, [0.5, 0.7, 0.8], [1.0, 0.95, 0.85], 2.6),
        directional_light(1, [-0.6, 0.3, 0.5], [0.95, 0.85, 0.7], 1.0),
    ];
    gallery_preset("Warm Light", 0.22, 0.5, lights)
}

fn three_point_preset() -> LightingPreset {
    let white = [1.0_f32, 1.0, 1.0];
    let lights = vec![
        directional_light(0, [0.5, 0.6, 0.9], white, 2.8),
        directional_light(1, [-0.7, 0.2, 0.6], white, 1.2),
        directional_light(2, [0.1, -0.8, -0.6], white, 1.5),
    ];
    gallery_preset("Three Point", 0.16, 0.5, lights)
}

fn sun_preset() -> LightingPreset {
    let lights = vec![directional_light(0, [0.6, 0.8, 0.5], [1.0, 0.97, 0.9], 4.0)];
    gallery_preset("Sun", 0.08, 0.7, lights)
}

fn outdoors_preset() -> LightingPreset {
    let lights = vec![
        directional_light(0, [0.6, 0.8, 0.5], [1.0, 0.97, 0.9], 3.2),
        directional_light(1, [-0.3, 0.2, 0.9], [0.7, 0.8, 1.0], 0.8),
    ];
    gallery_preset("Outdoors", 0.2, 0.6, lights)
}
