// SPDX-License-Identifier: GPL-2.0-only
//! Analytic work-point constructions: vertex/loop references, grounded points, and intersections (#3918).
use crate::{
    document_sketch::SketchFrameTopologyOrigin,
    feature::{
        FeatureId, FeatureReadFootprint, FeatureReadKey,
        work_axis::WorkAxisLine,
        work_geometry::{DatumLength, WorkGeometryError, plane_key, validate_position},
        work_plane::{
            PlainPlaneResolver, WorkPlaneEdgeReference, WorkPlaneExtendedResolver,
            WorkPlaneReference, WorkPlaneReferenceExt, WorkPlaneResolver,
            WorkPlaneSurfaceReference, WorkPlaneTopologyRef,
        },
    },
    parameter::ParameterCollection,
    sketch::SketchPlane,
};

pub(crate) mod attachment;
pub(crate) mod cloud_anchor;
pub use attachment::{PointAttachment, SketchCurveRef};
pub use cloud_anchor::CloudAnchor;

const PARALLEL_EPSILON: f64 = 1.0e-9;
const SKEW_LINE_TOLERANCE: f64 = 1.0e-5;

/// Authored analytic work-point construction source.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WorkPointConstruction {
    OnVertex(SketchFrameTopologyOrigin),
    LoopCenter(SketchFrameTopologyOrigin),
    /// The middle of a straight edge or of an arc.
    MidpointOfEdge(WorkPlaneTopologyRef),
    /// The center of a sphere or a torus.
    FaceCenter(WorkPlaneSurfaceReference),
    Grounded([DatumLength; 3]),
    TwoLines {
        first: WorkPlaneEdgeReference,
        second: WorkPlaneEdgeReference,
    },
    PlaneAndLine {
        plane: WorkPlaneReference,
        line: WorkPlaneEdgeReference,
    },
    ThreePlanes([WorkPlaneReference; 3]),
    /// The center of the length of edges, or of the area of a face (#4432).
    Centroid(
        // A tagged value in a tagged value has no form in YAML, thus the part had no save.
        #[serde(with = "serde_yaml_ng::with::singleton_map")] CentroidSource,
    ),
    /// Where a line or an edge meets a plane or a face (#4432).
    CurveAndEntity {
        curve: WorkPlaneEdgeReference,
        entity: WorkPlaneReference,
        /// Selects the nearest solution; without it, the first one along the curve.
        near: Option<[f64; 3]>,
    },
    /// A point of an attached laser scan (#4432).
    OnCloud(CloudAnchor),
    /// The center of a user coordinate system (#4432).
    OfUcs(FeatureId),
    /// A fixed parameter of a curve or a surface (#4430).
    Attached(
        // As for the centroid, YAML has no form for a tagged value in a tagged value.
        #[serde(with = "serde_yaml_ng::with::singleton_map")] PointAttachment,
    ),
}

/// What a point at a centroid measures.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum CentroidSource {
    Edges(Vec<WorkPlaneTopologyRef>),
    Face(WorkPlaneSurfaceReference),
}

impl CentroidSource {
    fn read_keys(&self) -> Vec<FeatureReadKey> {
        match self {
            Self::Edges(edges) => {
                let sources = edges.iter().map(WorkPlaneTopologyRef::source);
                sources.map(FeatureReadKey::Feature).collect()
            }
            Self::Face(face) => vec![face.read_key()],
        }
    }
}

/// Versioned serialized recipe for an analytic work-point construction.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPointRecipe {
    pub version: u32,
    pub construction: WorkPointConstruction,
    /// The name of the deleted object that gave the point its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lost_reference: Option<String>,
}

impl WorkPointRecipe {
    /// A program without these points has a lower version; example: `recipe.is_attached()`.
    pub(crate) fn is_attached(&self) -> bool {
        matches!(self.construction, WorkPointConstruction::Attached(_))
    }
}

/// Validated authored work-point definition.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkPointDefinition {
    construction: WorkPointConstruction,
    lost_reference: Option<String>,
}

fn validate(construction: &WorkPointConstruction) -> Result<(), WorkGeometryError> {
    match construction {
        WorkPointConstruction::Grounded(coordinates) => validate_position(*coordinates),
        WorkPointConstruction::Attached(attachment) => attachment.validate(),
        WorkPointConstruction::Centroid(CentroidSource::Edges(edges)) if edges.is_empty() => {
            Err(refused("centroid of 0 edges: expected one edge or more"))
        }
        WorkPointConstruction::CurveAndEntity {
            near: Some(near), ..
        } if !near.iter().all(|value| value.is_finite()) => Err(refused(format!(
            "proximity {near:?}: expected three finite numbers"
        ))),
        _ => Ok(()),
    }
}

