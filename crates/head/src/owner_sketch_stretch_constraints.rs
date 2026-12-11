// SPDX-License-Identifier: GPL-2.0-only
//! Constraint policy evaluation, preview, and commit for 2D Sketch Stretch.
use super::{SketchStretchState, StretchStage};
use oblikovati_gui::{
    GuiPromptMode, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy, GuiStretchPromptFrequency,
};
use oblikovati_model::sketch::{Sketch2D, SketchConstraintId, SketchEntityId};
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
use oblikovati_session::SketchStretchOptions;

/// Inspect driving dimensions and external geometric constraints affecting the selected entities.
pub(super) fn inspect_stretch_constraints_for_geometry(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
) -> (bool, Vec<SketchConstraintId>, bool) {
    crate::owner::sketch_interaction::sketch_shared::inspect_sketch_transform_constraints(
        geometry,
        entities,
        |relation, _, points| {
            crate::owner::sketch_interaction::sketch_shared::constraint_affected_by_translation(
                relation, geometry, points,
            )
        },
    )
}

impl_desktop_owner! {
    pub(super) fn enter_stretch_base(&mut self, tool: &mut SketchStretchState, base: [f64; 2]) {
        if tool.entities.is_empty() {
            self.reset_stretch_to_geometry(tool);
            return;
        }
        self.sketch_memory.triad = Some(base);
        tool.base_generation = tool.base_generation.wrapping_add(1);
        tool.has_driving_dimensions = false;
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.relax_dimensions = false;
        tool.relax_non_equation_only = false;
        tool.dim_blocked_by_never = false;
        tool.remove_constraints = false;
        if let Ok((has_dims, blocking, has_shared)) = self.inspect_stretch_constraints(tool) {
            tool.has_driving_dimensions = has_dims;
            tool.blocking_constraints = blocking;
            tool.has_shared_points = has_shared;
        }
        if tool.has_driving_dimensions {
            match self.sketch_memory.stretch_dim_policy {
                GuiSketchStretchDimPolicy::Always => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = false;
                }
                GuiSketchStretchDimPolicy::IfNoEquation => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = true;
                }
                GuiSketchStretchDimPolicy::Never => {
                    tool.relax_dimensions = false;
                    tool.dim_blocked_by_never = true;
                }
                GuiSketchStretchDimPolicy::Prompt => {
                    if self.sketch_memory.stretch_dim_prompt_mode == GuiPromptMode::NextSession
                        && let Some(saved) = self.sketch_memory.stretch_dim_prompt_response
                    {
                        tool.relax_dimensions = saved;
                    } else {
                        tool.stage = StretchStage::ConfirmDimRelax(base);
                        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
                        self.placement_notice("Stretch: Relax dimensions?".into());
                        return;
                    }
                }
            }
        }
        self.continue_after_stretch_dim_relax(tool, base);
    }

    pub(super) fn continue_after_stretch_dim_relax(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
    ) {
        if !tool.blocking_constraints.is_empty() || tool.has_shared_points {
            match self.sketch_memory.stretch_geom_policy {
                GuiSketchStretchGeomPolicy::Always => {
                    tool.remove_constraints = true;
                }
                GuiSketchStretchGeomPolicy::Never => {
                    tool.remove_constraints = false;
                }
                GuiSketchStretchGeomPolicy::Prompt => {
                    if self.sketch_memory.stretch_geom_prompt_mode == GuiPromptMode::NextSession
                        && let Some(saved) = self.sketch_memory.stretch_geom_prompt_response
                    {
                        tool.remove_constraints = saved;
                    } else {
                        tool.stage = StretchStage::ConfirmGeomRemove(base);
                        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
                        self.placement_notice("Stretch: Remove constraints?".into());
                        return;
                    }
                }
            }
        }
        self.enter_stretch_target_stage(tool, base);
    }

    pub(super) fn respond_stretch_dim_relax(&mut self, relax: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Stretch(mut tool)) = self.sketch_tool.take()
        else {
            return Err("stretch dim relax: expected an active Stretch tool".into());
        };
        let StretchStage::ConfirmDimRelax(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
            return Err(format!(
                "stretch dim relax {relax}: expected ConfirmDimRelax stage"
            ));
        };
        if tool.prompt_frequency == GuiStretchPromptFrequency::ThisSession {
            self.sketch_memory.stretch_dim_prompt_mode = GuiPromptMode::NextSession;
            self.sketch_memory.stretch_dim_prompt_response = Some(relax);
        }
        tool.relax_dimensions = relax;
        tool.relax_non_equation_only = false;
        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
        self.continue_after_stretch_dim_relax(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
        Ok(true)
    }

    pub(super) fn respond_stretch_geom_remove(&mut self, remove: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Stretch(mut tool)) = self.sketch_tool.take()
        else {
            return Err("stretch geom remove: expected an active Stretch tool".into());
        };
        let StretchStage::ConfirmGeomRemove(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
            return Err(format!(
                "stretch geom remove {remove}: expected ConfirmGeomRemove stage"
            ));
        };
        if tool.prompt_frequency == GuiStretchPromptFrequency::ThisSession {
            self.sketch_memory.stretch_geom_prompt_mode = GuiPromptMode::NextSession;
            self.sketch_memory.stretch_geom_prompt_response = Some(remove);
        }
        tool.remove_constraints = remove;
        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
        self.enter_stretch_target_stage(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
        Ok(true)
    }

    pub(super) fn enter_stretch_target_stage(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
    ) {
        tool.stage = StretchStage::Target(base);
        tool.pointer = Some(base);
        self.placement_notice("Stretch: Select end point".into());
    }

    fn inspect_stretch_constraints(
        &self,
        tool: &SketchStretchState,
    ) -> Result<(bool, Vec<SketchConstraintId>, bool), String> {
        let geometry = self.sketch_geometry(tool.edit)?;
        Ok(inspect_stretch_constraints_for_geometry(
            geometry,
            &tool.entities,
        ))
    }

    fn stretch_options(tool: &SketchStretchState) -> SketchStretchOptions {
        SketchStretchOptions {
            remove_constraints: if tool.remove_constraints {
                tool.blocking_constraints.clone()
            } else {
                Vec::new()
            },
            detach_shared_points: tool.remove_constraints && tool.has_shared_points,
            relax_dimensions: tool.relax_dimensions,
            relax_non_equation_only: tool.relax_non_equation_only,
        }
    }

    pub(super) fn stretch_to_point(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
        point: [f64; 2],
        click: bool,
    ) -> Result<bool, String> {
        tool.preview = None;
        let vector = [point[0] - base[0], point[1] - base[1]];
        if tool.dim_blocked_by_never {
            return Ok(true);
        }
        if let Some(preview) = self.compute_stretch_preview(tool, vector) {
            tool.preview = Some(preview);
        } else {
            return Ok(true);
        }
        if click {
            let edit = tool.edit;
            let opts = Self::stretch_options(tool);
            let commit = self
                .files
                .commands(edit.document)
                .map_err(|e| e.to_string())?
                .stretch_sketch_entities(edit.sketch, &tool.entities, vector, &opts);
            match commit {
                Ok(_) => {
                    tool.generation = self.capture_sketch_tool_context()?.1;
                    self.clear_geometric_picks(edit)?;
                    self.reset_stretch_to_geometry(tool);
                }
                Err(_) => {
                    tool.preview = None;
                }
            }
        }
        Ok(true)
    }

    fn compute_stretch_preview(
        &self,
        tool: &SketchStretchState,
        vector: [f64; 2],
    ) -> Option<ViewportSketchPreview> {
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let opts = Self::stretch_options(tool);
        let preview = session
            .preview_sketch_stretch(tool.edit.sketch, &tool.entities, vector, &opts)
            .ok()?;
        Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(preview.geometry),
            members: preview.members,
        })
    }
}
