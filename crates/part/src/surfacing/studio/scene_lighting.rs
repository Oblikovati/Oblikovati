// SPDX-License-Identifier: GPL-2.0-only
//! Studio visualization, lighting, shader assignment, color/texture editing,
//! environment switching, hardware shade, hidden line, AO, camera editor, and VR state
//! (Milestone M49; Refs #4260, #4261).

use super::{EnvironmentLightRig, MaterialProperties, StudioMaterialPreset, StudioShellState};
use crate::named_view::NamedViewCamera;
use crate::surfacing::diagnostics::{ClayAoConfig, DiagnosticShaderMode, eval_clay_ao_rgba};
use oblikovati_api::types::ProjectionTypeEnum;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Studio scene light type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioLightKind {
    Directional,
    Point,
    Spot,
}

/// Studio scene light instance managed by the Light Lister and Light Editor.
#[derive(Clone, Debug, PartialEq)]
pub struct StudioSceneLight {
    pub kind: StudioLightKind,
    pub intensity: f64,
    pub selected: bool,
}

/// Studio shader surface shading model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioShadingModel {
    Phong,
    Lambert,
}

/// Studio shader entry with PBR properties, optional texture tiling, and assigned surfaces.
#[derive(Clone, Debug, PartialEq)]
pub struct StudioSceneShader {
    pub name: String,
    pub shading_model: StudioShadingModel,
    pub props: MaterialProperties,
    pub texture_name: Option<String>,
    pub repeat_u: f64,
    pub repeat_v: f64,
    pub assigned_surfaces: BTreeSet<String>,
}

impl StudioSceneShader {
    /// Create a Phong shader initialized from a curated `StudioMaterialPreset`.
    pub fn from_preset(name: impl Into<String>, preset: StudioMaterialPreset) -> Self {
        Self {
            name: name.into(),
            shading_model: StudioShadingModel::Phong,
            props: preset.properties(),
            texture_name: None,
            repeat_u: 1.0,
            repeat_v: 1.0,
            assigned_surfaces: BTreeSet::new(),
        }
    }
}

/// Studio visualization, lighting, and shader management state owned by the desktop shell.
#[derive(Clone, Debug)]
pub struct StudioVisualizationState {
    pub ao_creases_luminance: f32,
    pub ao_open_luminance: f32,
    pub ao_stale: bool,
    pub camera: NamedViewCamera,
    pub camera_fov_before: f64,
    pub camera_focal_length_mm: f64,
    pub camera_horizontal_aov_deg: f64,
    pub diagnostic_light_dir: [f64; 3],
    pub reflection_before: Vec<f32>,
    pub reflection_after: Vec<f32>,
    pub curvature_colors: Vec<[f32; 4]>,
    pub visual_states: BTreeMap<u32, (DiagnosticShaderMode, Vec<String>)>,
    pub active_surface_diag: BTreeMap<String, DiagnosticShaderMode>,
    pub environments: BTreeMap<String, EnvironmentLightRig>,
    pub active_environment: String,
    pub hardware_shade_on: bool,
    pub light_source_mode: String,
    pub using_default_head_light: bool,
    pub hidden_line_on: bool,
    pub hidden_line_occluded_edges_drawn: bool,
    pub vr_headset_connected: bool,
    pub vr_active: bool,
    pub shaders: BTreeMap<String, StudioSceneShader>,
    pub active_shader: Option<String>,
    pub color_editor_original: Option<[f32; 3]>,
    pub color_editor_current: Option<[f32; 3]>,
    pub lights: Vec<StudioSceneLight>,
    pub light_editor_visible_fields: Vec<String>,
    pub light_editor_mixed_fields: BTreeMap<String, String>,
    pub shading_brightness_before: f64,
    pub shading_brightness_after: f64,
    pub shader_editor_visible_fields: Vec<String>,
    pub shader_library_dirs: Vec<PathBuf>,
    pub shader_lister_rows: Vec<(String, usize)>,
    pub texture_tiles_u: usize,
    pub prompt_message: Option<String>,
}

