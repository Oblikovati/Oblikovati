// SPDX-License-Identifier: GPL-2.0-only
//! The display mode, the lights, and the shadows of the workspace as the look of the view (#4423).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{
        DisplayModeEnum, MONOCHROME_RENDERING, POINT_LIGHT, SHADED_RENDERING,
        SHADED_WITH_EDGES_RENDERING, SHADED_WITH_HIDDEN_EDGES_RENDERING, SPOT_LIGHT,
        VIEW_SPACE_LIGHT, WIREFRAME_NO_HIDDEN_EDGES, WIREFRAME_RENDERING,
        WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
    },
    wire::LightInfo,
};
use oblikovati_viewport::{
    ViewportEdges as Edges, ViewportFaces as Faces, ViewportLight, ViewportLightKind,
    ViewportLightRig, ViewportLook,
};
use oblikovati_workspace::DocumentFiles;

/// The intensity of the one light in the default style; the view shows it at full strength.
const FULL_INTENSITY: f64 = 3.0;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The look that `view.*` and `lighting.*` ask for.
    pub(super) fn view_look(&self) -> ViewportLook {
        self.look_for(self.workspace.display_mode())
    }

    /// The look of a view with its own display mode; the lights and the shadows are for all views.
    pub(super) fn look_for(&self, mode: DisplayModeEnum) -> ViewportLook {
        let (faces, edges) = faces_and_edges(mode);
        let lights = self.viewport_light_rig();
        ViewportLook {
            faces,
            edges,
            lights,
            samples: self.samples_for(faces),
        }
    }

    fn viewport_light_rig(&self) -> ViewportLightRig {
        let style = self.workspace.lighting_style();
        let shadows = self.workspace.shadows();
        let shadow = match shadows.object_shadows {
            true => shadows.density,
            false => 0.0,
        };
        let strength = style.brightness * style.exposure / FULL_INTENSITY;
        let lights = self
            .workspace
            .lights()
            .iter()
            .filter(|light| light.on)
            .map(|light| view_light(light, strength, shadow))
            .collect();
        ViewportLightRig {
            ambient: style.ambience,
            lights,
        }
    }

    /// Draw the model in the display mode that a command of the view names.
    pub(super) fn try_display_mode_command(&mut self, command_id: &str) -> bool {
        let Some(mode) = display_mode_of(command_id) else {
            return false;
        };
        self.workspace.set_display_mode(mode);
        true
    }

    pub(super) fn report_look_failure(&mut self, cause: &str) {
        self.status_message = format!("The view keeps its look: {cause}");
    }
}

/// The view has no look for the other styles of the vocabulary, such as `View.Watercolor`.
fn display_mode_of(command_id: &str) -> Option<DisplayModeEnum> {
    Some(match command_id {
        "View.Shaded" => SHADED_RENDERING,
        "View.ShadedWithEdges" => SHADED_WITH_EDGES_RENDERING,
        "View.Wireframe" => WIREFRAME_RENDERING,
        "View.Monochrome" => MONOCHROME_RENDERING,
        _ => return None,
    })
}

fn faces_and_edges(mode: DisplayModeEnum) -> (Faces, Edges) {
    match mode {
        SHADED_RENDERING => (Faces::Lit, Edges::Hidden),
        SHADED_WITH_HIDDEN_EDGES_RENDERING => (Faces::Lit, Edges::VisibleAndDashed),
        WIREFRAME_RENDERING => (Faces::Hidden, Edges::Visible),
        WIREFRAME_NO_HIDDEN_EDGES => (Faces::Masked, Edges::Visible),
        WIREFRAME_WITH_HIDDEN_EDGES_RENDERING => (Faces::Masked, Edges::VisibleAndDashed),
        MONOCHROME_RENDERING => (Faces::Gray, Edges::Visible),
        // The host refuses the modes that the view does not have; this is its first mode.
        _ => (Faces::Lit, Edges::Visible),
    }
}

fn view_light(light: &LightInfo, strength: f64, shadow: f64) -> ViewportLight {
    let color = [light.color.r, light.color.g, light.color.b];
    let kind = light_kind(light);
    // A light from a point has no shadow in the view.
    let casts = !matches!(kind, ViewportLightKind::Point { .. });
    ViewportLight {
        kind,
        color: color.map(f64::from),
        intensity: light.intensity * strength,
        follows_camera: light.light_type == VIEW_SPACE_LIGHT,
        shadow: if casts { shadow } else { 0.0 },
    }
}

/// The vector of the contract points to the light, and the one of the view points away from it.
fn light_kind(light: &LightInfo) -> ViewportLightKind {
    let position = [light.position.x, light.position.y, light.position.z];
    let to_light = [light.direction.x, light.direction.y, light.direction.z];
    let direction = to_light.map(|part| -part);
    let attenuation = [light.attenuation[0], light.attenuation[1]];
    match light.light_definition_type {
        POINT_LIGHT => ViewportLightKind::Point {
            position,
            attenuation,
        },
        SPOT_LIGHT => ViewportLightKind::Spot {
            position,
            direction,
            half_angles: [light.spot_inner_angle, light.spot_outer_angle],
            attenuation,
        },
        _ => ViewportLightKind::Directional { direction },
    }
}
