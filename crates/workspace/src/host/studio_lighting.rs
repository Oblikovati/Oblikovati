// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `lighting.*` and `environment.*` served by [`crate::WorkspaceHost`]: the
//! one store of studio lights, lighting style, and lighting environment (#4304, #4308).

use super::{
    decode_wire_arguments, encode_wire_reply,
    lighting_presets::{default_preset, directional_light, gallery_names, preset_by_name},
};
use crate::{DocumentFiles, Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{
        DIRECTIONAL_LIGHT, LightDefinitionTypeEnum, MODEL_SPACE_LIGHT, POINT_LIGHT, SPOT_LIGHT,
        VIEW_SPACE_LIGHT, Vector,
    },
    wire::*,
};

/// The one environment preset: the lights of the scene and no picture around it.
const NO_ENVIRONMENT: &str = "None";

/// Cone half-angles (radians) of a new spot light.
const NEW_SPOT_ANGLES: [f64; 2] = [0.25, 0.5];

/// Studio lights and lighting environment of the workspace, kept apart from view tabs.
#[derive(Clone, Debug)]
pub(crate) struct StudioLightingState {
    pub(crate) style: LightingStyleView,
    pub(crate) lights: Vec<LightInfo>,
    pub(crate) environment: EnvironmentView,
}

impl Default for StudioLightingState {
    fn default() -> Self {
        let preset = default_preset();
        Self {
            style: preset.style,
            lights: preset.lights,
            environment: EnvironmentView {
                preset: NO_ENVIRONMENT.to_owned(),
                intensity: 1.0,
                ..EnvironmentView::default()
            },
        }
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The number of lights that the lighting style gives. They come before the added lights.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).style_light_count(), 1);
    /// ```
    pub fn style_light_count(&self) -> usize {
        let lighting = &self.state.aux.studio_lighting;
        lighting.style_lights().len().min(lighting.lights.len())
    }

    /// Delete the added lights, and give the lights of the style their first values. The
    /// contract has no method that deletes a light.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// workspace.restore_style_lights();
    /// assert_eq!(workspace.lights().len(), workspace.style_light_count());
    /// ```
    pub fn restore_style_lights(&mut self) {
        let lighting = &mut self.state.aux.studio_lighting;
        lighting.lights = lighting.style_lights();
    }
}

impl StudioLightingState {
    fn style_lights(&self) -> Vec<LightInfo> {
        let preset = preset_by_name(&self.style.name);
        preset.unwrap_or_else(default_preset).lights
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
    let state = &mut ws.aux.studio_lighting;
    Some(match method {
        METHOD_LIGHTING_GET_STYLE => encode_wire_reply(&state.style),
        METHOD_LIGHTING_LIST_STYLES => list_styles(state),
        METHOD_LIGHTING_ADD_LIGHT => add_light(state, request),
        METHOD_LIGHTING_SET_LIGHT => set_light(state, request),
        METHOD_LIGHTING_LIST_LIGHTS => list_lights(state, request),
        _ => return try_dispatch_environment(state, method, request),
    })
}

fn try_dispatch_environment(
    state: &mut StudioLightingState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_ENVIRONMENT_SET => environment_set(state, request),
        METHOD_ENVIRONMENT_GET => encode_wire_reply(&state.environment),
        METHOD_ENVIRONMENT_LIST_PRESETS => list_presets(state),
        METHOD_ENVIRONMENT_LOAD_IMAGE => load_image(request),
        _ => return None,
    })
}

fn list_lights(state: &StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListLightsArgs = decode_wire_arguments(METHOD_LIGHTING_LIST_LIGHTS, request)?;
    refuse_document(METHOD_LIGHTING_LIST_LIGHTS, args.document)?;
    let from_style = state.style_lights().len();
    let lights = state.lights.iter().enumerate();
    let lights = lights.map(|(place, light)| LightInfo {
        from_style: place < from_style,
        ..light.clone()
    });
    encode_wire_reply(&LightListResult {
        lights: Some(lights.collect()),
    })
}

/// The lights belong to the session and are the same for each document.
fn refuse_document(method: &str, document: u64) -> Result<(), Error> {
    match document {
        0 => Ok(()),
        id => Err(Error(format!(
            "{method}: document {id}: expected no document, because all documents have the same lights"
        ))),
    }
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
    ws.aux.studio_lighting.lights = preset.lights;
    ws.aux.studio_lighting.style = preset.style;
    encode_wire_reply(&ws.aux.studio_lighting.style)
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
    refuse_document(METHOD_LIGHTING_ADD_LIGHT, args.document)?;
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
    refuse_document(METHOD_LIGHTING_SET_LIGHT, args.document)?;
    let slot = light_slot_mut(state, args.index)?;
    let light = normalize_light(args.index, args.light)?;
    *slot = light.clone();
    encode_wire_reply(&light)
}

fn light_slot_mut(state: &mut StudioLightingState, index: i64) -> Result<&mut LightInfo, Error> {
    let count = state.lights.len();
    usize::try_from(index)
        .ok()
        .and_then(|i| state.lights.get_mut(i))
        .ok_or_else(|| {
            Error(format!(
                "lighting.setLight: index {index}: expected a light index below {count}"
            ))
        })
}

