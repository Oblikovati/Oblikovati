// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `lighting.*` and `environment.*` served by [`crate::WorkspaceHost`]: the
//! one store of studio lights, lighting style, and lighting environment (#4304, #4308).

use super::{
    decode_wire_arguments, encode_wire_reply,
    lighting_presets::{DEFAULT_LIGHTING_STYLE, directional_light, gallery_names, preset_by_name},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    types::{
        DIRECTIONAL_LIGHT, LightDefinitionTypeEnum, MODEL_SPACE_LIGHT, POINT_LIGHT, SPOT_LIGHT,
    },
    wire::*,
};

/// Environment preset used when `environment.set` names none, and before any set.
const DEFAULT_ENVIRONMENT_PRESET: &str = "studio";

/// Environment presets in gallery order.
const ENVIRONMENT_PRESETS: [&str; 6] = ["None", "Sky", "Studio", "Outdoors", "Overcast", "Sunset"];

/// Cone half-angles (radians) of a new spot light.
const NEW_SPOT_ANGLES: [f64; 2] = [0.25, 0.5];

/// Studio lights and lighting environment of the workspace, kept apart from view tabs.
#[derive(Clone, Debug)]
pub(crate) struct StudioLightingState {
    style: LightingStyleView,
    pub(crate) lights: Vec<LightInfo>,
    pub(crate) environment: EnvironmentView,
}

impl Default for StudioLightingState {
    fn default() -> Self {
        let style = preset_by_name(DEFAULT_LIGHTING_STYLE).map(|preset| preset.style);
        Self {
            style: style.unwrap_or_default(),
            lights: Vec::new(),
            environment: EnvironmentView {
                preset: DEFAULT_ENVIRONMENT_PRESET.to_owned(),
                intensity: 1.0,
                ..EnvironmentView::default()
            },
        }
    }
}

pub(super) const METHODS: &[&str] = &[
    METHOD_LIGHTING_GET_STYLE,
    METHOD_LIGHTING_SET_STYLE,
    METHOD_LIGHTING_LIST_STYLES,
    METHOD_LIGHTING_ADD_LIGHT,
    METHOD_LIGHTING_LIST_LIGHTS,
    METHOD_LIGHTING_SET_LIGHT,
    METHOD_ENVIRONMENT_SET,
    METHOD_ENVIRONMENT_GET,
    METHOD_ENVIRONMENT_LIST_PRESETS,
    METHOD_ENVIRONMENT_LOAD_IMAGE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_LIGHTING_SET_STYLE {
        return Some(set_style(ws, request));
    }
    let state = &mut ws.studio_lighting;
    Some(match method {
        METHOD_LIGHTING_GET_STYLE => encode_wire_reply(&state.style),
        METHOD_LIGHTING_LIST_STYLES => list_styles(state),
        METHOD_LIGHTING_ADD_LIGHT => add_light(state, request),
        METHOD_LIGHTING_SET_LIGHT => set_light(state, request),
        METHOD_LIGHTING_LIST_LIGHTS => encode_wire_reply(&LightListResult {
            lights: Some(state.lights.clone()),
        }),
        METHOD_ENVIRONMENT_SET => environment_set(state, request),
        METHOD_ENVIRONMENT_GET => encode_wire_reply(&state.environment),
        METHOD_ENVIRONMENT_LIST_PRESETS => list_presets(state),
        METHOD_ENVIRONMENT_LOAD_IMAGE => load_image(state, request),
        _ => return None,
    })
}

/// A style replaces the light rig and the view shadows, because it is one complete look.
fn set_style(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetLightingStyleArgs = decode_wire_arguments(METHOD_LIGHTING_SET_STYLE, request)?;
    let preset = preset_by_name(&args.name).ok_or_else(|| {
        Error(format!(
            "lighting.setStyle: style {:?}: expected one of {:?}",
            args.name,
            gallery_names()
        ))
    })?;
    ws.set_shadows(preset.shadows);
    ws.studio_lighting.lights = preset.lights;
    ws.studio_lighting.style = preset.style;
    encode_wire_reply(&ws.studio_lighting.style)
}

