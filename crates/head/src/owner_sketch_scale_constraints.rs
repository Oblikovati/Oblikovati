// SPDX-License-Identifier: GPL-2.0-only
//! Constraint policy evaluation, factor parsing, preview, and commit for 2D Sketch Scale.
use super::{ScaleStage, SketchScaleState};
use oblikovati_gui::{
    GuiPromptMode, GuiScalePromptFrequency, GuiSketchScaleDimPolicy, GuiSketchScaleGeomPolicy,
};
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
use oblikovati_model::{
    parameter::ParameterCollection,
    quantity::Dimension,
    sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId},
};
use oblikovati_session::SketchScaleOptions;
use std::collections::BTreeSet;

/// Inspect driving dimensions and external geometric constraints affecting the selected entities.
pub(super) fn inspect_scale_constraints_for_geometry(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
) -> (bool, Vec<SketchConstraintId>, bool) {
    crate::owner::sketch_interaction::sketch_shared::inspect_sketch_transform_constraints(
        geometry,
        entities,
        constraint_is_driving_length,
    )
}

fn constraint_is_driving_length(
    relation: &PlanarConstraint,
    entities: &BTreeSet<SketchEntityId>,
    points: &BTreeSet<SketchEntityId>,
) -> bool {
    match relation {
        PlanarConstraint::Distance { points: [a, b], .. } => {
            points.contains(a) && points.contains(b)
        }
        PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. } => {
            entities.contains(curve)
        }
        PlanarConstraint::EllipseRadius { ellipse, .. }
        | PlanarConstraint::EllipseMinorRadius { ellipse, .. } => entities.contains(ellipse),
        PlanarConstraint::ArcLength { arc, .. } => entities.contains(arc),
        PlanarConstraint::OffsetSplineDistance { offset, .. } => entities.contains(offset),
        PlanarConstraint::TangentDistance { line, curve, .. } => {
            entities.contains(line) || entities.contains(curve)
        }
        _ => false,
    }
}

/// Evaluate a Scale Factor expression; returns `(factor, is_invalid, tooltip)`.
pub(super) fn evaluate_scale_factor(
    parameters: &ParameterCollection<u64>,
    text: &str,
) -> (Option<f64>, bool, Option<String>) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return (None, false, None);
    }
    match parameters.evaluate_expression(trimmed) {
        Ok(quantity) if quantity.dimension == Dimension::Unitless => {
            if !quantity.value.is_finite() || quantity.value < 0.0 {
                return (None, true, None);
            }
            let tip = format!("{:.3} ul", quantity.value);
            (Some(quantity.value), false, Some(tip))
        }
        Ok(quantity) => {
            let unit = parameters.units().preferred_name(quantity.dimension);
            let label = if unit.is_empty() { "length" } else { unit };
            (
                None,
                true,
                Some(format!("Expected [ul] but found [{label}]")),
            )
        }
        Err(_) => (None, true, None),
    }
}

