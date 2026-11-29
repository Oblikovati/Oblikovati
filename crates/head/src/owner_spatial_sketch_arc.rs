// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Arc placement, selection, right-click hover, and commit logic.
use super::overlay::plane_normal;
use super::pick::distance3;
use super::*;
use oblikovati_gui::{GuiSpatialArcMode, GuiSpatialLastCommand};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketchArc, SpatialSketchPoint},
};
use std::collections::BTreeSet;

/// Active 3D Sketch Arc tool and spatial arc/point selection state.
#[derive(Default)]
pub(in crate::owner) struct SpatialArcToolState {
    pub mode: Option<GuiSpatialArcMode>,
    pub points: Vec<([f64; 3], Option<SketchEntityId>)>,
    pub selected_arc: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_point: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_arc: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_point: Option<(DocumentSketchId, SketchEntityId)>,
    pub curvature_arcs: BTreeSet<(u64, u64)>,
    pub context_overlap_pos: Option<[f64; 3]>,
    pub last_pick_pos: Option<[f64; 3]>,
    pub last_command: GuiSpatialLastCommand,
}

impl SpatialArcToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.mode = None;
        self.points.clear();
        self.selected_arc = None;
        self.selected_point = None;
        self.hovered_arc = None;
        self.hovered_point = None;
        self.context_overlap_pos = None;
        self.last_pick_pos = None;
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_arc = None;
        self.selected_point = None;
        self.hovered_arc = None;
        self.hovered_point = None;
        self.context_overlap_pos = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        let mode = self.mode?;
        Some(match (mode, self.points.len()) {
            (GuiSpatialArcMode::ThreePoint, 0) => "Select start of arc",
            (GuiSpatialArcMode::ThreePoint, 1) => "Select end of arc",
            (GuiSpatialArcMode::ThreePoint, _) => "Select point on arc",
            (GuiSpatialArcMode::CenterPoint, 0) => "Select center",
            (GuiSpatialArcMode::CenterPoint, 1) => "Select start point",
            (GuiSpatialArcMode::CenterPoint, _) => "Select end point",
        })
    }

    pub(in crate::owner) fn dynamic_hud_fields(
        &self,
        dynamic_enabled: bool,
        hover_point: Option<[f64; 3]>,
        plane_index: u8,
    ) -> (bool, bool, String, String) {
        if !dynamic_enabled || self.mode != Some(GuiSpatialArcMode::CenterPoint) {
            return (false, false, String::new(), String::new());
        }
        match self.points.as_slice() {
            [(center, _)] => {
                let r_cm = hover_point
                    .map(|p| distance3(*center, p))
                    .filter(|r| r.is_finite() && *r > 1e-6)
                    .unwrap_or(1.0);
                (true, false, format!("{:.3} mm", r_cm * 10.0), String::new())
            }
            [(center, _), (start, _)] => {
                let hint = hover_point.unwrap_or([center[0], center[1] + 1.0, center[2]]);
                let angle_deg = SpatialSketchArc::from_center_start_end(
                    SketchEntityId(1),
                    SketchEntityId(2),
                    SketchEntityId(3),
                    SketchEntityId(4),
                    *center,
                    *start,
                    hint,
                    plane_normal(plane_index),
                )
                .map(|(arc, _)| arc.sweep_radians.to_degrees())
                .unwrap_or(90.0);
                (false, true, String::new(), format!("{angle_deg:.1} deg"))
            }
            _ => (false, false, String::new(), String::new()),
        }
    }

    pub(in crate::owner) fn preview_arc(
        &self,
        hover_point: Option<[f64; 3]>,
        plane_index: u8,
    ) -> Option<(SpatialSketchArc, [f64; 3], [f64; 3])> {
        let mode = self.mode?;
        let hover = hover_point?;
        let [(p0, _), (p1, _)] = self.points.as_slice() else {
            return None;
        };
        match mode {
            GuiSpatialArcMode::ThreePoint => {
                let (arc, center) = SpatialSketchArc::from_three_points(
                    SketchEntityId(1),
                    SketchEntityId(2),
                    SketchEntityId(3),
                    SketchEntityId(4),
                    *p0,
                    *p1,
                    hover,
                )
                .ok()?;
                Some((arc, center, *p0))
            }
            GuiSpatialArcMode::CenterPoint => {
                let (arc, _) = SpatialSketchArc::from_center_start_end(
                    SketchEntityId(1),
                    SketchEntityId(2),
                    SketchEntityId(3),
                    SketchEntityId(4),
                    *p0,
                    *p1,
                    hover,
                    plane_normal(plane_index),
                )
                .ok()?;
                Some((arc, *p0, *p1))
            }
        }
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
    pub(in crate::owner) fn start_spatial_arc(&mut self, mode: GuiSpatialArcMode) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.arc.mode = Some(mode);
        st.arc.points.clear();
        st.arc.clear_selection();
        st.arc.last_command = match mode {
            GuiSpatialArcMode::ThreePoint => GuiSpatialLastCommand::ArcThreePoint,
            GuiSpatialArcMode::CenterPoint => GuiSpatialLastCommand::ArcCenterPoint,
        };
        st.last_command_was_line = false;
        true
    }

    pub(in crate::owner) fn place_spatial_arc_point(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        position: [f64; 3],
        existing_point: Option<SketchEntityId>,
        pick_cue: Option<String>,
    ) -> Result<bool, String> {
        let Some(mode) = self.create_features.spatial_sketch.line.arc.mode else {
            return Ok(false);
        };
        let stage = self.create_features.spatial_sketch.line.arc.points.len();
        if stage < 2 {
            let st = &mut self.create_features.spatial_sketch.line;
            st.triad_origin = position;
            st.arc.points.push((position, existing_point));
            st.pick_cue = pick_cue;
            return Ok(true);
        }
        let p0 = self.create_features.spatial_sketch.line.arc.points[0];
        let p1 = self.create_features.spatial_sketch.line.arc.points[1];
        let plane_index = self.create_features.spatial_sketch.line.plane_index;
        let sketch_name = self.commit_spatial_arc(
            document,
            sketch_id,
            mode,
            p0,
            p1,
            (position, existing_point),
            plane_normal(plane_index),
        )?;
        let st = &mut self.create_features.spatial_sketch.line;
        st.triad_origin = position;
        st.arc.points.clear();
        st.pick_cue = pick_cue.or_else(|| Some(format!("1. Point ({sketch_name})")));
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_spatial_arc(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        mode: GuiSpatialArcMode,
        p0: ([f64; 3], Option<SketchEntityId>),
        p1: ([f64; 3], Option<SketchEntityId>),
        p2: ([f64; 3], Option<SketchEntityId>),
        plane_norm: [f64; 3],
    ) -> Result<String, String> {
        let label = match mode {
            GuiSpatialArcMode::ThreePoint => "3D Three Point Arc",
            GuiSpatialArcMode::CenterPoint => "3D Center Point Arc",
        };
        let name = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let sketch_name = current.name().unwrap_or("3D Sketch").to_owned();
                let mut points = current.points().to_vec();
                let mut arcs = current.arcs().to_vec();
                let mut center_points = current.center_points().to_vec();
                let (arc, center_id) = match mode {
                    GuiSpatialArcMode::ThreePoint => {
                        let center_id = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        let start_id = match p0.1 {
                            Some(id) if points.iter().any(|p| p.id == id) => id,
                            _ => {
                                let id = ids
                                    .allocate_sketch_entity()
                                    .map_err(|cause| cause.to_string())?;
                                points.push(SpatialSketchPoint { id, position: p0.0 });
                                id
                            }
                        };
                        let end_id = match p1.1 {
                            Some(id) if points.iter().any(|p| p.id == id) => id,
                            _ => {
                                let id = ids
                                    .allocate_sketch_entity()
                                    .map_err(|cause| cause.to_string())?;
                                points.push(SpatialSketchPoint { id, position: p1.0 });
                                id
                            }
                        };
                        let arc_id = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        let (arc, center_pos) = SpatialSketchArc::from_three_points(
                            arc_id, center_id, start_id, end_id, p0.0, p1.0, p2.0,
                        )?;
                        points.push(SpatialSketchPoint {
                            id: center_id,
                            position: center_pos,
                        });
                        (arc, center_id)
                    }
                    GuiSpatialArcMode::CenterPoint => {
                        let center_id = match p0.1 {
                            Some(id) if points.iter().any(|p| p.id == id) => id,
                            _ => {
                                let id = ids
                                    .allocate_sketch_entity()
                                    .map_err(|cause| cause.to_string())?;
                                points.push(SpatialSketchPoint { id, position: p0.0 });
                                id
                            }
                        };
                        let start_id = match p1.1 {
                            Some(id) if points.iter().any(|p| p.id == id) => id,
                            _ => {
                                let id = ids
                                    .allocate_sketch_entity()
                                    .map_err(|cause| cause.to_string())?;
                                points.push(SpatialSketchPoint { id, position: p1.0 });
                                id
                            }
                        };
                        let end_id = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        let arc_id = ids
                            .allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())?;
                        let (arc, end_pos) = SpatialSketchArc::from_center_start_end(
                            arc_id, center_id, start_id, end_id, p0.0, p1.0, p2.0, plane_norm,
                        )?;
                        points.push(SpatialSketchPoint {
                            id: end_id,
                            position: end_pos,
                        });
                        (arc, center_id)
                    }
                };
                arcs.push(arc);
                if !center_points.contains(&center_id) {
                    center_points.push(center_id);
                }
                let updated = current.with_arcs_and_points(points, arcs, center_points)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(sketch_name)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(name)
    }

    pub(in crate::owner) fn toggle_selected_arc_construction(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some((sketch_id, arc_id)) = self.create_features.spatial_sketch.line.arc.selected_arc
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Construction", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let points = current.points().to_vec();
                let mut arcs = current.arcs().to_vec();
                let center_points = current.center_points().to_vec();
                if let Some(slot) = arcs.iter_mut().find(|a| a.id == arc_id) {
                    slot.construction = !slot.construction;
                }
                let updated = current.with_arcs_and_points(points, arcs, center_points)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn toggle_selected_arc_curvature(&mut self) -> bool {
        let arc = &mut self.create_features.spatial_sketch.line.arc;
        let Some((sketch_id, arc_id)) = arc.selected_arc else {
            return false;
        };
        let key = (sketch_id.0, arc_id.0);
        if !arc.curvature_arcs.remove(&key) {
            arc.curvature_arcs.insert(key);
        }
        true
    }

    pub(in crate::owner) fn toggle_selected_point_center_point(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some((sketch_id, pt_id)) = self.create_features.spatial_sketch.line.arc.selected_point
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Center Point", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let points = current.points().to_vec();
                let arcs = current.arcs().to_vec();
                let mut center_points = current.center_points().to_vec();
                if let Some(pos) = center_points.iter().position(|id| *id == pt_id) {
                    center_points.remove(pos);
                } else {
                    center_points.push(pt_id);
                }
                let updated = current.with_arcs_and_points(points, arcs, center_points)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}
