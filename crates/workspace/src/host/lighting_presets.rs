// SPDX-License-Identifier: GPL-2.0-only
//! Built-in lighting styles of `lighting.setStyle`: style values, light rig, and shadows.

use oblikovati_api::{
    types::{
        ABOVE_SHADOW, DIRECTIONAL_LIGHT, ENVIRONMENT_SHADOW, GROUND_SHADOW,
        IMAGE_BASED_LIGHTING_STYLE, MODEL_SPACE_LIGHT, NO_GROUND_SHADOW, Point, Rgba,
        STANDARD_LIGHTING_STYLE, Vector,
    },
    wire::{LightInfo, LightingStyleView, ShadowSettings},
};

/// Name of the style that is active before any `lighting.setStyle`.
pub(super) const DEFAULT_LIGHTING_STYLE: &str = "Default";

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
        color: Rgba {
            r: color[0],
            g: color[1],
            b: color[2],
            a: 1.0,
        },
        intensity,
        direction: Vector {
            x: dir[0],
            y: dir[1],
            z: dir[2],
        },
        position: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        spot_inner_angle: 0.0,
        spot_outer_angle: 0.0,
        attenuation: [1.0, 0.0, 0.0],
    }
}

fn soft_shadows() -> ShadowSettings {
    ShadowSettings {
        ground_shadow: NO_GROUND_SHADOW,
        object_shadows: true,
        ambient_shadows: true,
        density: 0.5,
        softness: 0.5,
    }
}

fn default_preset() -> LightingPreset {
    LightingPreset {
        style: LightingStyleView {
            name: "Default".into(),
            style_type: STANDARD_LIGHTING_STYLE,
            ambience: 0.18,
            brightness: 1.0,
            exposure: 1.0,
            ibl_brightness: 0.0,
            ibl_rotation: 0.0,
            shadow_density: 0.0,
            shadow_softness: 0.0,
            shadow_dir: ABOVE_SHADOW,
        },
        lights: vec![directional_light(0, [0.4, 0.6, 0.8], [1.0, 1.0, 1.0], 3.0)],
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
    let white = [1.0_f32, 1.0, 1.0];
    match name {
        "Default" => Some(default_preset()),
        "Cool Light" => Some(LightingPreset {
            style: LightingStyleView {
                name: "Cool Light".into(),
                style_type: STANDARD_LIGHTING_STYLE,
                ambience: 0.22,
                brightness: 1.0,
                exposure: 1.0,
                ibl_brightness: 0.0,
                ibl_rotation: 0.0,
                shadow_density: 0.5,
                shadow_softness: 0.5,
                shadow_dir: ABOVE_SHADOW,
            },
            lights: vec![
                directional_light(0, [0.5, 0.7, 0.8], [0.85, 0.92, 1.0], 2.6),
                directional_light(1, [-0.6, 0.3, 0.5], [0.7, 0.78, 0.9], 1.0),
            ],
            shadows: soft_shadows(),
        }),
        "Warm Light" => Some(LightingPreset {
            style: LightingStyleView {
                name: "Warm Light".into(),
                style_type: STANDARD_LIGHTING_STYLE,
                ambience: 0.22,
                brightness: 1.0,
                exposure: 1.0,
                ibl_brightness: 0.0,
                ibl_rotation: 0.0,
                shadow_density: 0.5,
                shadow_softness: 0.5,
                shadow_dir: ABOVE_SHADOW,
            },
            lights: vec![
                directional_light(0, [0.5, 0.7, 0.8], [1.0, 0.95, 0.85], 2.6),
                directional_light(1, [-0.6, 0.3, 0.5], [0.95, 0.85, 0.7], 1.0),
            ],
            shadows: soft_shadows(),
        }),
        "Three Point" => Some(LightingPreset {
            style: LightingStyleView {
                name: "Three Point".into(),
                style_type: STANDARD_LIGHTING_STYLE,
                ambience: 0.16,
                brightness: 1.0,
                exposure: 1.0,
                ibl_brightness: 0.0,
                ibl_rotation: 0.0,
                shadow_density: 0.5,
                shadow_softness: 0.5,
                shadow_dir: ABOVE_SHADOW,
            },
            lights: vec![
                directional_light(0, [0.5, 0.6, 0.9], white, 2.8),
                directional_light(1, [-0.7, 0.2, 0.6], white, 1.2),
                directional_light(2, [0.1, -0.8, -0.6], white, 1.5),
            ],
            shadows: soft_shadows(),
        }),
        "Sun" => Some(LightingPreset {
            style: LightingStyleView {
                name: "Sun".into(),
                style_type: STANDARD_LIGHTING_STYLE,
                ambience: 0.08,
                brightness: 1.0,
                exposure: 1.0,
                ibl_brightness: 0.0,
                ibl_rotation: 0.0,
                shadow_density: 0.7,
                shadow_softness: 0.2,
                shadow_dir: ABOVE_SHADOW,
            },
            lights: vec![directional_light(0, [0.6, 0.8, 0.5], [1.0, 0.97, 0.9], 4.0)],
            shadows: ShadowSettings {
                ground_shadow: GROUND_SHADOW,
                object_shadows: true,
                ambient_shadows: false,
                density: 0.7,
                softness: 0.2,
            },
        }),
        "Outdoors" => Some(LightingPreset {
            style: LightingStyleView {
                name: "Outdoors".into(),
                style_type: IMAGE_BASED_LIGHTING_STYLE,
                ambience: 0.2,
                brightness: 1.0,
                exposure: 1.0,
                ibl_brightness: 1.0,
                ibl_rotation: 0.0,
                shadow_density: 0.6,
                shadow_softness: 0.35,
                shadow_dir: ENVIRONMENT_SHADOW,
            },
            lights: vec![
                directional_light(0, [0.6, 0.8, 0.5], [1.0, 0.97, 0.9], 3.2),
                directional_light(1, [-0.3, 0.2, 0.9], [0.7, 0.8, 1.0], 0.8),
            ],
            shadows: ShadowSettings {
                ground_shadow: GROUND_SHADOW,
                object_shadows: true,
                ambient_shadows: true,
                density: 0.6,
                softness: 0.35,
            },
        }),
        _ => None,
    }
}
