// SPDX-License-Identifier: GPL-2.0-only
//! Silhouette projection of solid and surface bodies (including ADR-0044 NURBS & Surfacing bodies)
//! onto 2D sketch planes for `sketch.projectSilhouette` (#4261).

#[path = "project_silhouette_mesh.rs"]
mod mesh;

use self::mesh::{
    Segment2D, dedup_segments_2d, extract_silhouette_from_facets, simplify_collinear_segments,
};
use super::project::encode_hex;
use super::*;
use oblikovati_model::sketch::SketchPlane;

const SILHOUETTE_FACET_TOL: f64 = 0.02;

/// Project silhouette/horizon (and optional open-boundary) edges of solid or surface bodies
/// relative to the sketch plane normal into 2D projected sketch geometry.
pub(crate) fn project_silhouette_with_owner<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    owner: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: ProjectSilhouetteArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let prox = request.proximity_point.as_deref().ok_or_else(|| {
        Error("sketch.projectSilhouette: proximityPoint must be [x, y, z]".into())
    })?;
    if prox.len() != 3 || !prox.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "sketch.projectSilhouette: proximityPoint must be 3 finite numbers, got {}",
            prox.len()
        )));
    }
    let Some(owner) = owner else {
        return Err(Error(format!(
            "sketch.projectSilhouette: face {:?} has no silhouette on the sketch plane",
            request.face_ref
        )));
    };
    owner.ensure_part(files, document).map_err(Error)?;

    let (plane, segments_2d) = collect_silhouette_segments(
        files,
        owner,
        document,
        sketch,
        &request.face_ref,
        request.include_boundary,
    )?;
    if segments_2d.is_empty() {
        return Err(Error(format!(
            "sketch.projectSilhouette: face {:?} has no silhouette on the sketch plane",
            request.face_ref
        )));
    }
    let _ = plane;
    let merged = simplify_collinear_segments(segments_2d);

    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Project Silhouette",
            |snapshot, ids| {
                let mut geometry = snapshot
                    .sketches
                    .get(sketch)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                let mut created = Vec::with_capacity(merged.len());
                for (a, b) in &merged {
                    let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                    let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                    let line = ids.allocate_sketch_entity().map_err(api_error)?;
                    geometry.add_point(p0, *a).map_err(api_error)?;
                    geometry.add_point(p1, *b).map_err(api_error)?;
                    geometry.add_line(line, [p0, p1]).map_err(api_error)?;
                    let _ = geometry.set_curve_construction(&[line], true);
                    created.push(line.0);
                }
                if !created.is_empty() {
                    snapshot
                        .sketches
                        .replace_geometry(sketch, geometry)
                        .map_err(api_error)?;
                }
                Ok(created)
            },
            |_, created| {
                encode(&ProjectGeometryResult {
                    created: Some(created),
                    healthy: true,
                })
            },
        )
        .map_err(api_error)
}

type SketchPlanePartContext<'a, O> = (
    &'a oblikovati_session::DocumentSession<O>,
    oblikovati_model::identity::DocumentGuid,
    &'a oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    SketchPlane,
);

pub(super) fn resolve_sketch_plane_and_part<'a, O, W, F>(
    files: &'a FileWorkspace<O, W, F>,
    owner: &'a dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
) -> Result<SketchPlanePartContext<'a, O>, Error>
where
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
{
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let guid = workspace
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let datums = evaluation.datum_evaluation();
    let plane = session
        .snapshot()
        .resolve_sketch_plane_with_datums(sketch, &datums)
        .or_else(|_| session.snapshot().resolve_sketch_plane(sketch))
        .map_err(api_error)?;
    Ok((session, guid, evaluation, plane))
}

enum SilhouetteTarget<'a> {
    All,
    BodyIndex(usize),
    FaceIndex(usize),
    Named(&'a str),
}

fn parse_silhouette_target(raw: &str) -> SilhouetteTarget<'_> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "all" {
        return SilhouetteTarget::All;
    }
    if let Some(idx) = trimmed.strip_prefix("body/").and_then(|s| s.parse().ok()) {
        return SilhouetteTarget::BodyIndex(idx);
    }
    if let Some(idx) = trimmed.strip_prefix("face/").and_then(|s| s.parse().ok()) {
        return SilhouetteTarget::FaceIndex(idx);
    }
    SilhouetteTarget::Named(trimmed)
}

fn collect_silhouette_segments<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
    face_ref: &str,
    include_boundary: bool,
) -> Result<(SketchPlane, Vec<Segment2D>), Error> {
    let (session, guid, evaluation, plane) =
        resolve_sketch_plane_and_part(files, owner, document, sketch)?;
    let target = parse_silhouette_target(face_ref);
    let facet_sets = collect_target_facets(session, guid, evaluation, target);
    let mut segments_2d = extract_facet_segments(&facet_sets, plane, include_boundary);
    dedup_segments_2d(&mut segments_2d);
    Ok((plane, segments_2d))
}

struct SilhouetteCollector<'a, O: TransactionObserver> {
    session: &'a oblikovati_session::DocumentSession<O>,
    guid: oblikovati_model::identity::DocumentGuid,
    visible_body_idx: usize,
    global_face_idx: usize,
    facet_sets: Vec<(FacetSetResult, bool)>,
}