impl Default for StudioVisualizationState {
    fn default() -> Self {
        let mut environments = BTreeMap::new();
        environments.insert("Default".to_string(), EnvironmentLightRig::default());
        Self {
            ao_creases_luminance: 0.0,
            ao_open_luminance: 0.0,
            ao_stale: false,
            camera: NamedViewCamera {
                eye: [20.0, -25.0, 15.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 0.0, 1.0],
                fov: 45.0_f64.to_radians(),
                projection: ProjectionTypeEnum(86273),
            },
            camera_fov_before: 45.0_f64.to_radians(),
            camera_focal_length_mm: 35.0,
            camera_horizontal_aov_deg: 54.43,
            diagnostic_light_dir: [0.45, -0.55, 0.70],
            reflection_before: Vec::new(),
            reflection_after: Vec::new(),
            curvature_colors: Vec::new(),
            visual_states: BTreeMap::new(),
            active_surface_diag: BTreeMap::new(),
            environments,
            active_environment: "Default".to_string(),
            hardware_shade_on: false,
            light_source_mode: "All Lights".to_string(),
            using_default_head_light: false,
            hidden_line_on: false,
            hidden_line_occluded_edges_drawn: true,
            vr_headset_connected: false,
            vr_active: false,
            shaders: BTreeMap::new(),
            active_shader: None,
            color_editor_original: None,
            color_editor_current: None,
            lights: Vec::new(),
            light_editor_visible_fields: Vec::new(),
            light_editor_mixed_fields: BTreeMap::new(),
            shading_brightness_before: 0.0,
            shading_brightness_after: 0.0,
            shader_editor_visible_fields: Vec::new(),
            shader_library_dirs: Vec::new(),
            shader_lister_rows: Vec::new(),
            texture_tiles_u: 1,
            prompt_message: None,
        }
    }
}

