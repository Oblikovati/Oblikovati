// SPDX-License-Identifier: GPL-2.0-only
//! The exact silhouette of a body or a face on the plane of a sketch (#4397).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    document::PartDocument,
    kernel::{
        NamedSolid,
        body_queries::collect_unique_shapes,
        edge_projection::project_edge,
        face_outline::{face_outline, free_edges},
    },
    sketch::SketchPlane,
    tolerances::{CONFUSION_TOL, OUTLINE_CHORD_CM, SINGULARITY_TOL},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_api::wire::ProjectSilhouetteArgs;
use oblikovati_foundation::{DomainError, PlanarCurve, Vec3};

/// One target of the request: a body or a face, and the kind of its body.
struct OutlineTarget {
    shape: Shape,
    of_sheet: bool,
}

impl EvaluatedPart {
    /// The silhouette of `faceRef` along the normal of the sketch, in sketch coordinates and
    /// centimetres. `faceRef` is `all`, `body/<index>`, `face/<index>`, or a face key.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::ProjectSilhouetteArgs;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let args = ProjectSilhouetteArgs { face_ref: "all".into(), ..Default::default() };
    /// assert!(evaluated.silhouette_curves(&part, &args).is_err(), "the part has no sketch");
    /// ```
    pub fn silhouette_curves(
        &self,
        part: &PartDocument,
        args: &ProjectSilhouetteArgs,
    ) -> Result<Vec<PlanarCurve>, DomainError> {
        self.silhouette_on(self.silhouette_plane(part, args.sketch_index)?, args)
    }

    /// The silhouette on a plane that the caller knows, which ignores the sketch of the request.
    pub(crate) fn silhouette_on(
        &self,
        plane: SketchPlane,
        args: &ProjectSilhouetteArgs,
    ) -> Result<Vec<PlanarCurve>, DomainError> {
        let targets = self.silhouette_targets(args.face_ref.trim())?;
        let mut curves = Vec::new();
        for target in &targets {
            curves.extend(
                target_curves(target, plane, args.include_boundary).map_err(silhouette_err)?,
            );
        }
        let curves = PlanarCurve::join(curves, CONFUSION_TOL);
        match args.proximity_point.as_deref() {
            None | Some([]) => Ok(curves),
            Some(point) => nearest_loop(curves, plane, point).map_err(silhouette_err),
        }
    }

    fn silhouette_plane(
        &self,
        part: &PartDocument,
        index: i64,
    ) -> Result<SketchPlane, DomainError> {
        let sketch = part.sketches().at_wire_index(index);
        let sketch = sketch.map_err(silhouette_err)?.id();
        self.sketch_plane(part, sketch).map_err(silhouette_err)
    }

    fn silhouette_targets(&self, reference: &str) -> Result<Vec<OutlineTarget>, DomainError> {
        let bodies: Vec<&NamedSolid> = self.evaluation().ordered_bodies().collect();
        let found = self
            .resolve_outline_targets(&bodies, reference)
            .map_err(silhouette_err)?;
        if found.is_empty() {
            return Err(silhouette_err(format!(
                "faceRef {reference:?}: expected \"all\", a body, or a face of this part"
            )));
        }
        Ok(found)
    }

    fn resolve_outline_targets(
        &self,
        bodies: &[&NamedSolid],
        reference: &str,
    ) -> Result<Vec<OutlineTarget>, String> {
        let index = |prefix: &str| reference.strip_prefix(prefix)?.parse::<usize>().ok();
        if reference == "all" {
            return bodies.iter().map(|b| self.body_target(b)).collect();
        }
        if let Some(at) = index("body/") {
            let one = bodies.get(at).map(|b| self.body_target(b)).transpose()?;
            return Ok(one.into_iter().collect());
        }
        Ok(self
            .face_target(bodies, reference, index("face/"))
            .into_iter()
            .collect())
    }

    fn body_target(&self, body: &NamedSolid) -> Result<OutlineTarget, String> {
        Ok(OutlineTarget {
            shape: body
                .native_shape(self.scope(), self.document_guid())?
                .clone(),
            of_sheet: body.is_surface(),
        })
    }

    /// Find a face by its position in the list of all faces, or by its key.
    fn face_target(
        &self,
        bodies: &[&NamedSolid],
        reference: &str,
        mut left: Option<usize>,
    ) -> Option<OutlineTarget> {
        let key = reference.strip_prefix("face:").unwrap_or(reference);
        bodies
            .iter()
            .find_map(|body| self.body_face_target(body, key, &mut left))
    }

    fn body_face_target(
        &self,
        body: &NamedSolid,
        key: &str,
        left: &mut Option<usize>,
    ) -> Option<OutlineTarget> {
        let (scope, document) = (self.scope(), self.document_guid());
        let shape = match *left {
            None => body.resolve_face_by_wire_key(scope, document, key).ok()?,
            Some(at) => {
                let keys = body.face_reference_keys(scope, document).ok()?;
                *left = at.checked_sub(keys.len()).or(Some(at));
                body.native_face(scope, document, keys.get(at)?)
                    .ok()?
                    .clone()
            }
        };
        let of_sheet = body.is_surface();
        Some(OutlineTarget { shape, of_sheet })
    }
}