impl<'a, O: TransactionObserver> SilhouetteCollector<'a, O> {
    fn new(
        session: &'a oblikovati_session::DocumentSession<O>,
        guid: oblikovati_model::identity::DocumentGuid,
    ) -> Self {
        Self {
            session,
            guid,
            visible_body_idx: 0,
            global_face_idx: 0,
            facet_sets: Vec::new(),
        }
    }

    fn collect(
        mut self,
        evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
            oblikovati_martensite::NamedSolid,
            oblikovati_martensite::EvaluationFailure,
        >,
        target: SilhouetteTarget<'_>,
    ) -> Vec<(FacetSetResult, bool)> {
        for (feature_id, body) in evaluation.ordered_body_outputs() {
            let Some(body_key) = visible_body_key(self.session, self.guid, body) else {
                continue;
            };
            if self.append_body(feature_id, body, &body_key, &target) {
                break;
            }
        }
        self.facet_sets
    }

    fn append_body(
        &mut self,
        feature_id: oblikovati_model::feature::FeatureId,
        body: &oblikovati_martensite::NamedSolid,
        body_key: &str,
        target: &SilhouetteTarget<'_>,
    ) -> bool {
        let cur_body_idx = self.visible_body_idx;
        self.visible_body_idx += 1;
        match target {
            SilhouetteTarget::All => self.push_whole_body_continue(body),
            SilhouetteTarget::BodyIndex(want) => self.push_indexed_body(body, cur_body_idx, *want),
            SilhouetteTarget::FaceIndex(want) => self.push_indexed_face(body, *want),
            SilhouetteTarget::Named(name) => self.push_named(feature_id, body, body_key, name),
        }
    }

    fn push_whole_body_continue(&mut self, body: &oblikovati_martensite::NamedSolid) -> bool {
        self.push_whole_body(body);
        false
    }

    fn push_indexed_body(
        &mut self,
        body: &oblikovati_martensite::NamedSolid,
        cur_idx: usize,
        want: usize,
    ) -> bool {
        if cur_idx != want {
            return false;
        }
        self.push_whole_body(body);
        true
    }

    fn push_whole_body(&mut self, body: &oblikovati_martensite::NamedSolid) {
        if let Ok(facets) = body.body_calculate_facets(
            self.session.history(),
            self.guid,
            SILHOUETTE_FACET_TOL,
            false,
        ) {
            self.facet_sets.push((facets, body.is_surface()));
        }
    }

    fn push_indexed_face(
        &mut self,
        body: &oblikovati_martensite::NamedSolid,
        target_f: usize,
    ) -> bool {
        let Ok(keys) = body.face_reference_keys(self.session.history(), self.guid) else {
            return false;
        };
        let end = self.global_face_idx + keys.len();
        if target_f < self.global_face_idx || target_f >= end {
            self.global_face_idx = end;
            return false;
        }
        let key_hex = encode_hex(&keys[target_f - self.global_face_idx]);
        if let Ok(facets) = body.face_calculate_facets(
            self.session.history(),
            self.guid,
            &key_hex,
            SILHOUETTE_FACET_TOL,
        ) {
            self.facet_sets.push((facets, body.is_surface()));
        }
        true
    }

    fn push_named(
        &mut self,
        feature_id: oblikovati_model::feature::FeatureId,
        body: &oblikovati_martensite::NamedSolid,
        body_key: &str,
        name: &str,
    ) -> bool {
        if body_key == name || self.feature_name(feature_id) == Some(name) {
            self.push_whole_body(body);
            return false;
        }
        if let Ok(facets) = body.face_calculate_facets(
            self.session.history(),
            self.guid,
            name,
            SILHOUETTE_FACET_TOL,
        ) {
            self.facet_sets.push((facets, body.is_surface()));
            return true;
        }
        false
    }

    fn feature_name(&self, feature_id: oblikovati_model::feature::FeatureId) -> Option<&str> {
        self.session
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == feature_id)
            .map(|f| f.name())
    }
}

fn visible_body_key<O: TransactionObserver>(
    session: &oblikovati_session::DocumentSession<O>,
    guid: oblikovati_model::identity::DocumentGuid,
    body: &oblikovati_martensite::NamedSolid,
) -> Option<String> {
    let raw_key = body.body_reference_key(session.history(), guid).ok()?;
    let body_key = encode_hex(raw_key);
    session.body_visible(&body_key).then_some(body_key)
}

fn collect_target_facets<O: TransactionObserver>(
    session: &oblikovati_session::DocumentSession<O>,
    guid: oblikovati_model::identity::DocumentGuid,
    evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    target: SilhouetteTarget<'_>,
) -> Vec<(FacetSetResult, bool)> {
    SilhouetteCollector::new(session, guid).collect(evaluation, target)
}

fn extract_facet_segments(
    facet_sets: &[(FacetSetResult, bool)],
    plane: SketchPlane,
    include_boundary: bool,
) -> Vec<Segment2D> {
    let view_dir = plane.normal();
    let mut segments_2d = Vec::new();
    for (facets, is_surface) in facet_sets {
        let before = segments_2d.len();
        extract_silhouette_from_facets(facets, plane, view_dir, include_boundary, &mut segments_2d);
        if *is_surface && !include_boundary && segments_2d.len() == before {
            extract_silhouette_from_facets(facets, plane, view_dir, true, &mut segments_2d);
        }
    }
    segments_2d
}
