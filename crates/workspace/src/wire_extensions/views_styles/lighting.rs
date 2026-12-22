// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `lighting.*` and `view.getShadows` / `view.setShadows`.

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::{
        ABOVE_SHADOW, DIRECTIONAL_LIGHT, ENVIRONMENT_SHADOW, GROUND_SHADOW,
        IMAGE_BASED_LIGHTING_STYLE, LightDefinitionTypeEnum, MODEL_SPACE_LIGHT, NO_GROUND_SHADOW,
        POINT_LIGHT, Point, Rgba, SPOT_LIGHT, STANDARD_LIGHTING_STYLE, Vector,
    },
    wire::{
        AddLightArgs, LightInfo, LightListResult, LightingStyleInfo, LightingStyleListResult,
        LightingStyleView, SetLightArgs, SetLightingStyleArgs, ShadowSettings,
    },
};

struct LightingPreset {
    name: &'static str,
    style: LightingStyleView,
    lights: Vec<LightInfo>,
    shadows: ShadowSettings,
}

pub(crate) struct LightingState {
    active_name: String,
    style: LightingStyleView,
    lights: Vec<LightInfo>,
    shadows: ShadowSettings,
}

impl Default for LightingState {
    fn default() -> Self {
        let preset = preset_by_name("Default").unwrap_or_else(default_preset);
        Self {
            active_name: preset.name.to_string(),
            style: preset.style,
            lights: preset.lights,
            shadows: preset.shadows,
        }
    }
}

fn gallery_names() -> [&'static str; 6] {
    [
        "Default",
        "Cool Light",
        "Warm Light",
        "Three Point",
        "Sun",
        "Outdoors",
    ]
}

fn directional_light(index: i64, dir: [f64; 3], color: [f32; 3], intensity: f64) -> LightInfo {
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
        name: "Default",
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

fn preset_by_name(name: &str) -> Option<LightingPreset> {
    let white = [1.0_f32, 1.0, 1.0];
    match name {
        "Default" => Some(default_preset()),
        "Cool Light" => Some(LightingPreset {
            name: "Cool Light",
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
            name: "Warm Light",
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
            name: "Three Point",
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
            name: "Sun",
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
            name: "Outdoors",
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

fn is_valid_light_definition(def: LightDefinitionTypeEnum) -> bool {
    def == DIRECTIONAL_LIGHT || def == POINT_LIGHT || def == SPOT_LIGHT
}

impl LightingState {
    pub(crate) fn get_style(&self) -> Result<Vec<u8>, Error> {
        encode(&self.style)
    }

    pub(crate) fn set_style(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetLightingStyleArgs = decode(method, request)?;
        let preset = preset_by_name(&args.name).ok_or_else(|| {
            Error(format!(
                "lighting.setStyle: unknown lighting style {:?}",
                args.name
            ))
        })?;
        self.active_name = preset.name.to_string();
        self.style = preset.style;
        self.lights = preset.lights;
        self.shadows = preset.shadows;
        encode(&self.style)
    }

    pub(crate) fn list_styles(&self) -> Result<Vec<u8>, Error> {
        let styles = gallery_names()
            .into_iter()
            .map(|name| LightingStyleInfo {
                name: name.to_string(),
                active: name == self.active_name,
            })
            .collect();
        encode(&LightingStyleListResult {
            styles: Some(styles),
        })
    }

    pub(crate) fn list_lights(&self) -> Result<Vec<u8>, Error> {
        encode(&LightListResult {
            lights: Some(self.lights.clone()),
        })
    }

    pub(crate) fn add_light(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: AddLightArgs = decode(method, request)?;
        if !is_valid_light_definition(args.definition_type) {
            return Err(Error(format!(
                "lighting.addLight: unknown LightDefinitionTypeEnum {}",
                args.definition_type.0
            )));
        }
        let index = i64::try_from(self.lights.len()).unwrap_or(i64::MAX);
        let mut light = directional_light(index, [0.0, 0.0, 1.0], [1.0, 1.0, 1.0], 1.0);
        light.light_definition_type = args.definition_type;
        if args.definition_type == SPOT_LIGHT {
            light.spot_inner_angle = 0.25;
            light.spot_outer_angle = 0.5;
        }
        self.lights.push(light.clone());
        encode(&light)
    }

    pub(crate) fn set_light(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetLightArgs = decode(method, request)?;
        let idx = usize::try_from(args.index).map_err(|_| {
            Error(format!(
                "lighting.setLight: light index {} out of range",
                args.index
            ))
        })?;
        let slot = self.lights.get_mut(idx).ok_or_else(|| {
            Error(format!(
                "lighting.setLight: light index {} out of range",
                args.index
            ))
        })?;
        let mut light = args.light;
        light.index = args.index;
        if light.light_type.0 == 0 {
            light.light_type = MODEL_SPACE_LIGHT;
        }
        if light.light_definition_type.0 == 0 {
            light.light_definition_type = DIRECTIONAL_LIGHT;
        }
        *slot = light.clone();
        encode(&light)
    }

    pub(crate) fn get_shadows(&self) -> Result<Vec<u8>, Error> {
        encode(&self.shadows)
    }

    pub(crate) fn set_shadows(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let shadows: ShadowSettings = decode(method, request)?;
        self.shadows = shadows.clone();
        self.style.shadow_density = shadows.density;
        self.style.shadow_softness = shadows.softness;
        encode(&self.shadows)
    }
}
