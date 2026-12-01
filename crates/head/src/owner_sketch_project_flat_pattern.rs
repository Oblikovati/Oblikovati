// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch Project Flat Pattern tool and planar face unfolding.
use super::super::super::*;
use super::SketchProjectGeometryState;
use crate::{HeadWindow, part_scene::DISPLAY_MESH, sketch_tool::SketchToolState};
use oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART;
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::GuiSketchProjectGeometryMode;
use oblikovati_model::{
    feature::{FeatureId, work_plane::WorkPlaneFaceReference},
    sketch::SketchPlane,
};

pub(super) const PROJECT_FLAT_PATTERN_PROMPT: &str = "Select face to project";

type Segment3D = [[f64; 3]; 2];
type FaceGeometry = (Vec<Segment3D>, Option<[f64; 3]>);

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn start_sketch_project_flat_pattern(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_project_transaction_clear(edit.document)?;
        let info = self
            .files
            .document_info(edit.document)
            .map_err(|cause| cause.to_string())?;
        if info.sub_type != SUB_TYPE_SHEET_METAL_PART.0 {
            self.sketch_memory.projection_flyout_open = false;
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.projection_flyout_open = false;
        self.sketch_tool = Some(SketchToolState::ProjectGeometry(Box::new(
            SketchProjectGeometryState {
                edit,
                generation,
                mode: GuiSketchProjectGeometryMode::ProjectFlatPattern,
                replace_target: None,
                project_to_3d: Default::default(),
            },
        )));
        self.placement_notice(PROJECT_FLAT_PATTERN_PROMPT.into());
        Ok(true)
    }

    pub(super) fn project_flat_pattern_at_pixel(
        &mut self,
        tool: &mut SketchProjectGeometryState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Ok(ray) = window.view_line(pixel) else {
            return Ok(false);
        };
        let edit = tool.edit;
        let Some((feature, face_key)) =
            self.part_scenes
                .face_on_line(&self.files, edit.document, ray)?
        else {
            return Ok(false);
        };
        let (segments_3d, base_ref) =
            self.flat_pattern_face_geometry(edit.document, feature, &face_key)?;
        if segments_3d.is_empty() {
            return Ok(false);
        }
        let face_ref = WorkPlaneFaceReference::new(face_key.clone())?;
        let face_plane =
            self.part_scenes
                .resolve_planar_face(&mut self.files, edit.document, &face_ref)?;
        let segments_2d = unfold_face_segments(&segments_3d, face_plane, edit.plane, base_ref)?;
        if segments_2d.is_empty() {
            return Ok(false);
        }
        let created = self
            .files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Project Flat Pattern", |snapshot, ids| {
                snapshot.project_flat_pattern_segments_into_sketch(
                    feature,
                    face_key.clone(),
                    &segments_2d,
                    edit.sketch,
                    ids,
                )
            })
            .map_err(|cause| cause.to_string())?;
        if !created.is_empty() {
            tool.generation = self.capture_sketch_tool_context()?.1;
            self.placement_notice(PROJECT_FLAT_PATTERN_PROMPT.into());
            return Ok(true);
        }
        Ok(false)
    }

    fn flat_pattern_face_geometry(
        &self,
        document: u64,
        feature: FeatureId,
        face_key: &[u8],
    ) -> Result<FaceGeometry, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let current = self.part_scenes.current(session)?;
        let segments = current.inspect_body_reference(feature, face_key, |body| {
            body.face_outlines(session.history(), guid, Some(face_key), DISPLAY_MESH)
        })?;
        let mut ref_sum = [0.0; 3];
        let mut ref_count = 0usize;
        for (other_feature, body) in current.ordered_body_outputs() {
            if other_feature == feature || body.is_surface() {
                continue;
            }
            if let Ok(other_outline) =
                body.face_outlines(session.history(), guid, None, DISPLAY_MESH)
            {
                for [a, b] in other_outline {
                    for p in [a, b] {
                        ref_sum[0] += p[0];
                        ref_sum[1] += p[1];
                        ref_sum[2] += p[2];
                        ref_count += 1;
                    }
                }
            }
        }
        let base_ref = (ref_count > 0).then(|| {
            let n = ref_count as f64;
            [ref_sum[0] / n, ref_sum[1] / n, ref_sum[2] / n]
        });
        Ok((segments, base_ref))
    }
}

