// SPDX-License-Identifier: GPL-2.0-only
//! Pick, commit, geometry solving, and viewport overlay helpers for 3D Sketch Dimension.
use super::super::{
    line::SpatialLineToolState,
    owner_sweep,
    pick::{distance3, intersect_ray_with_plane},
    select::ray_hits_arc,
};
use super::{SpatialDimensionEditorDraft, SpatialDimensionSelection};
use crate::owner::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchDimension, SpatialSketchDimensionKind,
        connected_lines_shared_vertex, included_angle_deg, resize_arc_to_radius,
        resize_segment_to_length, rotate_connected_endpoint_to_angle,
    },
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const DIM_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const DIM_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_spatial_dimension(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        if self
            .create_features
            .spatial_sketch
            .line
            .dimension
            .editor
            .is_some()
        {
            return Ok(false);
        }
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id).cloned() else {
            return Ok(false);
        };
        let hit_arc = spatial
            .arcs()
            .iter()
            .find(|arc| ray_hits_arc(ray, &spatial, arc, tol).is_some())
            .map(|a| a.id);
        let hit_line = spatial
            .lines()
            .iter()
            .find(|line| {
                spatial
                    .line_endpoints(line)
                    .is_some_and(|(a, b)| owner_sweep::ray_hits_segment(ray, [a, b], tol))
            })
            .map(|l| l.id);
        let st = &mut self.create_features.spatial_sketch.line;
        let click_pixel = st.hud_pixel;
        match st.dimension.selection.clone() {
            None => {
                if let Some(arc_id) = hit_arc {
                    st.dimension.selection = Some(SpatialDimensionSelection::Arc(arc_id));
                    return Ok(true);
                }
                if let Some(line_id) = hit_line {
                    st.dimension.selection = Some(SpatialDimensionSelection::Line(line_id));
                    return Ok(true);
                }
                Ok(false)
            }
            Some(SpatialDimensionSelection::Line(first_id)) => {
                if let Some(second_id) = hit_line
                    && second_id != first_id
                    && let Some(l1) = spatial.line(first_id)
                    && let Some(l2) = spatial.line(second_id)
                    && connected_lines_shared_vertex(*l1, *l2).is_some()
                {
                    st.dimension.selection = Some(SpatialDimensionSelection::ConnectedLines {
                        first: first_id,
                        second: second_id,
                    });
                    return Ok(true);
                }
                let Some(line) = spatial.line(first_id) else {
                    return Ok(false);
                };
                let Some((a, b)) = spatial.line_endpoints(line) else {
                    return Ok(false);
                };
                let mid = [
                    (a[0] + b[0]) * 0.5,
                    (a[1] + b[1]) * 0.5,
                    (a[2] + b[2]) * 0.5,
                ];
                let text_pos = intersect_ray_with_plane(ray, mid, [0.0, 0.0, 1.0]);
                let length_mm = distance3(a, b) * 10.0;
                let name = spatial.next_dimension_name();
                st.dimension.editor = Some(SpatialDimensionEditorDraft {
                    existing_id: None,
                    name,
                    kind: SpatialSketchDimensionKind::Length { line: first_id },
                    driven: st.dimension.driven_mode,
                    generated_value: length_mm,
                    value_text: format!("{length_mm:.6} mm"),
                    text_position: text_pos,
                    screen_pixel: click_pixel,
                });
                Ok(true)
            }
            Some(SpatialDimensionSelection::ConnectedLines { first, second }) => {
                let Some(l1) = spatial.line(first) else {
                    return Ok(false);
                };
                let Some(l2) = spatial.line(second) else {
                    return Ok(false);
                };
                let Some((v_id, p1_id, p2_id)) = connected_lines_shared_vertex(*l1, *l2) else {
                    return Ok(false);
                };
                let (Some(v), Some(p1), Some(p2)) = (
                    spatial.point(v_id),
                    spatial.point(p1_id),
                    spatial.point(p2_id),
                ) else {
                    return Ok(false);
                };
                let angle_deg = included_angle_deg(v.position, p1.position, p2.position)?;
                let text_pos = intersect_ray_with_plane(ray, v.position, [0.0, 0.0, 1.0]);
                let name = spatial.next_dimension_name();
                st.dimension.editor = Some(SpatialDimensionEditorDraft {
                    existing_id: None,
                    name,
                    kind: SpatialSketchDimensionKind::Angle {
                        first_line: first,
                        second_line: second,
                    },
                    driven: st.dimension.driven_mode,
                    generated_value: angle_deg,
                    value_text: format!("{angle_deg:.2} deg"),
                    text_position: text_pos,
                    screen_pixel: click_pixel,
                });
                Ok(true)
            }
            Some(SpatialDimensionSelection::Arc(arc_id)) => {
                let Some(arc) = spatial.arc(arc_id) else {
                    return Ok(false);
                };
                let Some((center, _, _)) = spatial.arc_points(arc) else {
                    return Ok(false);
                };
                let text_pos = intersect_ray_with_plane(ray, center, [0.0, 0.0, 1.0]);
                let radius_mm = arc.radius * 10.0;
                let name = spatial.next_dimension_name();
                st.dimension.editor = Some(SpatialDimensionEditorDraft {
                    existing_id: None,
                    name,
                    kind: SpatialSketchDimensionKind::Radius { arc: arc_id },
                    driven: st.dimension.driven_mode,
                    generated_value: radius_mm,
                    value_text: format!("{radius_mm:.6} mm"),
                    text_position: text_pos,
                    screen_pixel: click_pixel,
                });
                Ok(true)
            }
        }
    }

    pub(super) fn commit_spatial_dimension(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        draft: &SpatialDimensionEditorDraft,
        value: f64,
    ) -> Result<SketchEntityId, String> {
        let dim_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Dimension", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut arcs = current.arcs().to_vec();
                let mut dimensions = current.dimensions().to_vec();
                if !draft.driven {
                    apply_driving_dimension_geometry(
                        &current,
                        &mut points,
                        &mut arcs,
                        draft.kind,
                        value,
                    )?;
                }
                let id = if let Some(existing_id) = draft.existing_id {
                    if let Some(slot) = dimensions.iter_mut().find(|d| d.id == existing_id) {
                        slot.value = value;
                    }
                    existing_id
                } else {
                    let id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    dimensions.push(SpatialSketchDimension {
                        id,
                        name: draft.name.clone(),
                        kind: draft.kind,
                        value,
                        driven: draft.driven,
                        text_position: draft.text_position,
                    });
                    id
                };
                let updated = current.with_points_arcs_and_dimensions(points, arcs, dimensions)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(dim_id)
    }
}