impl WorkPointDefinition {
    /// Construct and validate a work-point definition; example: `WorkPointDefinition::new(construction)?`.
    pub fn new(construction: WorkPointConstruction) -> Result<Self, WorkGeometryError> {
        validate(&construction)?;
        Ok(Self {
            construction,
            lost_reference: None,
        })
    }

    /// Mark a point that keeps the place it had on the deleted object `name`; example: `definition.with_lost_reference(Some("Curve1".into()))`.
    pub fn with_lost_reference(mut self, name: Option<String>) -> Self {
        self.lost_reference = name;
        self
    }

    /// The point at the last `place` that it had on the deleted object `name`; example: `WorkPointDefinition::freed_at([0.0; 3], "Curve1")?`.
    pub(crate) fn freed_at(place: [f64; 3], name: &str) -> Result<Self, WorkGeometryError> {
        let fixed = WorkPointConstruction::Grounded(place.map(DatumLength::Constant));
        Self::new(fixed).map(|point| point.with_lost_reference(Some(name.to_owned())))
    }

    /// The deleted object that gave the point its place; example: `definition.lost_reference()`.
    pub fn lost_reference(&self) -> Option<&str> {
        self.lost_reference.as_deref()
    }

    /// Inspect the authored construction variant; example: `definition.construction()`.
    pub fn construction(&self) -> &WorkPointConstruction {
        &self.construction
    }

    /// The curve or the surface that holds the point at fixed parameters; example: `definition.attachment().is_some()`.
    pub fn attachment(&self) -> Option<&PointAttachment> {
        match &self.construction {
            WorkPointConstruction::Attached(attachment) => Some(attachment),
            _ => None,
        }
    }

    /// Capture versioned authored source; example: `definition.recipe()`.
    pub fn recipe(&self) -> WorkPointRecipe {
        WorkPointRecipe {
            version: 1,
            construction: self.construction.clone(),
            lost_reference: self.lost_reference.clone(),
        }
    }