fn target_curves(
    target: &OutlineTarget,
    plane: SketchPlane,
    include_boundary: bool,
) -> Result<Vec<PlanarCurve>, String> {
    let edges = collect_outline_edges(target, plane, include_boundary)?;
    let map = |point| plane.to_sketch(point).map_err(|cause| cause.to_string());
    let curves: Vec<_> = edges
        .iter()
        .map(|edge| project_edge(edge, &map, OUTLINE_CHORD_CM))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(curves.into_iter().filter(has_length).collect())
}

fn collect_outline_edges(
    target: &OutlineTarget,
    plane: SketchPlane,
    include_boundary: bool,
) -> Result<Vec<Shape>, String> {
    let mut edges = Vec::new();
    for face in collect_unique_shapes(&target.shape, ShapeEnum::Face, ShapeEnum::Shape)? {
        let outline = face_outline(&face, plane.normal())?;
        edges.extend(outline.interior);
        if include_boundary {
            edges.extend(outline.on_edges);
        }
    }
    if include_boundary || (target.of_sheet && edges.is_empty()) {
        edges.extend(free_edges(&target.shape)?);
    }
    Ok(edges)
}

/// An edge along the view direction is a point on the plane, not an outline.
fn has_length(curve: &PlanarCurve) -> bool {
    match curve {
        PlanarCurve::Segment { start, end } => {
            (end[0] - start[0]).hypot(end[1] - start[1]) > CONFUSION_TOL
        }
        PlanarCurve::Arc(_) | PlanarCurve::Path(_) => true,
    }
}

/// Keep the connected run of curves that is nearest to a model point.
fn nearest_loop(
    curves: Vec<PlanarCurve>,
    plane: SketchPlane,
    point: &[f64],
) -> Result<Vec<PlanarCurve>, String> {
    let near = proximity_point_on_plane(plane, point)?;
    let order = |a: &usize, b: &usize| {
        curve_gap(&curves[*a], near).total_cmp(&curve_gap(&curves[*b], near))
    };
    let Some(first) = (0..curves.len()).min_by(order) else {
        return Ok(Vec::new());
    };
    Ok(connected_run(curves, first))
}

fn proximity_point_on_plane(plane: SketchPlane, point: &[f64]) -> Result<[f64; 2], String> {
    match *point {
        [x, y] => Ok([x, y]),
        [x, y, z] => plane
            .to_sketch([x, y, z])
            .map_err(|cause| cause.to_string()),
        _ => Err(format!(
            "proximityPoint {point:?}: expected [x, y, z] in model centimetres"
        )),
    }
}

fn curve_gap(curve: &PlanarCurve, near: [f64; 2]) -> f64 {
    let points = curve.display_points(OUTLINE_CHORD_CM);
    points
        .windows(2)
        .map(|pair| segment_gap(pair[0], pair[1], near))
        .fold(f64::INFINITY, f64::min)
}

fn connected_run(curves: Vec<PlanarCurve>, first: usize) -> Vec<PlanarCurve> {
    let ends: Vec<_> = curves.iter().map(curve_ends).collect();
    let mut taken = vec![false; curves.len()];
    let mut open = vec![first];
    while let Some(at) = open.pop() {
        if std::mem::replace(&mut taken[at], true) {
            continue;
        }
        open.extend(
            (0..curves.len()).filter(|other| !taken[*other] && meet(ends[at], ends[*other])),
        );
    }
    let kept = curves.into_iter().zip(taken);
    kept.filter_map(|(curve, taken)| taken.then_some(curve))
        .collect()
}

fn curve_ends(curve: &PlanarCurve) -> [[f64; 2]; 2] {
    let points = curve.display_points(OUTLINE_CHORD_CM);
    let first = points.first().copied().unwrap_or_default();
    [first, points.last().copied().unwrap_or(first)]
}

fn meet(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> bool {
    // Two edges get their shared vertex from different curves, thus the sew length applies.
    let near = |p: [f64; 2], q: [f64; 2]| {
        (p[0] - q[0]).hypot(p[1] - q[1]) <= crate::tolerances::PLANARITY_SEW_TOL
    };
    a.iter().any(|p| b.iter().any(|q| near(*p, *q)))
}

fn segment_gap(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let lift = |q: [f64; 2]| [q[0], q[1], 0.0];
    let (along, offset) = (Vec3::sub(lift(b), lift(a)), Vec3::sub(lift(p), lift(a)));
    let length = Vec3::norm_sq(along).max(SINGULARITY_TOL);
    let at = (Vec3::dot(along, offset) / length).clamp(0.0, 1.0);
    Vec3::dist(offset, Vec3::scale(along, at))
}

fn silhouette_err(cause: impl std::fmt::Display) -> DomainError {
    eval_err("sketch.projectSilhouette", cause)
}
