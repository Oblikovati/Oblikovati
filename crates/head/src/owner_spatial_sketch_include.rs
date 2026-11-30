// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Include Geometry tool: solid edge picking, green highlight,
//! associative included-curve creation, Break Link, Construction, and Delete.
#[path = "owner_spatial_sketch_include_ops.rs"]
mod ops;

pub(in crate::owner) use ops::{
    append_include_geometry_preview, append_spatial_included_curves, ray_hits_included_curve,
};

use super::super::parallel::reset_constraint_tools;
use super::super::*;
use crate::part_scene::pick_candidates::{PickCandidates, PickCoverage, PickTarget};
use oblikovati_gui::{GuiSpatialIncludeGeometryState, GuiSpatialLastCommand};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchIncludedCurve, SpatialSketchPoint},
};

pub(in crate::owner) const INCLUDE_GEOMETRY_PROMPT: &str =
    "Select edge or sketch geometry to include";

type PickedSolidEdge = (Vec<u8>, Vec<[[f64; 3]; 2]>);

#[derive(Default)]
pub(in crate::owner) struct SpatialIncludeGeometryToolState {
    pub active: bool,
    pub hovered_edge_segments: Vec<[[f64; 3]; 2]>,
    pub highlighted_edge_segments: Vec<[[f64; 3]; 2]>,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
    pub last_included_sketch_name: Option<String>,
}

impl SpatialIncludeGeometryToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.hovered_edge_segments.clear();
        self.highlighted_edge_segments.clear();
        self.selected_curve = None;
        self.last_included_sketch_name = None;
    }

    pub(in crate::owner) fn clear_selection(&mut self) {
        self.selected_curve = None;
    }

    pub(in crate::owner) fn cancel_on_escape(&mut self, pick_cue: &mut Option<String>) -> bool {
        if self.active {
            self.active = false;
            self.hovered_edge_segments.clear();
            self.highlighted_edge_segments.clear();
            *pick_cue = self
                .last_included_sketch_name
                .take()
                .map(|name| format!("1. Curve ({name})"));
            return true;
        }
        false
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        self.active.then_some(INCLUDE_GEOMETRY_PROMPT)
    }

    pub(in crate::owner) fn gui_state(
        &self,
        sketch: Option<&SpatialSketch>,
    ) -> GuiSpatialIncludeGeometryState {
        let curve = self
            .selected_curve
            .and_then(|(_, cid)| sketch.and_then(|s| s.included_curve(cid)));
        GuiSpatialIncludeGeometryState {
            active: self.active,
            plus_marker: self.active,
            edge_highlighted: self.active
                && (!self.highlighted_edge_segments.is_empty()
                    || !self.hovered_edge_segments.is_empty()),
            selected_curve: self.selected_curve,
            selected_curve_construction: curve.is_some_and(|c| c.construction),
            selected_curve_link_broken: curve.is_some_and(|c| c.link_broken),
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
    pub(in crate::owner) fn dispatch_spatial_include_geometry_action(
        &mut self,
        document: u64,
        action: &oblikovati_gui::GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        use oblikovati_gui::GuiSpatialSketchAction as A;
        match action {
            A::StartIncludeGeometry | A::RepeatIncludeGeometry => {
                Some(Ok(self.start_spatial_include_geometry()))
            }
            A::BreakIncludedCurveLink { sketch, curve } => {
                Some(self.break_spatial_included_curve_link(document, *sketch, *curve))
            }
            A::ToggleConstruction => {
                let selected = self
                    .create_features
                    .spatial_sketch
                    .line
                    .include_geometry
                    .selected_curve?;
                Some(
                    self.toggle_spatial_included_curve_construction(
                        document, selected.0, selected.1,
                    ),
                )
            }
            A::DeleteSelectedEntity => {
                let selected = self
                    .create_features
                    .spatial_sketch
                    .line
                    .include_geometry
                    .selected_curve?;
                Some(self.delete_spatial_included_curve(document, selected.0, selected.1))
            }
            _ => None,
        }
    }

    pub(in crate::owner) fn hover_spatial_draw_tools(&mut self, document: u64, ray: [[f64; 3]; 2]) {
        self.hover_spatial_curve_on_face(ray);
        self.hover_spatial_include_geometry(document, ray);
    }

    pub(in crate::owner) fn pick_spatial_draw_tool(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Option<Result<bool, String>> {
        if self
            .create_features
            .spatial_sketch
            .line
            .curve_on_face
            .active
        {
            return Some(self.pick_spatial_curve_on_face(document, sketch_id, ray));
        }
        if self
            .create_features
            .spatial_sketch
            .line
            .include_geometry
            .active
        {
            return Some(self.pick_spatial_include_geometry(document, sketch_id, ray, tol));
        }
        None
    }

    pub(in crate::owner) fn start_spatial_include_geometry(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.point.active = false;
        st.point.clear_coords();
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        reset_constraint_tools(st);
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.include_geometry.active = true;
        st.include_geometry.hovered_edge_segments.clear();
        st.include_geometry.highlighted_edge_segments.clear();
        st.include_geometry.selected_curve = None;
        st.include_geometry.last_included_sketch_name = None;
        st.arc.last_command = GuiSpatialLastCommand::IncludeGeometry;
        true
    }

    pub(in crate::owner) fn hover_spatial_include_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) {
        if !self
            .create_features
            .spatial_sketch
            .line
            .include_geometry
            .active
        {
            return;
        }
        let segments = self
            .pick_solid_edge_target(document, ray, 0.35)
            .ok()
            .flatten()
            .map(|(_, segs)| segs)
            .unwrap_or_default();
        self.create_features
            .spatial_sketch
            .line
            .include_geometry
            .hovered_edge_segments = segments;
    }

    pub(in crate::owner) fn pick_spatial_include_geometry(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some((edge_key, segments)) =
            self.pick_solid_edge_target(document, ray, tol.max(0.35))?
        else {
            return Ok(false);
        };
        let samples = ops::segments_to_polyline(&segments);
        if samples.len() < 2 {
            return Ok(false);
        }
        let start = samples[0];
        let end = samples[samples.len() - 1];
        let already_included = self
            .files
            .workspace()
            .session(document)
            .ok()
            .and_then(|s| s.snapshot().sketches.spatial(sketch_id))
            .is_some_and(|sk| {
                sk.included_curves()
                    .iter()
                    .any(|c| !c.link_broken && c.source_edge_key == edge_key)
            });
        if !already_included {
            self.commit_spatial_included_curve(document, sketch_id, start, end, samples, edge_key)?;
        }
        let sketch_name = self
            .files
            .workspace()
            .session(document)
            .ok()
            .and_then(|s| {
                s.snapshot()
                    .sketches
                    .spatial(sketch_id)
                    .and_then(|sk| sk.name().map(str::to_owned))
            })
            .unwrap_or_else(|| "3D Sketch".to_owned());
        let st = &mut self.create_features.spatial_sketch.line;
        st.include_geometry.highlighted_edge_segments = segments;
        st.include_geometry.last_included_sketch_name = Some(sketch_name);
        st.include_geometry.active = true;
        st.arc.last_command = GuiSpatialLastCommand::IncludeGeometry;
        Ok(true)
    }

    fn commit_spatial_included_curve(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        start: [f64; 3],
        end: [f64; 3],
        samples: Vec<[f64; 3]>,
        source_edge_key: Vec<u8>,
    ) -> Result<SketchEntityId, String> {
        let curve_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Include Geometry", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let p0 = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let p1 = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                points.push(SpatialSketchPoint {
                    id: p0,
                    position: start,
                });
                points.push(SpatialSketchPoint {
                    id: p1,
                    position: end,
                });
                let mut included = current.included_curves().to_vec();
                included.push(SpatialSketchIncludedCurve {
                    id: cid,
                    endpoints: [p0, p1],
                    samples,
                    source_edge_key,
                    link_broken: false,
                    construction: false,
                });
                let updated = current.with_points_and_included_curves(points, included)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(cid)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(curve_id)
    }

    fn pick_solid_edge_target(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: f64,
    ) -> Result<Option<PickedSolidEdge>, String> {
        let mut candidates = PickCandidates::new(PickCoverage::NamedEdgesAndFaces);
        self.part_scenes.append_edge_candidates(
            &self.files,
            document,
            ray,
            tolerance,
            &mut candidates,
        )?;
        let Some(PickTarget::Edge(feature, key)) = candidates.nearest()? else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let segments = self
            .part_scenes
            .edge_outline(session, guid, feature, &key)?;
        Ok((!segments.is_empty()).then_some((key, segments)))
    }

    fn break_spatial_included_curve_link(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.mutate_included_curves(document, sketch_id, "Break Link", |curves| {
            let Some(curve) = curves.iter_mut().find(|c| c.id == curve_id) else {
                return false;
            };
            if curve.link_broken {
                return false;
            }
            curve.link_broken = true;
            true
        })
    }

    fn toggle_spatial_included_curve_construction(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        self.mutate_included_curves(document, sketch_id, "Construction", |curves| {
            let Some(curve) = curves.iter_mut().find(|c| c.id == curve_id) else {
                return false;
            };
            curve.construction = !curve.construction;
            true
        })
    }

    fn delete_spatial_included_curve(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        curve_id: SketchEntityId,
    ) -> Result<bool, String> {
        let deleted = self.mutate_included_curves(document, sketch_id, "Delete", |curves| {
            let before = curves.len();
            curves.retain(|c| c.id != curve_id);
            curves.len() != before
        })?;
        if deleted
            && self
                .create_features
                .spatial_sketch
                .line
                .include_geometry
                .selected_curve
                == Some((sketch_id, curve_id))
        {
            self.create_features
                .spatial_sketch
                .line
                .include_geometry
                .selected_curve = None;
        }
        Ok(deleted)
    }

    fn mutate_included_curves(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        label: &str,
        mutate: impl FnOnce(&mut Vec<SpatialSketchIncludedCurve>) -> bool,
    ) -> Result<bool, String> {
        let mut changed = false;
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut curves = current.included_curves().to_vec();
                changed = mutate(&mut curves);
                if !changed {
                    return Ok::<_, String>(());
                }
                let updated = current.with_included_curves(curves)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        if changed {
            self.part_scenes.invalidate_presentation();
        }
        Ok(changed)
    }
}
