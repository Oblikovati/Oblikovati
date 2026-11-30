// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch `Equation Curve` authoring, preview, and state.
#[path = "owner_spatial_sketch_equation_curve_ops.rs"]
mod ops;

pub(in crate::owner) use ops::{
    append_equation_curve_preview, append_spatial_equation_curves,
    point_distance_to_equation_curve, ray_hits_equation_curve,
};

use super::super::*;
use oblikovati_gui::{GuiSpatialEquationCurveState, GuiSpatialSketchAction};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialEquationCoordinateSystem, SpatialSketch, SpatialSketchEquationCurve,
        SpatialSketchPoint, eval_parametric_expr, sample_equation_curve,
    },
};
use std::collections::BTreeSet;

pub(in crate::owner) struct SpatialEquationCurveToolState {
    pub active: bool,
    pub editing_id: Option<SketchEntityId>,
    pub remembered_coordinate_system: SpatialEquationCoordinateSystem,
    pub coordinate_system: SpatialEquationCoordinateSystem,
    pub expr_1: String,
    pub expr_2: String,
    pub expr_3: String,
    pub t_min_text: String,
    pub t_max_text: String,
    pub field_focused: bool,
    pub pin_position: bool,
    pub auto_fade: bool,
    pub preview_points: Option<Vec<[f64; 3]>>,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
    pub curvature_curves: BTreeSet<(u64, u64)>,
}

impl Default for SpatialEquationCurveToolState {
    fn default() -> Self {
        Self {
            active: false,
            editing_id: None,
            remembered_coordinate_system: SpatialEquationCoordinateSystem::Cartesian,
            coordinate_system: SpatialEquationCoordinateSystem::Cartesian,
            expr_1: "0".to_owned(),
            expr_2: "0".to_owned(),
            expr_3: "0".to_owned(),
            t_min_text: "0".to_owned(),
            t_max_text: "1".to_owned(),
            field_focused: false,
            pin_position: false,
            auto_fade: false,
            preview_points: None,
            selected_curve: None,
            curvature_curves: BTreeSet::new(),
        }
    }
}

impl SpatialEquationCurveToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.editing_id = None;
        self.field_focused = false;
        self.preview_points = None;
        self.selected_curve = None;
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_curve = None;
    }

    pub(in crate::owner) fn open_new(&mut self) {
        self.active = true;
        self.editing_id = None;
        self.coordinate_system = self.remembered_coordinate_system;
        self.expr_1 = "0".to_owned();
        self.expr_2 = "0".to_owned();
        self.expr_3 = "0".to_owned();
        self.t_min_text = "0".to_owned();
        self.t_max_text = "1".to_owned();
        self.field_focused = false;
        self.preview_points = None;
    }

    pub(in crate::owner) fn open_edit(&mut self, curve: &SpatialSketchEquationCurve) {
        self.active = true;
        self.editing_id = Some(curve.id);
        self.coordinate_system = curve.coordinate_system;
        self.remembered_coordinate_system = curve.coordinate_system;
        self.expr_1 = curve.expr_1.clone();
        self.expr_2 = curve.expr_2.clone();
        self.expr_3 = curve.expr_3.clone();
        self.t_min_text = format_clean_num(curve.t_min);
        self.t_max_text = format_clean_num(curve.t_max);
        self.field_focused = false;
        self.recompute_preview();
    }

    pub(in crate::owner) fn close(&mut self) {
        self.active = false;
        self.editing_id = None;
        self.field_focused = false;
        self.preview_points = None;
    }

    pub(in crate::owner) fn recompute_preview(&mut self) {
        let Ok(t_min) = eval_parametric_expr(&self.t_min_text, 0.0) else {
            self.preview_points = None;
            return;
        };
        let Ok(t_max) = eval_parametric_expr(&self.t_max_text, 0.0) else {
            self.preview_points = None;
            return;
        };
        self.preview_points = sample_equation_curve(
            self.coordinate_system,
            &self.expr_1,
            &self.expr_2,
            &self.expr_3,
            t_min,
            t_max,
            64,
            0.1,
        )
        .ok();
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        self.active
            .then_some("Select a dimension to reference the parameter")
    }

    pub(in crate::owner) fn gui_state(
        &self,
        spatial: Option<&SpatialSketch>,
    ) -> GuiSpatialEquationCurveState {
        let selected_curve_construction = self
            .selected_curve
            .and_then(|(_, cid)| spatial.and_then(|s| s.equation_curve(cid)))
            .is_some_and(|c| c.construction);
        let selected_curve_curvature = self
            .selected_curve
            .is_some_and(|(sid, cid)| self.curvature_curves.contains(&(sid.0, cid.0)));
        GuiSpatialEquationCurveState {
            active: self.active,
            coordinate_system: self.coordinate_system,
            expr_1: self.expr_1.clone(),
            expr_2: self.expr_2.clone(),
            expr_3: self.expr_3.clone(),
            t_min_text: self.t_min_text.clone(),
            t_max_text: self.t_max_text.clone(),
            show_units_enabled: false,
            can_accept: self.preview_points.is_some(),
            preview_active: self.preview_points.is_some(),
            field_focused: self.field_focused,
            pin_position: self.pin_position,
            auto_fade: self.auto_fade,
            selected_curve: self.selected_curve,
            selected_curve_construction,
            selected_curve_curvature,
        }
    }
}

