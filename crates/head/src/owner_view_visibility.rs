// SPDX-License-Identifier: GPL-2.0-only
//! Session state for View > Visibility controls (Center of Gravity, Analysis, Mate Glyphs, Slice Graphics).
use oblikovati_api::{client::Client, wire::BodyPhysicalPropertiesArgs};
use oblikovati_gui::{
    GuiBrowserAnalysis, GuiCogPromptMode, GuiCogTriad, GuiViewVisibilityAction,
    GuiViewVisibilityState,
};
use std::collections::BTreeMap;

const COG_AXIS_LENGTH_CM: f64 = 1.2;
const MM_PER_CM: f64 = 10.0;

#[derive(Clone, Debug)]
struct DocumentAnalysis {
    id: u64,
    name: String,
    visible: bool,
}

#[derive(Clone, Debug, Default)]
struct DocumentViewVisibility {
    cog_visible: bool,
    cog_prompt_mode: GuiCogPromptMode,
    cog_centroid: Option<(u64, [f64; 3])>,
    analyses: Vec<DocumentAnalysis>,
    next_analysis_id: u64,
    mate_glyphs_visible: bool,
    slice_graphics_active: bool,
}

/// Per-document View > Visibility state held by `DesktopOwner`.
#[derive(Debug, Default)]
pub(crate) struct ViewVisibilityStore {
    documents: BTreeMap<u64, DocumentViewVisibility>,
}

impl ViewVisibilityStore {
    fn entry(&self, document: u64) -> Option<&DocumentViewVisibility> {
        self.documents.get(&document)
    }

    fn entry_mut(&mut self, document: u64) -> &mut DocumentViewVisibility {
        self.documents.entry(document).or_default()
    }

    pub(crate) fn slice_graphics_active(&self, document: u64) -> bool {
        self.entry(document)
            .is_some_and(|entry| entry.slice_graphics_active)
    }
}