    /// Restore and validate a serialized recipe; example: `WorkPointDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: WorkPointRecipe) -> Result<Self, WorkGeometryError> {
        if recipe.version != 1 {
            return Err(WorkGeometryError::RecipeVersion(recipe.version));
        }
        let point = Self::new(recipe.construction)?;
        Ok(point.with_lost_reference(recipe.lost_reference))
    }

    /// Compare exact authored recipe bits without derived geometry; example: `a.same_recipe(&b)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.lost_reference == other.lost_reference && self.same_construction(other)
    }

    fn same_construction(&self, other: &Self) -> bool {
        match (&self.construction, &other.construction) {
            (WorkPointConstruction::Grounded(a), WorkPointConstruction::Grounded(b)) => a
                .iter()
                .zip(*b)
                .all(|(left, right)| left.same_recipe(right)),
            _ => self.construction == other.construction,
        }
    }

    /// True when this work point depends on named solid topology or planar face references.
    pub fn requires_named_part_replay(&self) -> bool {
        use WorkPointConstruction as C;
        match &self.construction {
            C::OnVertex(_)
            | C::LoopCenter(_)
            | C::MidpointOfEdge(_)
            | C::FaceCenter(_)
            | C::Centroid(_)
            | C::Attached(_)
            | C::CurveAndEntity { .. } => true,
            C::PlaneAndLine { plane, line } => plane.is_face() || line.requires_topology(),
            C::ThreePlanes(planes) => planes.iter().any(WorkPlaneReference::is_face),
            C::TwoLines { first, second } => {
                first.requires_topology() || second.requires_topology()
            }
            C::Grounded(_) | C::OnCloud(_) | C::OfUcs(_) => false,
        }
    }

    /// Attribute every authored dependency for replay ordering; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = Vec::new();
        self.collect_read_keys(&mut keys);
        FeatureReadFootprint::new(keys, false)
    }

    fn collect_read_keys(&self, keys: &mut Vec<FeatureReadKey>) {
        use WorkPointConstruction as C;
        match &self.construction {
            C::OnVertex(o) | C::LoopCenter(o) => keys.push(FeatureReadKey::Feature(o.source())),
            C::Grounded(c) => keys.extend(
                c.iter()
                    .filter_map(|l| l.parameter().map(FeatureReadKey::Parameter)),
            ),
            C::OfUcs(ucs) => keys.push(FeatureReadKey::Feature(*ucs)),
            C::MidpointOfEdge(edge) => keys.push(FeatureReadKey::Feature(edge.source())),
            C::FaceCenter(face) => keys.push(face.read_key()),
            C::Centroid(source) => keys.extend(source.read_keys()),
            C::Attached(attachment) => keys.push(attachment.read_key()),
            // The document changes the recipe after a change of the scan.
            C::OnCloud(_) => {}
            _ => self.collect_intersection_keys(keys),
        }
    }

    fn collect_intersection_keys(&self, keys: &mut Vec<FeatureReadKey>) {
        use WorkPointConstruction as C;
        match &self.construction {
            C::TwoLines { first, second } => {
                keys.extend(first.read_key().into_iter().chain(second.read_key()));
            }
            C::PlaneAndLine { plane, line }
            | C::CurveAndEntity {
                curve: line,
                entity: plane,
                ..
            } => keys.extend(plane_key(plane).into_iter().chain(line.read_key())),
            C::ThreePlanes(p) => keys.extend(p.iter().filter_map(plane_key)),
            _ => {}
        }
    }

    /// Evaluate exact 3D model coordinates without consulting tessellation; example: `definition.evaluate(&params, &resolver)?`.
    pub fn evaluate(
        &self,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<[f64; 3], WorkGeometryError> {
        use WorkPointConstruction as C;
        match &self.construction {
            C::OnVertex(entity) | C::LoopCenter(entity) => resolver.topology_origin(entity),
            C::MidpointOfEdge(edge) => resolver.edge_midpoint(edge),
            C::FaceCenter(face) => resolver.face_center(face),
            C::Grounded(c) => resolve_grounded(*c, parameters),
            C::Centroid(source) => resolver.centroid(source),
            C::Attached(attachment) => Ok(resolver.attached_place(attachment)?.position),
            C::OnCloud(anchor) => anchor.resolve(),
            C::OfUcs(ucs) => Ok(resolver.ucs(*ucs)?.center_point()),
            C::ThreePlanes(p) => evaluate_three_planes(p, resolver),
            _ => self.evaluate_intersection(resolver),
        }
    }

    fn evaluate_intersection(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<[f64; 3], WorkGeometryError> {
        use WorkPointConstruction as C;
        match &self.construction {
            C::TwoLines { first, second } => {
                intersect_two_lines(first.resolve(resolver)?, second.resolve(resolver)?)
            }
            C::PlaneAndLine { plane, line } => {
                intersect_plane_and_line(plane.clone().frame(resolver)?, line.resolve(resolver)?)
            }
            C::CurveAndEntity {
                curve,
                entity,
                near,
            } => nearest_meeting(resolver.curve_meetings(curve, entity)?, *near),
            _ => unreachable!("`evaluate` calculates the other points"),
        }
    }

    /// Calculate a point that needs no line, midpoint, or center of a body; example: `definition.evaluate_plain(&params, &resolver)?`.
    pub fn evaluate_plain(
        &self,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<[f64; 3], WorkGeometryError> {
        self.evaluate(parameters, &PlainPlaneResolver(resolver))
    }
}

fn refused(cause: impl Into<String>) -> WorkGeometryError {
    WorkGeometryError::BodyReference(cause.into())
}

fn nearest_meeting(
    points: Vec<[f64; 3]>,
    near: Option<[f64; 3]>,
) -> Result<[f64; 3], WorkGeometryError> {
    let distance = |at: &[f64; 3]| near.map_or(0.0, |near| norm(sub(*at, near)));
    let nearest = points
        .into_iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)));
    nearest.ok_or_else(|| refused("0 common points: expected a curve that meets the plane or face"))
}

fn evaluate_three_planes(
    planes: &[WorkPlaneReference; 3],
    resolver: &impl WorkPlaneResolver,
) -> Result<[f64; 3], WorkGeometryError> {
    intersect_three_planes([
        planes[0].clone().frame(resolver)?,
        planes[1].clone().frame(resolver)?,
        planes[2].clone().frame(resolver)?,
    ])
}