impl_desktop_owner! {
    pub(super) fn enter_scale_base(&mut self, tool: &mut SketchScaleState, base: [f64; 2]) {
        self.sketch_memory.triad = Some(base);
        tool.has_driving_dimensions = false;
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.relax_dimensions = false;
        tool.relax_non_equation_only = false;
        tool.remove_constraints = false;
        if let Ok((has_dims, blocking, has_shared)) = self.inspect_scale_constraints(tool) {
            tool.has_driving_dimensions = has_dims;
            tool.blocking_constraints = blocking;
            tool.has_shared_points = has_shared;
        }
        if tool.has_driving_dimensions {
            match self.sketch_memory.scale_dim_policy {
                GuiSketchScaleDimPolicy::Always => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = false;
                }
                GuiSketchScaleDimPolicy::IfNoEquation => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = true;
                }
                GuiSketchScaleDimPolicy::Never => {
                    tool.relax_dimensions = false;
                }
                GuiSketchScaleDimPolicy::Prompt => {
                    if self.sketch_memory.scale_dim_prompt_mode == GuiPromptMode::NextSession
                        && let Some(saved) = self.sketch_memory.scale_dim_prompt_response
                    {
                        tool.relax_dimensions = saved;
                    } else {
                        tool.stage = ScaleStage::ConfirmDimRelax(base);
                        tool.prompt_frequency = GuiScalePromptFrequency::Always;
                        self.placement_notice("Scale: Relax dimensions?".into());
                        return;
                    }
                }
            }
        }
        self.continue_after_dim_relax(tool, base);
    }

    pub(super) fn continue_after_dim_relax(&mut self, tool: &mut SketchScaleState, base: [f64; 2]) {
        if !tool.blocking_constraints.is_empty() || tool.has_shared_points {
            match self.sketch_memory.scale_geom_policy {
                GuiSketchScaleGeomPolicy::Always => {
                    tool.remove_constraints = true;
                }
                GuiSketchScaleGeomPolicy::Never => {
                    tool.remove_constraints = false;
                }
                GuiSketchScaleGeomPolicy::Prompt => {
                    if self.sketch_memory.scale_geom_prompt_mode == GuiPromptMode::NextSession
                        && let Some(saved) = self.sketch_memory.scale_geom_prompt_response
                    {
                        tool.remove_constraints = saved;
                    } else {
                        tool.stage = ScaleStage::ConfirmGeomRemove(base);
                        tool.prompt_frequency = GuiScalePromptFrequency::Always;
                        self.placement_notice("Scale: Remove constraints?".into());
                        return;
                    }
                }
            }
        }
        self.enter_scale_factor_stage(tool, base);
    }

    pub(super) fn respond_scale_dim_relax(&mut self, relax: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Scale(mut tool)) = self.sketch_tool.take()
        else {
            return Err("scale dim relax: expected an active Scale tool".into());
        };
        let ScaleStage::ConfirmDimRelax(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
            return Err(format!(
                "scale dim relax {relax}: expected ConfirmDimRelax stage"
            ));
        };
        if tool.prompt_frequency == GuiScalePromptFrequency::ThisSession {
            self.sketch_memory.scale_dim_prompt_mode = GuiPromptMode::NextSession;
            self.sketch_memory.scale_dim_prompt_response = Some(relax);
        }
        tool.relax_dimensions = relax;
        tool.relax_non_equation_only = false;
        tool.prompt_frequency = GuiScalePromptFrequency::Always;
        self.continue_after_dim_relax(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
        Ok(true)
    }

    pub(super) fn respond_scale_geom_remove(&mut self, remove: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Scale(mut tool)) = self.sketch_tool.take()
        else {
            return Err("scale geom remove: expected an active Scale tool".into());
        };
        let ScaleStage::ConfirmGeomRemove(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
            return Err(format!(
                "scale geom remove {remove}: expected ConfirmGeomRemove stage"
            ));
        };
        if tool.prompt_frequency == GuiScalePromptFrequency::ThisSession {
            self.sketch_memory.scale_geom_prompt_mode = GuiPromptMode::NextSession;
            self.sketch_memory.scale_geom_prompt_response = Some(remove);
        }
        tool.remove_constraints = remove;
        tool.prompt_frequency = GuiScalePromptFrequency::Always;
        self.enter_scale_factor_stage(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
        Ok(true)
    }

    pub(super) fn enter_scale_factor_stage(&mut self, tool: &mut SketchScaleState, base: [f64; 2]) {
        tool.stage = ScaleStage::Factor(base);
        if tool.factor_text.is_empty() {
            tool.factor_text = "0".into();
            tool.factor_selected_all = true;
            tool.factor_revision = tool.factor_revision.wrapping_add(1);
            tool.factor_value = Some(0.0);
            tool.factor_invalid = false;
            tool.factor_tooltip = Some("0.000 ul".into());
        }
        let factor = tool.factor_value.unwrap_or(0.0);
        tool.preview = self.compute_scale_preview(tool, base, factor);
        self.placement_notice("Scale: Enter scale factor".into());
    }

    fn inspect_scale_constraints(
        &self,
        tool: &SketchScaleState,
    ) -> Result<(bool, Vec<SketchConstraintId>, bool), String> {
        let geometry = self.sketch_geometry(tool.edit)?;
        Ok(inspect_scale_constraints_for_geometry(
            geometry,
            &tool.entities,
        ))
    }

    fn scale_options(tool: &SketchScaleState) -> SketchScaleOptions {
        SketchScaleOptions {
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

    pub(super) fn refresh_scale_factor_state(&mut self) -> Result<(), String> {
        let Some(crate::sketch_tool::SketchToolState::Scale(mut tool)) = self.sketch_tool.take()
        else {
            return Ok(());
        };
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?;
        let (value, invalid, tooltip) =
            evaluate_scale_factor(&session.snapshot().parameters, &tool.factor_text);
        tool.factor_value = value;
        tool.factor_invalid = invalid;
        tool.factor_tooltip = tooltip;
        tool.preview = match (tool.stage, value) {
            (ScaleStage::Factor(base), Some(factor)) => {
                self.compute_scale_preview(&tool, base, factor)
            }
            _ => None,
        };
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
        Ok(())
    }

    fn compute_scale_preview(
        &self,
        tool: &SketchScaleState,
        base: [f64; 2],
        factor: f64,
    ) -> Option<ViewportSketchPreview> {
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        if let Ok(placed) = session.snapshot().sketches.get(tool.edit.sketch)
            && !tool.entities.is_empty()
            && tool.entities.iter().all(|id| placed.image(*id).is_some())
        {
            if factor <= 0.0 {
                return None;
            }
            let rects: Vec<[[f64; 2]; 4]> = tool
                .entities
                .iter()
                .filter_map(|id| placed.image(*id))
                .map(|img| {
                    img.corners().map(|c| {
                        [
                            base[0] + (c[0] - base[0]) * factor,
                            base[1] + (c[1] - base[1]) * factor,
                        ]
                    })
                })
                .collect();
            return crate::owner::sketch_tools_gui::sketch_image::props::image_boundary_preview(
                tool.edit.plane,
                &rects,
            );
        }
        let opts = Self::scale_options(tool);
        let preview = session
            .preview_sketch_scale(tool.edit.sketch, &tool.entities, base, factor, &opts)
            .ok()?;
        let geometry = preview.geometry;
        let members = if factor == 0.0 {
            preview
                .members
                .into_iter()
                .filter(|id| {
                    geometry.circle(*id).is_ok()
                        || geometry.ellipse(*id).is_ok()
                        || geometry.line(*id).is_ok()
                        || geometry.arc(*id).is_ok()
                })
                .collect()
        } else {
            preview.members
        };
        Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(geometry),
            members,
        })
    }

    pub(super) fn apply_sketch_scale(&mut self) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Scale(mut tool)) = self.sketch_tool.take()
        else {
            return Err("scale apply: expected an active Scale tool".into());
        };
        let ScaleStage::Factor(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
            return Err("scale apply: expected Factor stage".into());
        };
        let Some(factor) = tool.factor_value.filter(|_| !tool.factor_invalid) else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
            return Ok(false);
        };
        if tool.menu_dismissed_ref {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
            return Ok(true);
        }
        let recent = tool.factor_text.trim().to_string();
        if !recent.is_empty() && !self.sketch_memory.scale_recent_factors.contains(&recent) {
            self.sketch_memory.scale_recent_factors.insert(0, recent);
            self.sketch_memory.scale_recent_factors.truncate(6);
        }
        let edit = tool.edit;
        let image_ids: Vec<SketchEntityId> = self
            .files
            .workspace()
            .session(edit.document)
            .ok()
            .and_then(|s| s.snapshot().sketches.get(edit.sketch).ok())
            .map(|placed| {
                tool.entities
                    .iter()
                    .copied()
                    .filter(|id| placed.image(*id).is_some())
                    .collect()
            })
            .unwrap_or_default();
        let has_ellipse = self
            .files
            .workspace()
            .session(edit.document)
            .ok()
            .and_then(|s| s.snapshot().sketches.get(edit.sketch).ok())
            .is_some_and(|placed| {
                let geom = placed.geometry();
                tool.entities.iter().any(|id| geom.ellipse(*id).is_ok())
            });
        if has_ellipse
            && self.sketch_memory.scale_dim_policy == GuiSketchScaleDimPolicy::Never
            && self.sketch_memory.scale_geom_policy == GuiSketchScaleGeomPolicy::Never
        {
            tool.stage = ScaleStage::ConstrainedRejection;
            tool.preview = None;
            self.placement_notice("Scale could not be completed".into());
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
            return Ok(true);
        }
        let commit: Result<(), String> =
            if !image_ids.is_empty() && image_ids.len() == tool.entities.len() {
                self.files
                    .commands(edit.document)
                    .map_err(|e| e.to_string())?
                    .run("Scale", |snapshot, _| {
                        for id in &image_ids {
                            snapshot
                                .sketches
                                .scale_image(edit.sketch, *id, base, factor)
                                .map_err(|e| e.to_string())?;
                        }
                        Ok::<(), String>(())
                    })
                    .map_err(|e| e.to_string())
            } else {
                let opts = Self::scale_options(&tool);
                self.files
                    .commands(edit.document)
                    .map_err(|e| e.to_string())?
                    .scale_sketch_entities(edit.sketch, &tool.entities, base, factor, &opts)
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            };
        match commit {
            Ok(_) => {
                tool.generation = self.capture_sketch_tool_context()?.1;
                self.clear_geometric_picks(edit)?;
                self.reset_scale_to_geometry(&mut tool);
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
                Ok(true)
            }
            Err(_) => {
                tool.stage = ScaleStage::ConstrainedRejection;
                tool.preview = None;
                self.placement_notice("Scale could not be completed".into());
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Scale(tool));
                Ok(true)
            }
        }
    }
}
