// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `lighting.{addLight,listLights}` and `environment.{set,get}` served by
//! [`crate::WorkspaceHost`]: studio lights and the lighting environment of the workspace (#4304).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};

/// Environment preset used when `environment.set` names none, and before any set.
const DEFAULT_ENVIRONMENT_PRESET: &str = "studio";

/// Studio lights and lighting environment of the workspace, kept apart from view tabs.
#[derive(Clone, Debug)]
pub(crate) struct StudioLightingState {
    pub(crate) lights: Vec<LightInfo>,
    pub(crate) environment: EnvironmentView,
}

impl Default for StudioLightingState {
    fn default() -> Self {
        Self {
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
    METHOD_LIGHTING_ADD_LIGHT,
    METHOD_LIGHTING_LIST_LIGHTS,
    METHOD_ENVIRONMENT_SET,
    METHOD_ENVIRONMENT_GET,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let lighting = &mut ws.display.studio_lighting;
    Some(match method {
        METHOD_LIGHTING_ADD_LIGHT => lighting_add_light(lighting, request),
        METHOD_LIGHTING_LIST_LIGHTS => encode_wire_reply(&LightListResult {
            lights: Some(lighting.lights.clone()),
        }),
        METHOD_ENVIRONMENT_SET => environment_set(lighting, request),
        METHOD_ENVIRONMENT_GET => encode_wire_reply(&lighting.environment),
        _ => return None,
    })
}

fn lighting_add_light(state: &mut StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddLightArgs = decode_wire_arguments(METHOD_LIGHTING_ADD_LIGHT, request)?;
    let light = LightInfo {
        index: state.lights.len() as i64,
        light_definition_type: args.definition_type,
        on: true,
        intensity: 1.0,
        ..LightInfo::default()
    };
    state.lights.push(light.clone());
    encode_wire_reply(&light)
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