fn apply_driving_dimension_geometry(
    current: &SpatialSketch,
    points: &mut [oblikovati_model::spatial_sketch::SpatialSketchPoint],
    arcs: &mut [oblikovati_model::spatial_sketch::SpatialSketchArc],
    kind: SpatialSketchDimensionKind,
    value: f64,
) -> Result<(), String> {
    match kind {
        SpatialSketchDimensionKind::Length { line } => {
            let line_obj = current
                .line(line)
                .ok_or_else(|| format!("3D dimension: line {line:?} not found"))?;
            let [p0, p1] = line_obj.endpoints;
            let (a, b) = current
                .line_endpoints(line_obj)
                .ok_or_else(|| format!("3D dimension: line {line:?} missing endpoints"))?;
            let p0_shared = current
                .lines()
                .iter()
                .any(|other| other.id != line && other.endpoints.contains(&p0));
            let p1_shared = current
                .lines()
                .iter()
                .any(|other| other.id != line && other.endpoints.contains(&p1));
            let anchor_end = p1_shared && !p0_shared;
            let (new_a, new_b) = resize_segment_to_length(a, b, value * 0.1, anchor_end)?;
            if let Some(slot) = points.iter_mut().find(|p| p.id == p0) {
                slot.position = new_a;
            }
            if let Some(slot) = points.iter_mut().find(|p| p.id == p1) {
                slot.position = new_b;
            }
        }
        SpatialSketchDimensionKind::Angle {
            first_line,
            second_line,
        } => {
            let l1 = current
                .line(first_line)
                .ok_or_else(|| format!("3D dimension: line {first_line:?} not found"))?;
            let l2 = current
                .line(second_line)
                .ok_or_else(|| format!("3D dimension: line {second_line:?} not found"))?;
            let (v_id, p1_id, p2_id) = connected_lines_shared_vertex(*l1, *l2)
                .ok_or("3D dimension: segments are not connected")?;
            let v = current
                .point(v_id)
                .ok_or("3D dimension: missing shared vertex")?
                .position;
            let p1 = current
                .point(p1_id)
                .ok_or("3D dimension: missing first segment endpoint")?
                .position;
            let p2 = current
                .point(p2_id)
                .ok_or("3D dimension: missing second segment endpoint")?
                .position;
            let new_p2 = rotate_connected_endpoint_to_angle(v, p1, p2, value)?;
            if let Some(slot) = points.iter_mut().find(|p| p.id == p2_id) {
                slot.position = new_p2;
            }
        }
        SpatialSketchDimensionKind::Radius { arc } => {
            let arc_obj = *current
                .arc(arc)
                .ok_or_else(|| format!("3D dimension: arc {arc:?} not found"))?;
            let (center, start, _) = current
                .arc_points(&arc_obj)
                .ok_or_else(|| format!("3D dimension: arc {arc:?} missing points"))?;
            let (updated_arc, new_start, new_end) =
                resize_arc_to_radius(arc_obj, center, start, value * 0.1)?;
            if let Some(slot) = arcs.iter_mut().find(|a| a.id == arc) {
                *slot = updated_arc;
            }
            if let Some(slot) = points.iter_mut().find(|p| p.id == arc_obj.start) {
                slot.position = new_start;
            }
            if let Some(slot) = points.iter_mut().find(|p| p.id == arc_obj.end) {
                slot.position = new_end;
            }
        }
    }
    Ok(())
}