fn list_styles(state: &StudioLightingState) -> Result<Vec<u8>, Error> {
    let styles = gallery_names().map(|name| LightingStyleInfo {
        name: name.to_owned(),
        active: name == state.style.name,
    });
    encode_wire_reply(&LightingStyleListResult {
        styles: Some(styles.to_vec()),
    })
}

fn add_light(state: &mut StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddLightArgs = decode_wire_arguments(METHOD_LIGHTING_ADD_LIGHT, request)?;
    require_light_kind(METHOD_LIGHTING_ADD_LIGHT, args.definition_type)?;
    let index = state.lights.len() as i64;
    let mut light = directional_light(index, [0.0, 0.0, 1.0], [1.0; 3], 1.0);
    light.light_definition_type = args.definition_type;
    if args.definition_type == SPOT_LIGHT {
        [light.spot_inner_angle, light.spot_outer_angle] = NEW_SPOT_ANGLES;
    }
    state.lights.push(light.clone());
    encode_wire_reply(&light)
}

fn set_light(state: &mut StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetLightArgs = decode_wire_arguments(METHOD_LIGHTING_SET_LIGHT, request)?;
    let count = state.lights.len();
    let slot = usize::try_from(args.index)
        .ok()
        .and_then(|index| state.lights.get_mut(index))
        .ok_or_else(|| {
            Error(format!(
                "lighting.setLight: index {}: expected a light index below {count}",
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
    require_light_kind(METHOD_LIGHTING_SET_LIGHT, light.light_definition_type)?;
    *slot = light.clone();
    encode_wire_reply(&light)
}

fn require_light_kind(method: &str, kind: LightDefinitionTypeEnum) -> Result<(), Error> {
    if [DIRECTIONAL_LIGHT, POINT_LIGHT, SPOT_LIGHT].contains(&kind) {
        return Ok(());
    }
    Err(Error(format!(
        "{method}: light definition type {}: expected directional, point, or spot",
        kind.0
    )))
}

fn environment_set(state: &mut StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetEnvironmentArgs = decode_wire_arguments(METHOD_ENVIRONMENT_SET, request)?;
    let preset = match args.preset.trim() {
        "" => DEFAULT_ENVIRONMENT_PRESET.to_owned(),
        named => named.to_owned(),
    };
    state.environment = EnvironmentView {
        preset,
        file_path: String::new(),
        rotation: args.rotation,
        intensity: args.intensity,
        show_image: args.show_image,
    };
    encode_wire_reply(&state.environment)
}

fn list_presets(state: &StudioLightingState) -> Result<Vec<u8>, Error> {
    let active = &state.environment.preset;
    let presets = ENVIRONMENT_PRESETS.map(|name| EnvironmentPresetInfo {
        name: name.to_owned(),
        active: name.eq_ignore_ascii_case(active),
    });
    encode_wire_reply(&EnvironmentPresetListResult {
        presets: Some(presets.to_vec()),
    })
}

/// Record the image file of the environment. An image replaces the preset.
fn load_image(state: &mut StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: LoadEnvironmentImageArgs =
        decode_wire_arguments(METHOD_ENVIRONMENT_LOAD_IMAGE, request)?;
    let path = args.file_path.trim();
    if !std::path::Path::new(path).is_file() {
        return Err(Error(format!(
            "environment.loadImage: filePath {:?}: expected an existing image file",
            args.file_path
        )));
    }
    state.environment.preset = String::new();
    state.environment.file_path = path.to_owned();
    state.environment.show_image = true;
    if state.environment.intensity == 0.0 {
        state.environment.intensity = 1.0;
    }
    encode_wire_reply(&state.environment)
}
