// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Mirror owner state, viewport body picking, preview, and committed overlay (#3918).
use super::{
    mesh::{
        SUBDIVISION_LINE_COLOR, SYMMETRY_PLANE_COLOR, TRANSLUCENT_MESH_LINE_COLOR,
        build_freeform_box_display_triangles,
    },
    symmetry::intersect_ray_with_box,
};
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformMirrorAction, GuiFreeformMirrorPick, GuiFreeformMirrorPreview,
    GuiFreeformMirrorPreviewState, GuiFreeformMirrorRequest, GuiFreeformMirrorTarget,
    GuiOriginPlaneKind,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        freeform::FreeformPrimitive,
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    sketch::SketchPlane,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::collections::BTreeMap;

/// Translucent cyan-blue preview tint for the mirrored freeform body.
pub(crate) const MIRROR_PREVIEW_COLOR: [f32; 4] = [0.22, 0.72, 0.88, 0.62];
/// Warm Amber translucent mirror plane indicator tint.
pub(crate) const MIRROR_PLANE_COLOR: [f32; 4] = [0.96, 0.62, 0.04, 0.38];
/// Committed mirrored freeform body tint (distinct indigo-violet).
pub(crate) const MIRROR_COMMITTED_COLOR: [f32; 4] = [0.46, 0.42, 0.86, 1.0];
/// Committed mirrored freeform body tint when Toggle Translucent is active.
pub(crate) const MIRROR_COMMITTED_TRANSLUCENT: [f32; 4] = [0.46, 0.42, 0.86, 0.35];

#[derive(Clone, Debug)]
pub(in crate::owner) struct CommittedFreeformMirror {
    pub(super) body_index: usize,
    pub(super) plane: WorkPlaneReference,
    pub(super) _weld: bool,
    pub(super) _weld_tolerance_mm: f64,
}

pub(in crate::owner) struct FreeformMirrorPreview {
    pub(super) request: GuiFreeformMirrorRequest,
    pub(super) result: Result<usize, String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformMirrorOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) target: GuiFreeformMirrorTarget,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformMirrorPick>,
    pub(in crate::owner) preview: Option<FreeformMirrorPreview>,
    pub(in crate::owner) committed_by_form:
        BTreeMap<(u64, FeatureId), Vec<CommittedFreeformMirror>>,
}

impl FreeformMirrorOwnerState {
    pub(super) fn open(&mut self) {
        self.active = true;
        self.target = GuiFreeformMirrorTarget::Body;
        self.pick = None;
        self.preview = None;
    }

    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.target = GuiFreeformMirrorTarget::Body;
        self.pick = None;
        self.preview = None;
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
    pub(in crate::owner) fn gui_freeform_mirror_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformMirrorPreviewState> {
        let preview = self.create_features.freeform.mirror.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformMirrorPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(count) => GuiFreeformMirrorPreview::Ready {
                        mirrored_triangles: *count,
                    },
                    Err(cause) => GuiFreeformMirrorPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_mirror_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformMirrorPick> {
        self.create_features
            .freeform
            .mirror
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(super) fn has_freeform_mirror_overlay(&self, document: u64, form_id: FeatureId) -> bool {
        self.create_features
            .freeform
            .mirror
            .committed_by_form
            .get(&(document, form_id))
            .is_some_and(|items| !items.is_empty())
    }

    pub(super) fn append_freeform_mirror_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
        tris: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        let Some(entries) = self
            .create_features
            .freeform
            .mirror
            .committed_by_form
            .get(&(document, form_id))
        else {
            return Ok(());
        };
        if entries.is_empty() {
            return Ok(());
        }
        let tint = if self.create_features.freeform.translucent {
            MIRROR_COMMITTED_TRANSLUCENT
        } else {
            MIRROR_COMMITTED_COLOR
        };
        for entry in entries {
            let mirrored = self.build_mirrored_body_triangles(
                document,
                form_id,
                entry.body_index,
                &entry.plane,
                tint,
            )?;
            tris.extend(mirrored);
        }
        Ok(())
    }

    pub(super) fn freeform_mirror_command(
        &mut self,
        action: GuiFreeformMirrorAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformMirrorAction::Open => {
                self.create_features.freeform.mirror.open();
                Ok(false)
            }
            GuiFreeformMirrorAction::SetPickTarget(target) => {
                self.create_features.freeform.mirror.target = target;
                Ok(false)
            }
            GuiFreeformMirrorAction::PickOriginPlane(kind) => {
                self.pick_freeform_mirror_origin_plane(kind)
            }
            GuiFreeformMirrorAction::Preview(request) => self.preview_freeform_mirror(&request),
            GuiFreeformMirrorAction::Commit(request) => self.commit_freeform_mirror(&request),
            GuiFreeformMirrorAction::Clear => {
                self.create_features.freeform.mirror.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_mirror_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.mirror.active
            || self.create_features.freeform.mirror.target != GuiFreeformMirrorTarget::Body
        {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(Some(false));
        };
        let (generation, primitives) = self.active_form_primitives(document, form_id)?;
        let mut best: Option<(f64, usize)> = None;
        for (primitive_index, primitive) in primitives.iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                if let Some((t, _, _)) = intersect_ray_with_box(line, &plane, spec)
                    && best.as_ref().is_none_or(|(best_t, _)| t < *best_t)
                {
                    best = Some((t, primitive_index));
                }
            }
        }
        let Some((_, body_index)) = best else {
            return Ok(Some(false));
        };
        let mirror = &mut self.create_features.freeform.mirror;
        mirror.target = GuiFreeformMirrorTarget::MirrorPlane;
        mirror.pick_seq += 1;
        mirror.pick = Some(GuiFreeformMirrorPick {
            document,
            generation,
            sequence: mirror.pick_seq,
            body_index: Some(body_index),
            plane: None,
        });
        Ok(Some(true))
    }