fn format_clean_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v}")
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn dispatch_spatial_equation_curve_action(
        &mut self,
        document: u64,
        action: &GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        match action {
            GuiSpatialSketchAction::StartEquationCurve => {
                Some(Ok(self.start_spatial_equation_curve()))
            }
            GuiSpatialSketchAction::EditSelectedEquationCurve => {
                Some(self.edit_selected_spatial_equation_curve(document))
            }
            GuiSpatialSketchAction::SetEquationCurveCoordinateSystem(system) => {
                let eq = &mut self.create_features.spatial_sketch.line.equation_curve;
                eq.coordinate_system = *system;
                eq.remembered_coordinate_system = *system;
                eq.recompute_preview();
                Some(Ok(true))
            }
            GuiSpatialSketchAction::SetEquationCurveExpr { index, text } => {
                let eq = &mut self.create_features.spatial_sketch.line.equation_curve;
                match index {
                    0 => eq.expr_1 = text.clone(),
                    1 => eq.expr_2 = text.clone(),
                    2 => eq.expr_3 = text.clone(),
                    _ => return Some(Ok(false)),
                }
                eq.recompute_preview();
                Some(Ok(true))
            }
            GuiSpatialSketchAction::SetEquationCurveRange { is_max, text } => {
                let eq = &mut self.create_features.spatial_sketch.line.equation_curve;
                if *is_max {
                    eq.t_max_text = text.clone();
                } else {
                    eq.t_min_text = text.clone();
                }
                eq.recompute_preview();
                Some(Ok(true))
            }
            GuiSpatialSketchAction::SetEquationCurveFieldFocused(focused) => {
                self.create_features
                    .spatial_sketch
                    .line
                    .equation_curve
                    .field_focused = *focused;
                Some(Ok(true))
            }
            GuiSpatialSketchAction::ToggleEquationCurvePin => {
                let eq = &mut self.create_features.spatial_sketch.line.equation_curve;
                eq.pin_position = !eq.pin_position;
                Some(Ok(true))
            }
            GuiSpatialSketchAction::ToggleEquationCurveAutoFade => {
                let eq = &mut self.create_features.spatial_sketch.line.equation_curve;
                eq.auto_fade = !eq.auto_fade;
                Some(Ok(true))
            }
            GuiSpatialSketchAction::AcceptEquationCurve => {
                Some(self.accept_spatial_equation_curve(document))
            }
            GuiSpatialSketchAction::CancelEquationCurve => {
                self.create_features
                    .spatial_sketch
                    .line
                    .equation_curve
                    .close();
                Some(Ok(true))
            }
            GuiSpatialSketchAction::ToggleSelectedEquationCurveCurvature => {
                let eq = &mut self.create_features.spatial_sketch.line.equation_curve;
                let Some((sid, cid)) = eq.selected_curve else {
                    return Some(Ok(false));
                };
                let key = (sid.0, cid.0);
                if !eq.curvature_curves.remove(&key) {
                    eq.curvature_curves.insert(key);
                }
                Some(Ok(true))
            }
            _ => None,
        }
    }

    fn start_spatial_equation_curve(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.point.active = false;
        st.point.clear_coords();
        st.curve_on_face.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        super::super::parallel::reset_constraint_tools(st);
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.spline.clear_selection();
        st.curve_on_face.clear_selection();
        st.candidates.clear();
        st.equation_curve.clear_selection();
        st.equation_curve.open_new();
        true
    }

    fn edit_selected_spatial_equation_curve(&mut self, document: u64) -> Result<bool, String> {
        let Some((sketch_id, curve_id)) = self
            .create_features
            .spatial_sketch
            .line
            .equation_curve
            .selected_curve
        else {
            return Ok(false);
        };
        let curve = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .sketches
                .spatial(sketch_id)
                .and_then(|s| s.equation_curve(curve_id))
                .cloned()
        };
        let Some(curve) = curve else {
            return Ok(false);
        };
        self.start_spatial_equation_curve();
        self.create_features
            .spatial_sketch
            .line
            .equation_curve
            .open_edit(&curve);
        Ok(true)
    }

    fn accept_spatial_equation_curve(&mut self, document: u64) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let eq = &self.create_features.spatial_sketch.line.equation_curve;
        if !eq.active {
            return Ok(false);
        }
        let t_min = eval_parametric_expr(&eq.t_min_text, 0.0)?;
        let t_max = eval_parametric_expr(&eq.t_max_text, 0.0)?;
        let pts = sample_equation_curve(
            eq.coordinate_system,
            &eq.expr_1,
            &eq.expr_2,
            &eq.expr_3,
            t_min,
            t_max,
            64,
            0.1,
        )?;
        let (Some(&start_pos), Some(&end_pos)) = (pts.first(), pts.last()) else {
            return Err("equation curve produced no sample points".to_owned());
        };
        let system = eq.coordinate_system;
        let expr_1 = eq.expr_1.clone();
        let expr_2 = eq.expr_2.clone();
        let expr_3 = eq.expr_3.clone();
        let editing_id = eq.editing_id;
        let label = if editing_id.is_some() {
            "Edit Equation Curve"
        } else {
            "Equation Curve"
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut curves = current.equation_curves().to_vec();
                if let Some(target_id) = editing_id {
                    let slot = curves
                        .iter_mut()
                        .find(|c| c.id == target_id)
                        .ok_or_else(|| format!("equation curve {target_id:?}: not found"))?;
                    if let Some(sp) = points.iter_mut().find(|p| p.id == slot.start_point) {
                        sp.position = start_pos;
                    }
                    if let Some(ep) = points.iter_mut().find(|p| p.id == slot.end_point) {
                        ep.position = end_pos;
                    }
                    slot.coordinate_system = system;
                    slot.expr_1 = expr_1.clone();
                    slot.expr_2 = expr_2.clone();
                    slot.expr_3 = expr_3.clone();
                    slot.t_min = t_min;
                    slot.t_max = t_max;
                } else {
                    let start_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    let end_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    let curve_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(SpatialSketchPoint {
                        id: start_id,
                        position: start_pos,
                    });
                    points.push(SpatialSketchPoint {
                        id: end_id,
                        position: end_pos,
                    });
                    curves.push(SpatialSketchEquationCurve {
                        id: curve_id,
                        coordinate_system: system,
                        expr_1: expr_1.clone(),
                        expr_2: expr_2.clone(),
                        expr_3: expr_3.clone(),
                        t_min,
                        t_max,
                        start_point: start_id,
                        end_point: end_id,
                        construction: false,
                    });
                }
                let updated = current.with_points_and_equation_curves(points, curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features
            .spatial_sketch
            .line
            .equation_curve
            .close();
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