fn normalize_light(index: i64, mut light: LightInfo) -> Result<LightInfo, Error> {
    light.index = index;
    // The place in the list tells this, and not the caller.
    light.from_style = false;
    if light.light_type.0 == 0 {
        light.light_type = MODEL_SPACE_LIGHT;
    }
    if light.light_definition_type.0 == 0 {
        light.light_definition_type = DIRECTIONAL_LIGHT;
    }
    require_light_kind(METHOD_LIGHTING_SET_LIGHT, light.light_definition_type)?;
    check_light_name(&light.name)?;
    check_light(&light)?;
    Ok(light)
}

fn check_light_name(name: &str) -> Result<(), Error> {
    match name {
        "" => Ok(()),
        _ => refused_light(
            "name",
            format!("{name:?}"),
            "no name, because a light has none yet",
        ),
    }
}

/// Refuse what the view cannot show, before the light changes.
fn check_light(light: &LightInfo) -> Result<(), Error> {
    if ![MODEL_SPACE_LIGHT, VIEW_SPACE_LIGHT].contains(&light.light_type) {
        let expected = "a light of the model or of the view";
        return refused_light("lightType", light.light_type.0, expected);
    }
    check_emission(light)?;
    if light.light_definition_type != POINT_LIGHT {
        check_direction(&light.direction)?;
    }
    if light.light_definition_type != DIRECTIONAL_LIGHT {
        check_falloff(light)?;
    }
    if light.light_definition_type == SPOT_LIGHT {
        check_cone(light)?;
    }
    Ok(())
}

fn check_emission(light: &LightInfo) -> Result<(), Error> {
    if light.intensity < 0.0 {
        return refused_light("intensity", light.intensity, "zero or more");
    }
    let channels = [light.color.r, light.color.g, light.color.b];
    if channels.iter().all(|channel| (0.0..=1.0).contains(channel)) {
        return Ok(());
    }
    refused_light("color", format!("{channels:?}"), "channels from 0 to 1")
}

fn check_direction(Vector { x, y, z }: &Vector) -> Result<(), Error> {
    let direction = [*x, *y, *z];
    if direction != [0.0; 3] {
        return Ok(());
    }
    refused_light(
        "direction",
        format!("{direction:?}"),
        "a vector with a length",
    )
}

fn refused_light(what: &str, value: impl std::fmt::Display, expected: &str) -> Result<(), Error> {
    Err(Error(format!(
        "{METHOD_LIGHTING_SET_LIGHT}: {what} {value}: expected {expected}"
    )))
}

fn check_falloff(light: &LightInfo) -> Result<(), Error> {
    let [constant, linear, square] = light.attenuation;
    if constant >= 0.0 && linear >= 0.0 && constant + linear > 0.0 && square == 0.0 {
        return Ok(());
    }
    Err(Error(format!(
        "{METHOD_LIGHTING_SET_LIGHT}: attenuation {:?}: expected a constant and a linear part, \
         not both zero, and no square part",
        light.attenuation
    )))
}

fn check_cone(light: &LightInfo) -> Result<(), Error> {
    let [inner, outer] = [light.spot_inner_angle, light.spot_outer_angle];
    if 0.0 <= inner && inner <= outer && outer > 0.0 && outer < std::f64::consts::FRAC_PI_2 {
        return Ok(());
    }
    Err(Error(format!(
        "{METHOD_LIGHTING_SET_LIGHT}: spot angles {inner} and {outer}: expected \
         0 <= inner <= outer < pi / 2, in radians"
    )))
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

/// The view has no light from a picture. A preset that only changes its name would be a lie.
fn environment_set(state: &mut StudioLightingState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetEnvironmentArgs = decode_wire_arguments(METHOD_ENVIRONMENT_SET, request)?;
    let preset = args.preset.trim();
    if !preset.is_empty() && !preset.eq_ignore_ascii_case(NO_ENVIRONMENT) {
        return Err(no_picture_light(
            METHOD_ENVIRONMENT_SET,
            &format!("preset {:?}", args.preset),
        ));
    }
    encode_wire_reply(&state.environment)
}

fn no_picture_light(method: &str, asked: &str) -> Error {
    Error(format!(
        "{method}: {asked}: expected {NO_ENVIRONMENT:?}; light from a picture is not supported yet"
    ))
}

fn list_presets(state: &StudioLightingState) -> Result<Vec<u8>, Error> {
    let preset = EnvironmentPresetInfo {
        name: state.environment.preset.clone(),
        active: true,
    };
    encode_wire_reply(&EnvironmentPresetListResult {
        presets: Some(vec![preset]),
    })
}

fn load_image(request: &[u8]) -> Result<Vec<u8>, Error> {
    let method = METHOD_ENVIRONMENT_LOAD_IMAGE;
    let args: LoadEnvironmentImageArgs = decode_wire_arguments(method, request)?;
    Err(no_picture_light(
        method,
        &format!("filePath {:?}", args.file_path),
    ))
}