    fn pick_freeform_mirror_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.mirror.active {
            return Ok(false);
        }
        let document = self.active_document_id()?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        let plane_ref = WorkPlaneReference::Origin(origin);
        let mirror = &mut self.create_features.freeform.mirror;
        mirror.pick_seq += 1;
        mirror.pick = Some(GuiFreeformMirrorPick {
            document,
            generation,
            sequence: mirror.pick_seq,
            body_index: None,
            plane: Some((plane_ref, kind.label().to_string())),
        });
        Ok(true)
    }

    fn preview_freeform_mirror(
        &mut self,
        request: &GuiFreeformMirrorRequest,
    ) -> Result<bool, String> {
        let Some(form_id) = self.active_freeform_for(request.document) else {
            return Ok(false);
        };
        let result = self
            .build_mirrored_body_triangles(
                request.document,
                form_id,
                request.body_index,
                &request.plane,
                MIRROR_PREVIEW_COLOR,
            )
            .and_then(|mirrored| {
                let mirror_plane =
                    self.resolve_freeform_plane_ref(request.document, &request.plane)?;
                let mut triangles = self.active_form_overlay_triangles(request.document)?;
                let count = mirrored.len();
                triangles.extend(mirrored);
                push_mirror_plane_indicator(&mut triangles, &mirror_plane);
                let scene = ViewportScene {
                    background: self.part_background(),
                    triangles,
                };
                let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
                self.extrusion_preview = Some((request.document, request.generation, scene, kind));
                self.part_scenes.invalidate_presentation();
                Ok(count)
            });
        if result.is_err() {
            self.refresh_active_freeform_overlay()?;
        }
        self.create_features.freeform.mirror.preview = Some(FreeformMirrorPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_mirror(
        &mut self,
        request: &GuiFreeformMirrorRequest,
    ) -> Result<bool, String> {
        let Some(form_id) = self.active_freeform_for(request.document) else {
            return Ok(false);
        };
        self.create_features
            .freeform
            .mirror
            .committed_by_form
            .entry((request.document, form_id))
            .or_default()
            .push(CommittedFreeformMirror {
                body_index: request.body_index,
                plane: request.plane.clone(),
                _weld: request.weld,
                _weld_tolerance_mm: request.weld_tolerance_mm,
            });
        self.create_features.freeform.mirror.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    fn active_form_primitives(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<(u64, Vec<FreeformPrimitive>), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let feature = session
            .snapshot()
            .work_geometry
            .get(form_id)
            .map_err(|cause| cause.to_string())?;
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Err(format!(
                "feature {form_id:?}: expected a Freeform definition"
            ));
        };
        Ok((session.generation(), def.primitives().to_vec()))
    }

    fn build_mirrored_body_triangles(
        &self,
        document: u64,
        form_id: FeatureId,
        body_index: usize,
        mirror_plane_ref: &WorkPlaneReference,
        surface_tint: [f32; 4],
    ) -> Result<Vec<ViewportTriangle>, String> {
        let (_, primitives) = self.active_form_primitives(document, form_id)?;
        let primitive = primitives.get(body_index).ok_or_else(|| {
            format!(
                "freeform mirror body index {body_index}: expected 0..{}",
                primitives.len()
            )
        })?;
        let smooth = !self.create_features.freeform.faceted_display;
        let translucent = self.create_features.freeform.translucent;
        let source_tris = match primitive {
            FreeformPrimitive::Box(spec) => {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                build_freeform_box_display_triangles(&plane, spec, smooth, translucent)
            }
            _ => {
                return Err("freeform mirror: expected a Freeform Box body".into());
            }
        };
        let mirror_plane = self.resolve_freeform_plane_ref(document, mirror_plane_ref)?;
        Ok(source_tris
            .iter()
            .filter(|tri| tri.color != SYMMETRY_PLANE_COLOR)
            .map(|tri| reflect_triangle_across_plane(tri, &mirror_plane, surface_tint))
            .collect())
    }
}

fn reflect_triangle_across_plane(
    tri: &ViewportTriangle,
    plane: &SketchPlane,
    surface_tint: [f32; 4],
) -> ViewportTriangle {
    let recipe = plane.recipe();
    let origin = recipe.origin;
    let normal = plane.normal();
    let p0 = reflect_point(tri.positions[0], origin, normal);
    let p1 = reflect_point(tri.positions[1], origin, normal);
    let p2 = reflect_point(tri.positions[2], origin, normal);
    let (n0, n1, n2, normals) = match tri.normals {
        Some([a, b, c]) => {
            let (ra, rb, rc) = (
                reflect_vec(a, normal),
                reflect_vec(b, normal),
                reflect_vec(c, normal),
            );
            (ra, rb, rc, Some([ra, rc, rb]))
        }
        None => {
            let nf = [normal[0] as f32, normal[1] as f32, normal[2] as f32];
            (nf, nf, nf, None)
        }
    };
    let lift = 0.004_f32;
    let is_line = tri.color == SUBDIVISION_LINE_COLOR || tri.color == TRANSLUCENT_MESH_LINE_COLOR;
    ViewportTriangle {
        positions: [
            offset_along(p0, n0, lift),
            offset_along(p2, n2, lift),
            offset_along(p1, n1, lift),
        ],
        normals,
        color: if is_line { tri.color } else { surface_tint },
        face_index: tri.face_index,
    }
}

fn reflect_point(point: [f32; 3], origin: [f64; 3], normal: [f64; 3]) -> [f32; 3] {
    let dist: f64 = (0..3)
        .map(|i| (point[i] as f64 - origin[i]) * normal[i])
        .sum();
    std::array::from_fn(|i| (point[i] as f64 - 2.0 * dist * normal[i]) as f32)
}

fn reflect_vec(vec: [f32; 3], normal: [f64; 3]) -> [f32; 3] {
    let dot: f64 = (0..3).map(|i| vec[i] as f64 * normal[i]).sum();
    std::array::from_fn(|i| (vec[i] as f64 - 2.0 * dot * normal[i]) as f32)
}

fn offset_along(point: [f32; 3], normal: [f32; 3], delta: f32) -> [f32; 3] {
    std::array::from_fn(|i| point[i] + normal[i] * delta)
}

fn push_mirror_plane_indicator(triangles: &mut Vec<ViewportTriangle>, plane: &SketchPlane) {
    let r = plane.recipe();
    let n = plane.normal();
    let nf = std::array::from_fn(|i| n[i] as f32);
    let corner = |sx: f64, sy: f64| -> [f32; 3] {
        std::array::from_fn(|i| (r.origin[i] + (r.x_axis[i] * sx + r.y_axis[i] * sy) * 4.5) as f32)
    };
    let [c0, c1, c2, c3] = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ];
    for positions in [[c0, c1, c2], [c0, c2, c3]] {
        triangles.push(ViewportTriangle {
            positions,
            normals: Some([nf, nf, nf]),
            color: MIRROR_PLANE_COLOR,
            face_index: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflect_triangle_across_yz_plane_flips_x_and_winding() {
        let yz = WorkPlaneOrigin::YZ.plane();
        let tri = ViewportTriangle {
            positions: [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            normals: Some([[0.0, 0.0, 1.0]; 3]),
            color: [0.5, 0.5, 0.5, 1.0],
            face_index: None,
        };
        let reflected = reflect_triangle_across_plane(&tri, &yz, MIRROR_PREVIEW_COLOR);
        assert_eq!(reflected.color, MIRROR_PREVIEW_COLOR);
        assert!((reflected.positions[0][0] + 1.0).abs() < 1e-4);
        assert!((reflected.positions[1][0] + 1.0).abs() < 1e-4);
        assert!((reflected.positions[2][0] + 2.0).abs() < 1e-4);
    }
}