fn resolve_grounded(
    coordinates: [DatumLength; 3],
    parameters: &ParameterCollection<u64>,
) -> Result<[f64; 3], WorkGeometryError> {
    let mut result = [0.0; 3];
    for (component, length) in coordinates.into_iter().enumerate() {
        result[component] = length.resolve(parameters).map_err(|cause| {
            WorkGeometryError::Coordinate(crate::feature::work_geometry::WorkPointCoordinateError {
                component,
                cause,
            })
        })?;
    }
    Ok(result)
}

/// Exact 3D intersection of two coplanar non-parallel lines.
pub fn intersect_two_lines(
    first: WorkAxisLine,
    second: WorkAxisLine,
) -> Result<[f64; 3], WorkGeometryError> {
    let (p1, d1) = (first.origin(), first.direction());
    let (p2, d2) = (second.origin(), second.direction());
    let n = cross(d1, d2);
    let denom = dot(n, n);
    if !denom.is_finite() || denom <= PARALLEL_EPSILON * PARALLEL_EPSILON {
        return Err(WorkGeometryError::BodyReference(
            "two-line work point: lines are parallel or collinear".into(),
        ));
    }
    let delta = sub(p2, p1);
    let q1 = add_scaled(p1, d1, dot(cross(delta, d2), n) / denom);
    let q2 = add_scaled(p2, d2, dot(cross(delta, d1), n) / denom);
    midpoint_within_skew_tol(q1, q2)
}

fn midpoint_within_skew_tol(q1: [f64; 3], q2: [f64; 3]) -> Result<[f64; 3], WorkGeometryError> {
    let gap = norm(sub(q1, q2));
    if !gap.is_finite() || gap > SKEW_LINE_TOLERANCE {
        return Err(WorkGeometryError::BodyReference(format!(
            "two-line work point: lines are skew (separation {gap:.6})"
        )));
    }
    let mid = std::array::from_fn(|axis| 0.5 * (q1[axis] + q2[axis]));
    require_finite_point(mid, "two-line work point")
}

/// Exact 3D intersection of a plane and a non-parallel line.
pub fn intersect_plane_and_line(
    plane: SketchPlane,
    line: WorkAxisLine,
) -> Result<[f64; 3], WorkGeometryError> {
    let normal = plane.normal();
    let plane_origin = plane.recipe().origin;
    let line_origin = line.origin();
    let direction = line.direction();
    let denom = dot(normal, direction);
    if !denom.is_finite() || denom.abs() <= PARALLEL_EPSILON {
        return Err(WorkGeometryError::BodyReference(
            "plane-and-line work point: line is parallel to plane".into(),
        ));
    }
    let t = dot(normal, sub(plane_origin, line_origin)) / denom;
    let point = add_scaled(line_origin, direction, t);
    require_finite_point(point, "plane-and-line work point")
}

/// Exact 3D intersection of three mutually non-degenerate planes.
pub fn intersect_three_planes(planes: [SketchPlane; 3]) -> Result<[f64; 3], WorkGeometryError> {
    let n0 = planes[0].normal();
    let n1 = planes[1].normal();
    let n2 = planes[2].normal();
    let c12 = cross(n1, n2);
    let det = dot(n0, c12);
    if !det.is_finite() || det.abs() <= PARALLEL_EPSILON {
        return Err(WorkGeometryError::BodyReference(
            "three-plane work point: planes do not intersect at a unique point".into(),
        ));
    }
    let d0 = dot(n0, planes[0].recipe().origin);
    let d1 = dot(n1, planes[1].recipe().origin);
    let d2 = dot(n2, planes[2].recipe().origin);
    let c20 = cross(n2, n0);
    let c01 = cross(n0, n1);
    let point =
        std::array::from_fn(|axis| (d0 * c12[axis] + d1 * c20[axis] + d2 * c01[axis]) / det);
    require_finite_point(point, "three-plane work point")
}

fn require_finite_point(point: [f64; 3], label: &str) -> Result<[f64; 3], WorkGeometryError> {
    if !point.iter().all(|value| value.is_finite()) {
        return Err(WorkGeometryError::BodyReference(format!(
            "{label}: expected finite intersection coordinates"
        )));
    }
    Ok(point)
}

use crate::vec3::dot;

use crate::vec3::cross;

use crate::vec3::sub;

fn add_scaled(origin: [f64; 3], dir: [f64; 3], scale: f64) -> [f64; 3] {
    [
        origin[0] + dir[0] * scale,
        origin[1] + dir[1] * scale,
        origin[2] + dir[2] * scale,
    ]
}

use crate::vec3::norm;

#[cfg(test)]
#[path = "work_point_tests.rs"]
mod tests;