pub(in crate::owner) fn append_dimension_overlays(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
) {
    for dim in sketch.dimensions() {
        let sel = state.dimension.selected_dimension == Some((sketch.id(), dim.id));
        let color = if sel { DIM_SELECTED_BLUE } else { DIM_GREEN };
        let width = if sel { 2.4 } else { 1.6 };
        if let Some((dim_line, ext_a, ext_b)) =
            super::super::planar_pick::length_dimension_segments(sketch, dim)
        {
            for endpoints in [dim_line, ext_a, ext_b] {
                let item = ViewportDatumAxis {
                    endpoints,
                    color: color.clone(),
                    width,
                    selected: sel,
                };
                if item.validate().is_ok() {
                    axes.push(item);
                }
            }
            continue;
        }
        let anchor = match dim.kind {
            SpatialSketchDimensionKind::Length { line } => sketch
                .line(line)
                .and_then(|l| sketch.line_endpoints(l))
                .map(|(a, b)| {
                    [
                        (a[0] + b[0]) * 0.5,
                        (a[1] + b[1]) * 0.5,
                        (a[2] + b[2]) * 0.5,
                    ]
                }),
            SpatialSketchDimensionKind::Angle {
                first_line,
                second_line,
            } => sketch
                .line(first_line)
                .zip(sketch.line(second_line))
                .and_then(|(l1, l2)| connected_lines_shared_vertex(*l1, *l2))
                .and_then(|(v_id, _, _)| sketch.point(v_id).map(|p| p.position)),
            SpatialSketchDimensionKind::Radius { arc } => sketch
                .arc(arc)
                .and_then(|a| sketch.arc_points(a))
                .map(|(c, _, _)| c),
        };
        if let Some(from) = anchor {
            axes.push(ViewportDatumAxis {
                endpoints: [from, dim.text_position],
                color,
                width,
                selected: sel,
            });
        }
    }
}
