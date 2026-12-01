// SPDX-License-Identifier: GPL-2.0-only
//! Picking, scene clipping, translucent plane overlays, and rotate guides for Section View (#4207).
use super::{cross3, plane_spec_from_sketch_plane, to_model_mode};
use crate::owner::*;
use oblikovati_gui::{GuiSectionManipulationMode, GuiSectionStage};
use oblikovati_model::{
    feature::FeatureId,
    part_design_view::{SectionPlaneSpec, SectionViewMode},
    theme::Rgba,
};
use oblikovati_viewport::{SectionClipMode, SectionClipPlane, ViewportDatumPlane};

const SECTION_PLANE_FILL: Rgba = Rgba {
    r: 0.25,
    g: 0.62,
    b: 0.96,
    a: 0.18,
};
const SECTION_PLANE_BORDER: Rgba = Rgba {
    r: 0.30,
    g: 0.72,
    b: 1.0,
    a: 0.95,
};

fn to_clip_mode(mode: SectionViewMode) -> SectionClipMode {
    match mode {
        SectionViewMode::Half => SectionClipMode::Half,
        SectionViewMode::Quarter => SectionClipMode::Quarter,
        SectionViewMode::ThreeQuarter => SectionClipMode::ThreeQuarter,
    }
}

fn to_clip_plane(spec: SectionPlaneSpec) -> SectionClipPlane {
    SectionClipPlane {
        origin: spec.origin,
        normal: spec.normal,
        u_axis: spec.u_axis,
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
    pub(super) fn orient_section_plane_to_body(
        &self,
        document: u64,
        mut spec: SectionPlaneSpec,
    ) -> SectionPlaneSpec {
        if let Some([lo, hi]) = self.section_body_bounds(document) {
            let corners = [lo, hi];
            let max_d = corners
                .iter()
                .map(|p| {
                    (p[0] - spec.origin[0]) * spec.normal[0]
                        + (p[1] - spec.origin[1]) * spec.normal[1]
                        + (p[2] - spec.origin[2]) * spec.normal[2]
                })
                .fold(f64::NEG_INFINITY, f64::max);
            let min_d = corners
                .iter()
                .map(|p| {
                    (p[0] - spec.origin[0]) * spec.normal[0]
                        + (p[1] - spec.origin[1]) * spec.normal[1]
                        + (p[2] - spec.origin[2]) * spec.normal[2]
                })
                .fold(f64::INFINITY, f64::min);
            if min_d >= -1e-4 && max_d > 1e-3 {
                spec = spec.flipped();
            }
        }
        spec
    }

    pub(super) fn resolve_section_work_plane(
        &self,
        document: u64,
        plane_id: FeatureId,
    ) -> Result<SectionPlaneSpec, String> {
        use oblikovati_model::feature::work_plane::WorkPlaneResolver;
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let frame = self
            .part_scenes
            .current(session)?
            .datum_evaluation()
            .plane(plane_id)
            .map_err(|cause| cause.to_string())?;
        plane_spec_from_sketch_plane(frame)
    }

    pub(in crate::owner) fn pick_section_view_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        let awaiting = self
            .create_features
            .section_view
            .session
            .as_ref()
            .is_some_and(|s| {
                s.document == document
                    && matches!(
                        s.stage,
                        GuiSectionStage::PickPlane1 | GuiSectionStage::PickPlane2
                    )
            });
        if !awaiting {
            return Ok(None);
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::WorkPlane,
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let mut candidates =
            self.part_scenes
                .part_candidates(&self.files, document, ray, &allowed)?;
        self.append_visible_plane_hits(document, ray, &mut candidates)?;
        for target in candidates.into_sorted_targets() {
            match target {
                crate::part_scene::pick_candidates::PickTarget::WorkPlane(id) => {
                    let workspace = self.files.workspace();
                    let session = workspace
                        .session(document)
                        .map_err(|cause| cause.to_string())?;
                    let evaluated = self.part_scenes.current(session)?.datum_evaluation();
                    if let Some((_, frame)) = evaluated.planes().find(|(pid, _)| *pid == id) {
                        let spec = plane_spec_from_sketch_plane(frame)?;
                        return self
                            .apply_picked_section_plane(document, spec, None)
                            .map(Some);
                    }
                }
                crate::part_scene::pick_candidates::PickTarget::Face(feature, key) => {
                    if let Some(spec) = self.resolve_section_face_plane(document, &key)? {
                        return self
                            .apply_picked_section_plane(document, spec, Some((feature, key)))
                            .map(Some);
                    }
                }
                _ => {}
            }
        }
        Ok(Some(false))
    }

    fn resolve_section_face_plane(
        &self,
        document: u64,
        face_key: &[u8],
    ) -> Result<Option<SectionPlaneSpec>, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        for (_, body) in self.part_scenes.current(session)?.ordered_body_outputs() {
            if let Ok(plane) = body.face_plane(session.history(), guid, face_key) {
                return plane_spec_from_sketch_plane(plane).map(Some);
            }
        }
        Ok(None)
    }

    pub(in crate::owner) fn active_section_for_scene(
        &self,
        document: u64,
    ) -> Option<(SectionClipMode, Vec<SectionClipPlane>)> {
        if let Some(session) = self
            .create_features
            .section_view
            .session
            .as_ref()
            .filter(|s| s.document == document && !s.planes.is_empty())
        {
            let mode = if session.planes.len() < 2 {
                SectionClipMode::Half
            } else {
                to_clip_mode(to_model_mode(session.mode))
            };
            let planes = session
                .planes
                .iter()
                .map(|p| to_clip_plane(p.evaluated()))
                .collect();
            return Some((mode, planes));
        }
        if self
            .create_features
            .view_visibility
            .slice_graphics_active(document)
            && let Some(edit) = self
                .active_sketch_edit()
                .filter(|edit| edit.document == document)
        {
            return Some((
                SectionClipMode::Half,
                vec![SectionClipPlane {
                    origin: edit.plane.recipe().origin,
                    normal: edit.plane.normal(),
                    u_axis: edit.plane.recipe().x_axis,
                }],
            ));
        }
        let stored = self.active_part_section(document)?;
        let planes = stored.planes.into_iter().map(to_clip_plane).collect();
        Some((to_clip_mode(stored.mode), planes))
    }

    pub(in crate::owner) fn section_selected_faces(
        &self,
        document: u64,
    ) -> Vec<(FeatureId, Vec<u8>)> {
        self.create_features
            .section_view
            .session
            .as_ref()
            .filter(|s| s.document == document)
            .map(|s| {
                s.planes
                    .iter()
                    .filter_map(|p| p.selected_face.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(in crate::owner) fn section_plane_overlays(
        &self,
        document: u64,
        bounds: Option<[[f64; 3]; 2]>,
    ) -> Vec<ViewportDatumPlane> {
        let Some(session) = self
            .create_features
            .section_view
            .session
            .as_ref()
            .filter(|s| s.document == document && !s.planes.is_empty())
        else {
            return Vec::new();
        };
        let half = bounds.map_or(3.0, |[lo, hi]| {
            let span = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
            (span[0].max(span[1]).max(span[2]) * 0.75).max(1.5)
        });
        session
            .planes
            .iter()
            .filter_map(|editable| {
                let spec = editable.evaluated();
                let u = spec.u_axis;
                let v = cross3(spec.normal, u);
                let o = spec.origin;
                let corner = |su: f64, sv: f64| {
                    [
                        o[0] + u[0] * su * half + v[0] * sv * half,
                        o[1] + u[1] * su * half + v[1] * sv * half,
                        o[2] + u[2] * su * half + v[2] * sv * half,
                    ]
                };
                let plane = ViewportDatumPlane {
                    corners: [
                        corner(-1.0, -1.0),
                        corner(1.0, -1.0),
                        corner(1.0, 1.0),
                        corner(-1.0, 1.0),
                    ],
                    fill: SECTION_PLANE_FILL,
                    border: SECTION_PLANE_BORDER,
                };
                plane.validate().ok().map(|()| plane)
            })
            .collect()
    }

    pub(super) fn section_body_bounds(&self, document: u64) -> Option<[[f64; 3]; 2]> {
        let workspace = self.files.workspace();
        let session = workspace.session(document).ok()?;
        let guid = workspace.identity(document).ok()?.internal_name;
        let evaluation = self.part_scenes.current(session).ok()?;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut any = false;
        for (_, body) in evaluation.ordered_body_outputs() {
            let Ok(vertices) = body.vertex_positions(session.history(), guid) else {
                continue;
            };
            for point in vertices {
                any = true;
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(point[axis]);
                    hi[axis] = hi[axis].max(point[axis]);
                }
            }
        }
        any.then_some([lo, hi])
    }

    pub(in crate::owner) fn active_section_guide_geometry(
        &self,
    ) -> Option<([f64; 3], Vec<[f64; 3]>)> {
        let session = self.create_features.section_view.session.as_ref()?;
        let editable = session.planes.get(session.active_plane)?;
        let spec = editable.evaluated();
        let mut ring = Vec::new();
        if session.manipulation == GuiSectionManipulationMode::Rotate {
            let radius = 2.0;
            let u = spec.u_axis;
            let v = cross3(spec.normal, u);
            let steps = 32usize;
            for i in 0..steps {
                let theta = std::f64::consts::TAU * (i as f64) / (steps as f64);
                let (s, c) = theta.sin_cos();
                ring.push([
                    spec.origin[0] + (u[0] * c + v[0] * s) * radius,
                    spec.origin[1] + (u[1] * c + v[1] * s) * radius,
                    spec.origin[2] + (u[2] * c + v[2] * s) * radius,
                ]);
            }
        }
        Some((spec.origin, ring))
    }
}