fn unfold_face_segments(
    segments_3d: &[[[f64; 3]; 2]],
    face_plane: SketchPlane,
    sketch_plane: SketchPlane,
    base_ref: Option<[f64; 3]>,
) -> Result<Vec<[[f64; 2]; 2]>, String> {
    let f_recipe = face_plane.recipe();
    let s_recipe = sketch_plane.recipe();
    let f_normal = normalize(cross(f_recipe.x_axis, f_recipe.y_axis))
        .ok_or_else(|| "project flat pattern: degenerate face normal".to_string())?;
    let s_normal = normalize(cross(s_recipe.x_axis, s_recipe.y_axis))
        .ok_or_else(|| "project flat pattern: degenerate sketch normal".to_string())?;
    let cos_angle = dot(f_normal, s_normal);
    if cos_angle.abs() >= 0.99 {
        let mut out = Vec::with_capacity(segments_3d.len());
        for &[a, b] in segments_3d {
            let pa = sketch_plane
                .to_sketch(a)
                .map_err(|cause| cause.to_string())?;
            let pb = sketch_plane
                .to_sketch(b)
                .map_err(|cause| cause.to_string())?;
            out.push([pa, pb]);
        }
        return Ok(out);
    }
    let hinge_dir = normalize(cross(f_normal, s_normal))
        .ok_or_else(|| "project flat pattern: degenerate hinge direction".to_string())?;
    let d_s = dot(s_normal, s_recipe.origin);
    let d_f = dot(f_normal, f_recipe.origin);
    let denom = 1.0 - cos_angle * cos_angle;
    if denom.abs() <= 1e-12 {
        return Err("project flat pattern: singular plane intersection".into());
    }
    let a_coeff = (d_s - cos_angle * d_f) / denom;
    let b_coeff = (d_f - cos_angle * d_s) / denom;
    let h0 = add(scale(s_normal, a_coeff), scale(f_normal, b_coeff));
    let face_centroid = centroid(segments_3d);
    let mut f_perp = normalize(cross(hinge_dir, f_normal))
        .ok_or_else(|| "project flat pattern: degenerate flange axis".to_string())?;
    if dot(sub(face_centroid, h0), f_perp) < 0.0 {
        f_perp = scale(f_perp, -1.0);
    }
    let mut s_perp = normalize(cross(s_normal, hinge_dir))
        .ok_or_else(|| "project flat pattern: degenerate unfold axis".to_string())?;
    if let Some(ref_pt) = base_ref {
        let h0_near = add(h0, scale(hinge_dir, dot(sub(face_centroid, h0), hinge_dir)));
        if dot(sub(h0_near, ref_pt), s_perp) < 0.0 {
            s_perp = scale(s_perp, -1.0);
        }
    }
    let map_pt = |pt: [f64; 3]| -> Result<[f64; 2], String> {
        let rel = sub(pt, h0);
        let along = dot(rel, hinge_dir);
        let dist = dot(rel, f_perp);
        let unfolded = add(add(h0, scale(hinge_dir, along)), scale(s_perp, dist));
        sketch_plane
            .to_sketch(unfolded)
            .map_err(|cause| cause.to_string())
    };
    let mut out = Vec::with_capacity(segments_3d.len());
    for &[a, b] in segments_3d {
        out.push([map_pt(a)?, map_pt(b)?]);
    }
    Ok(out)
}

fn centroid(segments: &[[[f64; 3]; 2]]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    let mut count = 0usize;
    for &[a, b] in segments {
        for p in [a, b] {
            sum[0] += p[0];
            sum[1] += p[1];
            sum[2] += p[2];
            count += 1;
        }
    }
    if count == 0 {
        return [0.0; 3];
    }
    let n = count as f64;
    [sum[0] / n, sum[1] / n, sum[2] / n]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot(v, v).sqrt();
    (len.is_finite() && len > 1e-12).then(|| scale(v, 1.0 / len))
}