impl StudioVisualizationState {
    /// Compute ambient occlusion open vs crease luminance using the real Clay AO evaluator.
    pub fn compute_ambient_occlusion(&mut self) -> Result<(), String> {
        let cfg = ClayAoConfig::default();
        let open = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], Some(1.0), &cfg)
            .ok_or_else(|| "open AO sample evaluation failed".to_string())?;
        let crease = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], Some(0.15), &cfg)
            .ok_or_else(|| "crease AO sample evaluation failed".to_string())?;
        self.ao_open_luminance = 0.2126 * open[0] + 0.7152 * open[1] + 0.0722 * open[2];
        self.ao_creases_luminance = 0.2126 * crease[0] + 0.7152 * crease[1] + 0.0722 * crease[2];
        self.ao_stale = false;
        Ok(())
    }

    /// Update camera focal length (36 mm full-frame sensor) and derived horizontal AOV.
    pub fn set_camera_focal_length_mm(&mut self, focal_mm: f64) -> Result<(), String> {
        if !focal_mm.is_finite() || focal_mm <= 0.0 {
            return Err(format!("invalid focal length {focal_mm}"));
        }
        self.camera_focal_length_mm = focal_mm;
        let aov_rad = 2.0 * (36.0_f64 / (2.0 * focal_mm)).atan();
        self.camera_horizontal_aov_deg = aov_rad.to_degrees();
        self.camera.fov = aov_rad;
        self.camera.validate()
    }

    /// Switch to an environment rig and sync `shell.light_rig`.
    pub fn set_environment(&mut self, rig: EnvironmentLightRig, shell: &mut StudioShellState) {
        let name = rig.name.clone();
        self.environments.insert(name.clone(), rig.clone());
        self.active_environment = name;
        shell.light_rig = rig;
    }

    /// Delete the active custom environment, falling back to `"Default"`.
    pub fn delete_active_environment(&mut self, shell: &mut StudioShellState) -> bool {
        let old = self.active_environment.clone();
        if old == "Default" {
            return false;
        }
        self.environments.remove(&old);
        self.active_environment = "Default".into();
        shell.light_rig = self
            .environments
            .get("Default")
            .cloned()
            .unwrap_or_default();
        true
    }

    /// Enable Hardware Shade and fall back to the default head light when no selected light exists.
    pub fn enable_hardware_shade(&mut self) {
        self.hardware_shade_on = true;
        let has_selected = self.lights.iter().any(|l| l.selected);
        self.using_default_head_light = self.light_source_mode == "Selected Lights" && !has_selected;
    }

    /// Toggle Hidden Line display mode.
    pub fn toggle_hidden_line(&mut self) {
        self.hidden_line_on = !self.hidden_line_on;
        self.hidden_line_occluded_edges_drawn = !self.hidden_line_on;
    }

    /// Attempt to start VR viewing; reports a prompt message when no headset is connected.
    pub fn activate_vr(&mut self) -> bool {
        if self.vr_headset_connected {
            self.vr_active = true;
            true
        } else {
            self.vr_active = false;
            self.prompt_message = Some("No VR headset was found.".into());
            false
        }
    }

    /// Populate Light Editor visible and mixed (`"—"`) fields for currently selected lights.
    pub fn open_light_editor(&mut self) {
        let selected: Vec<&StudioSceneLight> = self.lights.iter().filter(|l| l.selected).collect();
        let all_spots =
            !selected.is_empty() && selected.iter().all(|l| l.kind == StudioLightKind::Spot);
        self.light_editor_visible_fields = vec!["Intensity".into(), "Color".into()];
        if all_spots {
            self.light_editor_visible_fields.push("Cone Angle".into());
        }
        self.light_editor_mixed_fields.clear();
        if selected.len() > 1 {
            let first_i = selected[0].intensity;
            if selected
                .iter()
                .any(|l| (l.intensity - first_i).abs() > 1e-6)
            {
                self.light_editor_mixed_fields
                    .insert("Intensity".into(), "—".into());
            }
        }
    }

    /// Update intensity on all selected lights and recompute total brightness.
    pub fn set_selected_lights_intensity(&mut self, intensity: f64) {
        for light in &mut self.lights {
            if light.selected {
                light.intensity = intensity;
            }
        }
        self.shading_brightness_after = self.lights.iter().map(|l| l.intensity).sum();
    }

    /// Create a directional light and update shading brightness.
    pub fn create_directional_light(&mut self, intensity: f64) {
        self.lights.push(StudioSceneLight {
            kind: StudioLightKind::Directional,
            intensity,
            selected: true,
        });
        self.using_default_head_light = false;
        self.shading_brightness_after = self.lights.iter().map(|l| l.intensity).sum();
    }

    /// Delete all scene lights and fall back to the default head light.
    pub fn delete_all_lights(&mut self) {
        self.lights.clear();
        self.using_default_head_light = true;
    }

    /// Assign a new shader built from `preset` to all `surface_ids`.
    pub fn apply_preset_shader(
        &mut self,
        name: &str,
        preset: StudioMaterialPreset,
        surface_ids: &[String],
    ) {
        let mut shader = StudioSceneShader::from_preset(name, preset);
        for s in surface_ids {
            shader.assigned_surfaces.insert(s.clone());
        }
        self.active_shader = Some(shader.name.clone());
        self.shaders.insert(shader.name.clone(), shader);
    }

    /// Reject shader assignment to a curve with an explanatory prompt.
    pub fn reject_curve_shader_assignment(&mut self) {
        self.prompt_message = Some("Curves cannot be shaded; pick a surface instead.".into());
    }

    /// Update the active shader's albedo color via the Color Editor.
    pub fn set_active_shader_color(&mut self, rgb: [f32; 3]) {
        self.color_editor_current = Some(rgb);
        if let Some(name) = self.active_shader.clone()
            && let Some(shader) = self.shaders.get_mut(&name)
        {
            shader.props.albedo = rgb;
        }
    }

    /// Cancel the Color Editor, reverting the active shader's albedo to `color_editor_original`.
    pub fn cancel_color_editor(&mut self) {
        if let (Some(orig), Some(name)) = (self.color_editor_original, self.active_shader.clone()) {
            self.color_editor_current = Some(orig);
            if let Some(shader) = self.shaders.get_mut(&name) {
                shader.props.albedo = orig;
            }
        }
    }

    /// Change the active shader's shading model and update visible Shader Editor fields.
    pub fn set_active_shading_model(&mut self, model: StudioShadingModel) {
        if let Some(name) = self.active_shader.clone()
            && let Some(shader) = self.shaders.get_mut(&name)
        {
            shader.shading_model = model;
        }
        self.shader_editor_visible_fields = match model {
            StudioShadingModel::Phong => vec![
                "Color".into(),
                "Diffuse".into(),
                "Specular Intensity".into(),
                "Gloss".into(),
            ],
            StudioShadingModel::Lambert => vec!["Color".into(), "Diffuse".into()],
        };
    }

    /// Refresh Shader Lister rows `(shader_name, assigned_surface_count)`.
    pub fn open_shader_lister(&mut self) -> &[(String, usize)] {
        self.shader_lister_rows = self
            .shaders
            .values()
            .map(|s| (s.name.clone(), s.assigned_surfaces.len()))
            .collect();
        &self.shader_lister_rows
    }

    /// Merge shader `source` into shader `target`, transferring all surface assignments.
    pub fn merge_shaders(&mut self, target: &str, source: &str) -> Result<(), String> {
        let src_assigned = self
            .shaders
            .remove(source)
            .ok_or_else(|| format!("missing source shader '{source}'"))?
            .assigned_surfaces;
        let dst = self
            .shaders
            .get_mut(target)
            .ok_or_else(|| format!("missing target shader '{target}'"))?;
        dst.assigned_surfaces.extend(src_assigned);
        Ok(())
    }

    /// Update texture UV repeat on the active shader.
    pub fn set_active_texture_repeat(&mut self, repeat_u: f64, repeat_v: Option<f64>) {
        if let Some(name) = self.active_shader.clone()
            && let Some(shader) = self.shaders.get_mut(&name)
        {
            shader.repeat_u = repeat_u;
            if let Some(rv) = repeat_v {
                shader.repeat_v = rv;
            }
            self.texture_tiles_u = repeat_u.round().max(1.0) as usize;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focal_length_50mm_gives_expected_horizontal_aov() {
        let mut vis = StudioVisualizationState::default();
        vis.set_camera_focal_length_mm(50.0).unwrap();
        assert!((vis.camera_horizontal_aov_deg - 39.6).abs() < 0.1);
    }

    #[test]
    fn mixed_lights_hide_spot_fields_and_show_dash() {
        let mut vis = StudioVisualizationState {
            lights: vec![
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
            ],
            ..Default::default()
        };
        vis.open_light_editor();
        assert!(!vis.light_editor_visible_fields.iter().any(|f| f == "Cone Angle"));
        assert_eq!(vis.light_editor_mixed_fields.get("Intensity").map(String::as_str), Some("—"));
    }

    #[test]
    fn merge_shaders_transfers_assignments() {
        let mut vis = StudioVisualizationState::default();
        let mut a = StudioSceneShader::from_preset("A", StudioMaterialPreset::Clay);
        a.assigned_surfaces.insert("s1".into());
        let mut b = StudioSceneShader::from_preset("B", StudioMaterialPreset::Chrome);
        b.assigned_surfaces.insert("s2".into());
        vis.shaders.insert("A".into(), a);
        vis.shaders.insert("B".into(), b);
        vis.merge_shaders("A", "B").unwrap();
        assert!(!vis.shaders.contains_key("B"));
        assert_eq!(vis.shaders["A"].assigned_surfaces.len(), 2);
    }
}
