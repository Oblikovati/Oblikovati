// SPDX-License-Identifier: GPL-2.0-only
//! Picking helpers for 2D Sketch Project Geometry (other sketches, solid vertices/edges, visible origin axes).
use super::super::super::sketch_picking::{SketchPickFilter, pick_witness};
use super::super::super::*;
use super::{PROJECT_GEOMETRY_PROMPT, SketchProjectGeometryState};
use crate::HeadWindow;
use crate::part_scene::pick_candidates::{PickCandidates, PickCoverage, PickTarget};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{FeatureId, work_axis::WorkAxisReference},
    origin_visibility::OriginItem,
    sketch::SketchEntityId,
};

const SOLID_VERTEX_REACH_PX: f64 = 12.0;
const ORIGIN_AXIS_REACH_PX: f64 = 12.0;
const SOLID_RAY_TOLERANCE_CM: f64 = 0.25;

enum ProjectPickTarget {
    SketchEntity {
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    },
    SolidVertex {
        feature: FeatureId,
        key: Vec<u8>,
        point: [f64; 3],
    },
    SolidEdge {
        feature: FeatureId,
        key: Vec<u8>,
        segments: Vec<[[f64; 3]; 2]>,
    },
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
    pub(super) fn project_geometry_at_pixel(
        &mut self,
        tool: &mut SketchProjectGeometryState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(target) = self.pick_projectable_target(tool, pixel, window)? else {
            return Ok(false);
        };
        let edit = tool.edit;
        let created = self
            .files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .run("Project Geometry", |snapshot, ids| match target {
                ProjectPickTarget::SketchEntity { sketch, entity } => {
                    snapshot.project_sketch_entity_into_sketch(sketch, entity, edit.sketch, ids)
                }
                ProjectPickTarget::SolidVertex {
                    feature,
                    key,
                    point,
                } => snapshot.project_solid_vertex_into_sketch(
                    feature,
                    key,
                    point,
                    edit.sketch,
                    edit.plane,
                    ids,
                ),
                ProjectPickTarget::SolidEdge {
                    feature,
                    key,
                    segments,
                } => snapshot.project_solid_edge_into_sketch(
                    feature,
                    key,
                    &segments,
                    edit.sketch,
                    edit.plane,
                    ids,
                ),
            })
            .map_err(|e| e.to_string())?;
        if created.is_some() {
            tool.generation = self.capture_sketch_tool_context()?.1;
            self.placement_notice(PROJECT_GEOMETRY_PROMPT.into());
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn replace_reference_at_pixel(
        &mut self,
        tool: &SketchProjectGeometryState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(target_entity) = tool.replace_target else {
            return Ok(false);
        };
        let Some(new_axis) = self.pick_visible_origin_axis(tool.edit.document, pixel, window)?
        else {
            return Ok(false);
        };
        let edit = tool.edit;
        self.files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .run("Replace Reference", |snapshot, _| {
                snapshot.replace_sketch_projection_axis(edit.sketch, target_entity, new_axis)
            })
            .map_err(|e| e.to_string())
    }

    fn pick_projectable_target(
        &self,
        tool: &SketchProjectGeometryState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ProjectPickTarget>, String> {
        if let Some(hit) = self.pick_solid_vertex_target(tool.edit.document, pixel, window)? {
            return Ok(Some(hit));
        }
        if let Some(hit) = self.pick_other_sketch_entity(tool, pixel, window)? {
            return Ok(Some(hit));
        }
        self.pick_solid_edge_target_for_2d(tool.edit.document, pixel, window)
    }

    fn pick_other_sketch_entity(
        &self,
        tool: &SketchProjectGeometryState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ProjectPickTarget>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?;
        let snapshot = session.snapshot();
        for filter in [SketchPickFilter::Curves, SketchPickFilter::Any] {
            for placed in snapshot.sketches.sketches() {
                if placed.id() == tool.edit.sketch || !placed.visible() {
                    continue;
                }
                let Ok(plane) = snapshot.resolve_sketch_plane(placed.id()) else {
                    continue;
                };
                if let Some(hit) = pick_witness(placed.geometry(), plane, pixel, window, filter)? {
                    return Ok(Some(ProjectPickTarget::SketchEntity {
                        sketch: placed.id(),
                        entity: hit.entity,
                    }));
                }
            }
        }
        Ok(None)
    }

    fn pick_solid_vertex_target(
        &self,
        document: u64,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ProjectPickTarget>, String> {
        let mut best: Option<(f64, ProjectPickTarget)> = None;
        for (feature, key, point) in self
            .part_scenes
            .visible_solid_vertices(&self.files, document)?
        {
            let Ok(vpx) = window.model_pixel(point) else {
                continue;
            };
            let dist = (f64::from(vpx[0] - pixel[0])).hypot(f64::from(vpx[1] - pixel[1]));
            if dist <= SOLID_VERTEX_REACH_PX
                && best.as_ref().is_none_or(|(best_d, _)| dist < *best_d)
            {
                best = Some((
                    dist,
                    ProjectPickTarget::SolidVertex {
                        feature,
                        key,
                        point,
                    },
                ));
            }
        }
        Ok(best.map(|(_, target)| target))
    }

    fn pick_solid_edge_target_for_2d(
        &self,
        document: u64,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ProjectPickTarget>, String> {
        let Ok(ray) = window.view_line(pixel) else {
            return Ok(None);
        };
        let mut candidates = PickCandidates::new(PickCoverage::NamedEdgesAndFaces);
        if self
            .part_scenes
            .append_edge_candidates(
                &self.files,
                document,
                ray,
                SOLID_RAY_TOLERANCE_CM,
                &mut candidates,
            )
            .is_err()
        {
            return Ok(None);
        }
        let Some(PickTarget::Edge(feature, key)) = candidates.nearest()? else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace.session(document).map_err(|e| e.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|e| e.to_string())?
            .internal_name;
        let segments = self
            .part_scenes
            .edge_outline(session, guid, feature, &key)?;
        Ok(
            (!segments.is_empty()).then_some(ProjectPickTarget::SolidEdge {
                feature,
                key,
                segments,
            }),
        )
    }

    fn pick_visible_origin_axis(
        &self,
        document: u64,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<WorkAxisReference>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let visibility = &session.snapshot().origin_visibility;
        let axes = [
            (
                OriginItem::XAxis,
                WorkAxisReference::OriginX,
                [1.0, 0.0, 0.0],
            ),
            (
                OriginItem::YAxis,
                WorkAxisReference::OriginY,
                [0.0, 1.0, 0.0],
            ),
            (
                OriginItem::ZAxis,
                WorkAxisReference::OriginZ,
                [0.0, 0.0, 1.0],
            ),
        ];
        let mut best: Option<(f64, WorkAxisReference)> = None;
        for (item, axis_ref, dir) in axes {
            if !visibility.is_visible(item) {
                continue;
            }
            let Ok(a) = window.model_pixel(dir.map(|v| -v * 5.0)) else {
                continue;
            };
            let Ok(b) = window.model_pixel(dir.map(|v| v * 5.0)) else {
                continue;
            };
            let dist = point_to_segment_px(pixel, a, b);
            if dist <= ORIGIN_AXIS_REACH_PX
                && best.as_ref().is_none_or(|(best_d, _)| dist < *best_d)
            {
                best = Some((dist, axis_ref));
            }
        }
        Ok(best.map(|(_, axis)| axis))
    }
}

fn point_to_segment_px(p: [i32; 2], a: [i32; 2], b: [i32; 2]) -> f64 {
    let [px, py] = [f64::from(p[0]), f64::from(p[1])];
    let [ax, ay] = [f64::from(a[0]), f64::from(a[1])];
    let [dx, dy] = [f64::from(b[0]) - ax, f64::from(b[1]) - ay];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-9 {
        return (px - ax).hypot(py - ay);
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0);
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}