impl_desktop_owner! {
    /// Dispatch a View > Visibility or Inspect > Zebra Analysis GUI action.
    pub(crate) fn view_visibility_command(
        &mut self,
        action: GuiViewVisibilityAction,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        match action {
            GuiViewVisibilityAction::ToggleCenterOfGravity => self.toggle_cog(document),
            GuiViewVisibilityAction::ConfirmCenterOfGravityUpdate { prompt_mode } => {
                self.confirm_cog_update(document, prompt_mode)
            }
            GuiViewVisibilityAction::CreateZebraAnalysis => {
                self.create_zebra_analysis(document);
                Ok(true)
            }
            GuiViewVisibilityAction::ToggleAnalysis => self.toggle_analysis(document),
            GuiViewVisibilityAction::SetAnalysisVisible { id, visible } => {
                self.set_analysis_visible(document, id, visible)
            }
            GuiViewVisibilityAction::ToggleMateGlyphs => {
                let entry = self.create_features.view_visibility.entry_mut(document);
                entry.mate_glyphs_visible = !entry.mate_glyphs_visible;
                Ok(true)
            }
            GuiViewVisibilityAction::ToggleSliceGraphics => {
                let entry = self.create_features.view_visibility.entry_mut(document);
                entry.slice_graphics_active = !entry.slice_graphics_active;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
        }
    }

    fn toggle_cog(&mut self, document: u64) -> Result<bool, String> {
        let already_visible = self
            .create_features
            .view_visibility
            .entry(document)
            .is_some_and(|entry| entry.cog_visible);
        if already_visible {
            self.create_features
                .view_visibility
                .entry_mut(document)
                .cog_visible = false;
            return Ok(true);
        }
        let generation = self.document_generation(document)?;
        let prompt_mode = self
            .create_features
            .view_visibility
            .entry(document)
            .map_or(GuiCogPromptMode::AlwaysPrompt, |e| e.cog_prompt_mode);
        let up_to_date = self.cog_is_up_to_date(document, generation);
        if !up_to_date && prompt_mode == GuiCogPromptMode::AlwaysUpdate {
            let centroid = self.compute_part_centroid(document)?;
            let entry = self.create_features.view_visibility.entry_mut(document);
            entry.cog_centroid = Some((generation, centroid));
        }
        self.create_features
            .view_visibility
            .entry_mut(document)
            .cog_visible = true;
        Ok(true)
    }

    fn confirm_cog_update(
        &mut self,
        document: u64,
        prompt_mode: GuiCogPromptMode,
    ) -> Result<bool, String> {
        let generation = self.document_generation(document)?;
        let centroid = self.compute_part_centroid(document)?;
        let entry = self.create_features.view_visibility.entry_mut(document);
        entry.cog_prompt_mode = prompt_mode;
        entry.cog_centroid = Some((generation, centroid));
        entry.cog_visible = true;
        Ok(true)
    }

    fn create_zebra_analysis(&mut self, document: u64) {
        let entry = self.create_features.view_visibility.entry_mut(document);
        for existing in &mut entry.analyses {
            existing.visible = false;
        }
        entry.next_analysis_id += 1;
        let id = entry.next_analysis_id;
        entry.analyses.push(DocumentAnalysis {
            id,
            name: format!("Zebra{id}"),
            visible: true,
        });
        self.part_scenes.invalidate_presentation();
    }

    fn toggle_analysis(&mut self, document: u64) -> Result<bool, String> {
        let entry = self.create_features.view_visibility.entry_mut(document);
        if entry.analyses.is_empty() {
            return Ok(false);
        }
        let any_on = entry.analyses.iter().any(|item| item.visible);
        if any_on {
            for item in &mut entry.analyses {
                item.visible = false;
            }
        } else if let Some(last) = entry.analyses.last_mut() {
            last.visible = true;
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn set_analysis_visible(
        &mut self,
        document: u64,
        id: u64,
        visible: bool,
    ) -> Result<bool, String> {
        let entry = self.create_features.view_visibility.entry_mut(document);
        let mut changed = false;
        for item in &mut entry.analyses {
            if item.id == id && item.visible != visible {
                item.visible = visible;
                changed = true;
            } else if visible && item.id != id && item.visible {
                item.visible = false;
                changed = true;
            }
        }
        if changed {
            self.part_scenes.invalidate_presentation();
        }
        Ok(changed)
    }

    fn document_generation(&self, document: u64) -> Result<u64, String> {
        self.files
            .workspace()
            .session(document)
            .map(|session| session.generation())
            .map_err(|cause| cause.to_string())
    }

    fn cog_is_up_to_date(&self, document: u64, generation: u64) -> bool {
        self.create_features
            .view_visibility
            .entry(document)
            .and_then(|entry| entry.cog_centroid)
            .is_some_and(|(calculated, _)| calculated == generation)
    }

    fn compute_part_centroid(&mut self, document: u64) -> Result<[f64; 3], String> {
        let props = Client::new(self.document_host())
            .body()
            .physical_properties(&BodyPhysicalPropertiesArgs::default())
            .map_err(|cause| format!("part {document} center of gravity: {cause}"))?;
        // Viewport world coordinates use centimeters while mass properties report millimeters.
        Ok([
            props.centroid_x_mm / MM_PER_CM,
            props.centroid_y_mm / MM_PER_CM,
            props.centroid_z_mm / MM_PER_CM,
        ])
    }

    /// Build the View > Visibility command state snapshot for the active document.
    pub(crate) fn gui_view_visibility_state(&self, document: u64) -> GuiViewVisibilityState {
        let generation = self.document_generation(document).unwrap_or(0);
        let entry = self.create_features.view_visibility.entry(document);
        let cog_visible = entry.is_some_and(|e| e.cog_visible);
        let cog_prompt_mode = entry.map_or(GuiCogPromptMode::AlwaysPrompt, |e| e.cog_prompt_mode);
        let cog_centroid = entry.and_then(|e| e.cog_centroid);
        let cog_up_to_date = cog_centroid.is_some_and(|(calculated, _)| calculated == generation);
        let cog_triad = cog_visible.then_some(()).and_then(|()| {
            let (_, origin) = cog_centroid?;
            Some(GuiCogTriad {
                origin_world: origin,
                x_tip_world: [origin[0] + COG_AXIS_LENGTH_CM, origin[1], origin[2]],
                y_tip_world: [origin[0], origin[1] + COG_AXIS_LENGTH_CM, origin[2]],
                z_tip_world: [origin[0], origin[1], origin[2] + COG_AXIS_LENGTH_CM],
                origin_pixel: None,
                x_pixel: None,
                y_pixel: None,
                z_pixel: None,
            })
        });
        let analyses = entry.map_or(&[][..], |e| &e.analyses);
        let mate_glyphs_visible = entry.is_some_and(|e| e.mate_glyphs_visible);
        let visible_mate_glyph_count = if mate_glyphs_visible {
            self.count_document_imates(document)
        } else {
            0
        };
        GuiViewVisibilityState {
            cog_visible,
            cog_up_to_date,
            cog_prompt_mode,
            cog_triad,
            analysis_available: !analyses.is_empty(),
            analysis_visible: analyses.iter().any(|item| item.visible),
            mate_glyphs_visible,
            visible_mate_glyph_count,
            slice_graphics_active: entry.is_some_and(|e| e.slice_graphics_active),
        }
    }

    /// Return the Model Browser `Analysis` folder rows for a document.
    pub(crate) fn gui_browser_analyses(&self, document: u64) -> Vec<GuiBrowserAnalysis> {
        self.create_features
            .view_visibility
            .entry(document)
            .map_or_else(Vec::new, |entry| {
                entry
                    .analyses
                    .iter()
                    .map(|item| GuiBrowserAnalysis {
                        id: item.id,
                        name: item.name.clone(),
                        visible: item.visible,
                    })
                    .collect()
            })
    }

    /// True when the active document has a visible Zebra analysis.
    pub(crate) fn zebra_analysis_active(&self) -> bool {
        let Some(document) = self.files.workspace().active_document() else {
            return false;
        };
        self.create_features
            .view_visibility
            .entry(document)
            .is_some_and(|entry| entry.analyses.iter().any(|item| item.visible))
    }

    /// Active viewport diagnostic shader for the current document (explicit shader or Zebra analysis).
    pub(crate) fn active_diagnostic_shader(
        &self,
    ) -> Option<oblikovati_viewport::ViewportDiagnosticShader> {
        let mode = if let Some(mode) = self.diagnostic_shader {
            Some(map_model_diagnostic_mode(mode))
        } else if self.zebra_analysis_active() {
            Some(oblikovati_viewport::DiagnosticShaderMode::Zebra)
        } else {
            None
        };
        let params = self.surfacing_studio.diagnostic_shader_params.sanitized();
        mode.map(|mode| {
            let mut shader = oblikovati_viewport::ViewportDiagnosticShader::from_mode(mode);
            shader.zebra.repeats = params.zebra_repeats;
            shader.zebra.direction = if params.zebra_horizontal {
                oblikovati_viewport::ZebraDirection::Horizontal
            } else {
                oblikovati_viewport::ZebraDirection::Vertical
            };
            shader.zebra.thickness = params.zebra_thickness;
            shader.isophote.count = params.isophote_count;
            shader.draft.positive_threshold_deg = params.draft_pos_deg;
            shader.draft.negative_threshold_deg = params.draft_neg_deg;
            shader.curvature.color_scale = params.curvature_scale;
            shader.curvature.use_bands = params.use_bands;
            shader
        })
    }

    /// Take the current scene with extrusion preview, surfacing overlays, and active diagnostic shading.
    pub(crate) fn take_scene_with_view_visibility(
        &mut self,
    ) -> Result<Option<crate::HeadSceneUpdate>, String> {
        let Some(mut update) = self.take_scene_with_extrusion_preview()? else {
            return Ok(None);
        };
        self.append_surfacing_viewport_overlays(&mut update.scene);
        if let Some(shader) = self.active_diagnostic_shader() {
            let camera = oblikovati_viewport::ViewportCamera::default();
            crate::owner::surfacing_viewport::diagnostics::apply_diagnostic_shading_to_scene(
                &mut update.scene,
                &shader,
                camera,
            );
        }
        Ok(Some(update))
    }

    fn count_document_imates(&self, document: u64) -> usize {
        let Ok(session) = self.files.workspace().session(document) else {
            return 0;
        };
        session
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .filter(|feature| {
                matches!(
                    feature.definition(),
                    oblikovati_model::feature::part::PartFeatureDefinition::IMate(_)
                )
            })
            .count()
    }
}

fn map_model_diagnostic_mode(
    mode: oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode,
) -> oblikovati_viewport::DiagnosticShaderMode {
    use oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode as M;
    use oblikovati_viewport::DiagnosticShaderMode as V;
    match mode {
        M::Zebra => V::Zebra,
        M::HighlightLines => V::HighlightLines,
        M::LightTunnel => V::LightTunnel,
        M::Isophote => V::Isophote,
        M::GaussianCurvature => V::GaussianCurvature,
        M::MeanCurvature => V::MeanCurvature,
        M::MinCurvature => V::MinCurvature,
        M::MaxCurvature => V::MaxCurvature,
        M::DraftAngle => V::DraftAngle,
        M::Orientation => V::Orientation,
        M::ClayAo => V::ClayAo,
    }
}
