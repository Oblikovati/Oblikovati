// SPDX-License-Identifier: GPL-2.0-only
//! Shared part-feature pick, datum, face-owner, and preview projection helpers for `DesktopOwner`.
use oblikovati_automation::PartUpdateAccess;
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlacement},
    feature::{
        FeatureId,
        work_geometry::{DatumLength, WorkGeometryEvaluation},
    },
    history::DocumentSnapshot,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

pub(in crate::owner) type FacePlaneFrame = (usize, [f64; 3], [f64; 3], [f64; 3], [f64; 3]);

impl_desktop_owner! {
    pub(in crate::owner) fn visible_sketches_for_document(
        &self,
        document: u64,
    ) -> Result<(u64, Vec<(DocumentSketchId, SketchPlacement)>), String> {
        let session = self.workspace_session(document)?;
        let list = session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .filter(|placed| placed.visible())
            .map(|placed| (placed.id(), placed.placement()))
            .collect();
        Ok((session.generation(), list))
    }

    pub(in crate::owner) fn resolve_sketch_datums_for_pick(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        placement: &SketchPlacement,
        base_datums: &WorkGeometryEvaluation,
    ) -> Result<WorkGeometryEvaluation, String> {
        let mut local_datums = base_datums.clone();
        let needs_face_lookup = {
            let session = self.workspace_session(document)?;
            session
                .snapshot()
                .require_converged_resolved_sketch_with_datums(sketch_id, &local_datums)
                .is_err()
        };
        if needs_face_lookup
            && let SketchPlacement::Face(face_ref) = placement
            && let Ok(current) =
                self.part_scenes
                    .current_part_datums_for_face(&mut self.files, document, face_ref)
            && let Ok(session) = self.files.workspace().session(document)
            && let Ok(datums) = current.current(session)
        {
            local_datums = datums.clone();
        }
        Ok(local_datums)
    }

    pub(in crate::owner) fn pick_visible_sketch_line_entity(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
        min_tol: f64,
    ) -> Result<Option<(DocumentSketchId, SketchEntityId)>, String> {
        let (_, visible_sketches) = self.visible_sketches_for_document(document)?;
        let base_datums = self
            .part_scenes
            .datum_evaluation(&mut self.files, document)?;
        let hit_tol = tolerance.unwrap_or(0.08).max(min_tol);
        let mut best: Option<(f64, DocumentSketchId, SketchEntityId)> = None;
        for (sketch_id, placement) in visible_sketches {
            let local_datums = self.resolve_sketch_datums_for_pick(
                document,
                sketch_id,
                &placement,
                &base_datums,
            )?;
            let session = self.workspace_session(document)?;
            let Ok(resolved) = session
                .snapshot()
                .require_converged_resolved_sketch_with_datums(sketch_id, &local_datums)
            else {
                continue;
            };
            for (line_id, start, end) in Self::non_construction_sketch_line_segments(
                resolved.plane,
                resolved.sketch.geometry(),
            ) {
                if let Some(frac) = crate::owner::owner_blend::owner_sweep::ray_segment_fraction(
                    ray,
                    [start, end],
                    hit_tol,
                ) {
                    let pt = [
                        start[0] + frac * (end[0] - start[0]),
                        start[1] + frac * (end[1] - start[1]),
                        start[2] + frac * (end[2] - start[2]),
                    ];
                    let depth = (pt[0] - ray[0][0]) * ray[1][0]
                        + (pt[1] - ray[0][1]) * ray[1][1]
                        + (pt[2] - ray[0][2]) * ray[1][2];
                    if best.as_ref().is_none_or(|(d, _, _)| depth < *d) {
                        best = Some((depth, sketch_id, line_id));
                    }
                }
            }
        }
        Ok(best.map(|(_, sketch, line)| (sketch, line)))
    }

    pub(in crate::owner) fn resolve_face_owner_body(
        &self,
        document: u64,
        face: &[u8],
        feature_label: &str,
    ) -> Result<(FeatureId, Vec<u8>), String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        for (feature, body) in evaluation.ordered_body_outputs() {
            let Ok(keys) = body.face_reference_keys(session.history(), guid) else {
                continue;
            };
            if keys.iter().any(|k| k.as_slice() == face) {
                return Ok((
                    feature,
                    body.body_reference_key(session.history(), guid)?.to_vec(),
                ));
            }
        }
        Err(format!("{feature_label}: expected a current body face"))
    }

    pub(in crate::owner) fn resolve_face_body_key(
        &self,
        document: u64,
        face: &[u8],
        missing_err: &str,
    ) -> Result<Vec<u8>, String> {
        self.resolve_face_owner_body(document, face, "")
            .map(|(_, body)| body)
            .map_err(|_| missing_err.to_string())
    }

    pub(in crate::owner) fn sketch_datums_for_document(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<WorkGeometryEvaluation, String> {
        let placement = self
            .workspace_snapshot(document)?
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?
            .placement();
        if let SketchPlacement::Face(face) = placement {
            let current = self.part_scenes.current_part_datums_for_face(
                &mut self.files,
                document,
                &face,
            )?;
            let session = self.workspace_session(document)?;
            return current
                .current(session)
                .cloned()
                .map_err(|cause| cause.to_string());
        }
        self.part_scenes.datum_evaluation(&mut self.files, document)
    }

    pub(in crate::owner) fn preview_edit_feature_projection<E: std::fmt::Display>(
        &self,
        document: u64,
        id: FeatureId,
        edit: impl FnOnce(
            &mut DocumentSnapshot,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        ) -> Result<(), E>,
    ) -> Result<
        Result<
            oblikovati_viewport::ViewportScene,
            crate::part_scene::FeatureEditPreviewError,
        >,
        String,
    > {
        let session = self.workspace_session(document)?;
        session
            .preview_projected(edit, |candidate, ()| {
                Ok(self
                    .part_scenes
                    .project_feature_edit(&self.files, document, candidate, id))
            })
            .map_err(|cause| cause.to_string())
    }

    fn pick_part_target(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
        kind: oblikovati_session::selection::SelectionKind,
    ) -> Result<Option<crate::part_scene::pick_candidates::PickTarget>, String> {
        Ok(self
            .pick_part_hit(document, ray, tolerance, [kind])?
            .map(|picked| picked.target))
    }

    pub(in crate::owner) fn pick_part_body_hex(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<String>, String> {
        match self.pick_part_target(
            document,
            ray,
            tolerance,
            oblikovati_session::selection::SelectionKind::Body,
        )? {
            Some(crate::part_scene::pick_candidates::PickTarget::Body(_, hex)) => Ok(Some(hex)),
            _ => Ok(None),
        }
    }

    pub(in crate::owner) fn apply_optional_preview_scene(
        &mut self,
        document: u64,
        generation: u64,
        preview_hidden: bool,
        kind: crate::owner::owner_extrusion_preview::PreviewKind,
        scene: oblikovati_viewport::ViewportScene,
    ) {
        if preview_hidden {
            self.clear_extrusion_preview();
        } else {
            self.extrusion_preview = Some((document, generation, scene, kind));
            self.part_scenes.invalidate_presentation();
        }
    }

    pub(in crate::owner) fn work_geometry_feature_label(
        &self,
        document: u64,
        feature: FeatureId,
        fallback_prefix: &str,
    ) -> Result<String, String> {
        let session = self.workspace_session(document)?;
        Ok(session
            .snapshot()
            .work_geometry
            .get(feature)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("{fallback_prefix}{}", feature.0)))
    }

    pub(in crate::owner) fn pick_part_face_with_owner(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<(FeatureId, Vec<u8>)>, String> {
        match self.pick_part_target(
            document,
            ray,
            tolerance,
            oblikovati_session::selection::SelectionKind::Face,
        )? {
            Some(crate::part_scene::pick_candidates::PickTarget::Face(feature, key)) => {
                Ok(Some((feature, key)))
            }
            _ => Ok(None),
        }
    }

    pub(in crate::owner) fn pick_part_face_hex(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<Vec<u8>>, String> {
        Ok(self
            .pick_part_face_with_owner(document, ray, tolerance)?
            .map(|(_, key)| key))
    }

    pub(in crate::owner) fn pick_face_plane_frame(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<FacePlaneFrame>, String> {
        let Some(key) = self.pick_part_face_hex(document, ray, Some(0.0))? else {
            return Ok(None);
        };
        let (session, guid) = self.workspace_session_and_guid(document)?;
        for (body_idx, (_, body)) in self
            .part_scenes
            .current(session)?
            .ordered_body_outputs()
            .enumerate()
        {
            if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
                let recipe = plane.recipe();
                let x = recipe.x_axis;
                let y = recipe.y_axis;
                let normal = [
                    x[1] * y[2] - x[2] * y[1],
                    x[2] * y[0] - x[0] * y[2],
                    x[0] * y[1] - x[1] * y[0],
                ];
                let face_index = key.iter().fold(body_idx, |acc, &b| {
                    acc.wrapping_mul(31).wrapping_add(usize::from(b))
                });
                return Ok(Some((face_index, recipe.origin, x, y, normal)));
            }
        }
        Ok(None)
    }

    pub(in crate::owner) fn non_construction_sketch_line_segments(
        plane: SketchPlane,
        geometry: &Sketch2D,
    ) -> Vec<(SketchEntityId, [f64; 3], [f64; 3])> {
        let mut out = Vec::new();
        for line in geometry.lines() {
            if !matches!(geometry.is_construction(line.id), Ok(false)) {
                continue;
            }
            let (Ok(p0), Ok(p1)) = (
                geometry.point(line.endpoints[0]),
                geometry.point(line.endpoints[1]),
            ) else {
                continue;
            };
            let (Ok(start), Ok(end)) = (plane.to_model(p0.position), plane.to_model(p1.position))
            else {
                continue;
            };
            out.push((line.id, start, end));
        }
        out
    }

    pub(in crate::owner) fn hole_preview_triangles_for_definition(
        &self,
        document: u64,
        body_key: &[u8],
        face_key: &[u8],
        definition: &oblikovati_model::feature::hole::HoleDefinition,
        color: [f32; 4],
    ) -> Result<Vec<oblikovati_viewport::ViewportTriangle>, String> {
        let session = self.workspace_session(document)?;
        let mut resolved = definition
            .resolve(&session.snapshot().parameters)
            .map_err(|cause| cause.to_string())?;
        self.body_cut_preview_triangles(
            document,
            body_key,
            color,
            "hole preview: source body not found",
            |datums, body, history, guid| {
                resolved.termination_work_plane = Self::resolve_termination_work_plane(
                    datums,
                    resolved.termination_surface.as_ref(),
                )?;
                body.hole_preview_triangles(
                    history,
                    guid,
                    face_key,
                    &resolved,
                    crate::part_scene::DISPLAY_MESH,
                )
            },
        )
    }

    pub(in crate::owner) fn sketch_corner_at_point(
        &self,
        edit: crate::HeadSketchEdit,
        point_id: SketchEntityId,
    ) -> Result<Option<[SketchEntityId; 2]>, String> {
        let session = self.workspace_session(edit.document)?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut incident = Vec::new();
        for line in geometry.lines() {
            if line
                .endpoints
                .iter()
                .any(|&ep| geometry.points_coincident(ep, point_id).unwrap_or(false))
            {
                incident.push(line.id);
            }
        }
        if incident.len() == 2 {
            Ok(Some([incident[0], incident[1]]))
        } else {
            Ok(None)
        }
    }
}

pub(in crate::owner) fn length_text(snapshot: &DocumentSnapshot, length: DatumLength) -> String {
    match length {
        DatumLength::Constant(cm) => format_mm(cm * 10.0),
        DatumLength::Parameter(id) => snapshot
            .parameters
            .get(id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "1 mm".into()),
    }
}

pub(in crate::owner) fn format_mm(mm: f64) -> String {
    let rounded = (mm * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-6 {
        format!("{} mm", rounded.round() as i64)
    } else {
        format!("{rounded:.2} mm")
    }
}
