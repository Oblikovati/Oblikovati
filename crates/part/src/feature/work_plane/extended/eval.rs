// SPDX-License-Identifier: GPL-2.0-only
//! Analytic evaluation for topology-aware extended Work Plane definitions (#3918).

use super::{
    WorkPlaneEdgeReference, WorkPlaneExtendedDefinition, WorkPlaneSurfaceReference,
    WorkPlaneTopologyRef,
};
use crate::{
    feature::{
        FeatureId,
        work_axis::WorkAxisLine,
        work_plane::{
            WorkPlaneError, WorkPlaneFaceReference, WorkPlaneReference, WorkPlaneReferenceExt,
            WorkPlaneResolver,
        },
        work_point::{CentroidSource, PointAttachment},
    },
    kernel::body_queries::attached_place::AttachedPlace,
    parameter::ParameterCollection,
    sketch::{SketchError, SketchPlane, SketchPlaneOptions, normalize_direction, point_difference},
};

/// Extended resolver providing named B-rep vertices, straight edges, torus, and tangent surfaces.
pub trait WorkPlaneExtendedResolver: WorkPlaneResolver {
    fn topology_vertex(
        &self,
        reference: &WorkPlaneTopologyRef,
    ) -> Result<[f64; 3], WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "vertex key {:?}: expected a current named-vertex resolver",
            reference.key()
        )))
    }
    fn topology_edge(
        &self,
        reference: &WorkPlaneTopologyRef,
    ) -> Result<WorkAxisLine, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "edge key {:?}: expected a current named-edge resolver",
            reference.key()
        )))
    }
    /// The line of a straight edge, or the center axis of a round edge.
    fn edge_axis(&self, reference: &WorkPlaneTopologyRef) -> Result<WorkAxisLine, WorkPlaneError> {
        self.topology_edge(reference)
    }
    /// The middle of a straight edge or of an arc.
    fn edge_midpoint(&self, reference: &WorkPlaneTopologyRef) -> Result<[f64; 3], WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "edge key {:?}: expected a current edge-midpoint resolver",
            reference.key()
        )))
    }
    /// The center of a sphere or a torus.
    fn face_center(&self, surface: &WorkPlaneSurfaceReference) -> Result<[f64; 3], WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "face key {:?}: expected a current face-center resolver",
            surface.face.key()
        )))
    }
    /// The center of the length of edges, or of the area of a face.
    fn centroid(&self, source: &CentroidSource) -> Result<[f64; 3], WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "centroid of {source:?}: expected a current body resolver"
        )))
    }
    /// The place of a point at fixed parameters of a curve or a surface.
    fn attached_place(
        &self,
        attachment: &PointAttachment,
    ) -> Result<AttachedPlace, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "point on {attachment:?}: expected a current body resolver"
        )))
    }
    /// All points where a line or an edge meets a plane or a face, in the direction of the curve.
    fn curve_meetings(
        &self,
        curve: &WorkPlaneEdgeReference,
        entity: &WorkPlaneReference,
    ) -> Result<Vec<[f64; 3]>, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "meeting of {curve:?} with {entity:?}: expected a current body resolver"
        )))
    }
    /// The line through a point that is normal to a face.
    fn surface_normal_line(
        &self,
        surface: &WorkPlaneSurfaceReference,
        point: [f64; 3],
    ) -> Result<WorkAxisLine, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "face key {:?}, point {point:?}: expected a current surface-normal resolver",
            surface.face.key()
        )))
    }
    /// The center axis of a revolved face.
    fn revolved_face_axis(
        &self,
        surface: &WorkPlaneSurfaceReference,
    ) -> Result<WorkAxisLine, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "revolved face key {:?}: expected a current named-face resolver",
            surface.face.key()
        )))
    }
    fn torus_midplane(
        &self,
        surface: &WorkPlaneSurfaceReference,
    ) -> Result<SketchPlane, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "torus face key {:?}: expected a current torus midplane resolver",
            surface.face.key()
        )))
    }
    fn tangent_through_edge(
        &self,
        surface: &WorkPlaneSurfaceReference,
        line: WorkAxisLine,
    ) -> Result<SketchPlane, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "tangent face key {:?}, line {line:?}: expected a current tangent surface resolver",
            surface.face.key()
        )))
    }
    fn tangent_through_point(
        &self,
        surface: &WorkPlaneSurfaceReference,
        point: [f64; 3],
    ) -> Result<SketchPlane, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "tangent face key {:?}, point {point:?}: expected a current tangent surface resolver",
            surface.face.key()
        )))
    }
    fn tangent_parallel_to_plane(
        &self,
        surface: &WorkPlaneSurfaceReference,
        plane: SketchPlane,
    ) -> Result<SketchPlane, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "tangent face key {:?}, plane {plane:?}: expected a current tangent surface resolver",
            surface.face.key()
        )))
    }
    /// The plane through a point of an edge, normal to the edge.
    fn edge_normal_plane(
        &self,
        edge: &WorkPlaneTopologyRef,
        point: [f64; 3],
    ) -> Result<SketchPlane, WorkPlaneError> {
        Err(WorkPlaneError::BodyReference(format!(
            "edge key {:?}, point {point:?}: expected a current named-edge resolver",
            edge.key()
        )))
    }
    fn spatial_curve_normal_plane(
        &self,
        sketch: crate::document_sketch::DocumentSketchId,
        curve: crate::sketch::SketchEntityId,
        at_end: bool,
    ) -> Result<SketchPlane, WorkPlaneError> {
        Err(WorkPlaneError::Frame(SketchError::Definition(format!(
            "spatial curve ({sketch:?}, {curve:?}, at_end={at_end}): expected a current spatial sketch resolver"
        ))))
    }
}

/// Gives datums only; each entity of a body is refused by name.
pub(in crate::feature) struct PlainPlaneResolver<'a, R: WorkPlaneResolver>(
    pub(in crate::feature) &'a R,
);

impl<R: WorkPlaneResolver> WorkPlaneResolver for PlainPlaneResolver<'_, R> {
    fn axis(&self, feature: FeatureId) -> Result<WorkAxisLine, WorkPlaneError> {
        self.0.axis(feature)
    }
    fn plane(&self, feature: FeatureId) -> Result<SketchPlane, WorkPlaneError> {
        self.0.plane(feature)
    }
    fn face(&self, reference: &WorkPlaneFaceReference) -> Result<SketchPlane, WorkPlaneError> {
        self.0.face(reference)
    }
    fn point(&self, feature: FeatureId) -> Result<[f64; 3], WorkPlaneError> {
        self.0.point(feature)
    }
    fn ucs(&self, feature: FeatureId) -> Result<crate::feature::ucs::ResolvedUcs, WorkPlaneError> {
        self.0.ucs(feature)
    }
    fn topology_origin(
        &self,
        reference: &crate::document_sketch::SketchFrameTopologyOrigin,
    ) -> Result<[f64; 3], WorkPlaneError> {
        self.0.topology_origin(reference)
    }
}

impl<R: WorkPlaneResolver> WorkPlaneExtendedResolver for PlainPlaneResolver<'_, R> {}

impl WorkPlaneExtendedDefinition {
    /// Evaluate without body-topology queries (works for pure datum/origin references).
    pub fn evaluate_plain(
        &self,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<SketchPlane, WorkPlaneError> {
        self.evaluate(parameters, &PlainPlaneResolver(resolver))
    }

    /// Evaluate exact analytic construction plane; example: `definition.evaluate(&params, &resolver)?`.
    pub fn evaluate(
        &self,
        params: &ParameterCollection<u64>,
        r: &impl WorkPlaneExtendedResolver,
    ) -> Result<SketchPlane, WorkPlaneError> {
        match self {
            Self::MidplaneTwoPlanes { first, second } => eval_midplane(first, second, r),
            Self::ThreePoints { points } => eval_three_points(points, r),
            Self::ParallelThroughPoint { base, point } => {
                eval_parallel_through_point(base, point, r)
            }
            Self::NormalToAxisThroughPoint { axis, point } => eval_normal_to_axis(axis, point, r),
            Self::LineAndPoint { line, point } => eval_line_and_point(line, point, r),
            Self::AngleToPlaneAroundEdge { base, edge, angle } => {
                eval_angle_around_edge(base, edge, *angle, params, r)
            }
            Self::TwoCoplanarEdges { first, second } => eval_coplanar_edges(first, second, r),
            _ => self.evaluate_frame(r),
        }
    }

    /// The planes that have a whole frame already.
    fn evaluate_frame(
        &self,
        r: &impl WorkPlaneExtendedResolver,
    ) -> Result<SketchPlane, WorkPlaneError> {
        match self {
            Self::Placed(placed) => placed.plane(),
            Self::OfUcs { ucs, plane } => {
                (r.ucs(*ucs)?.plane(*plane)).map_err(WorkPlaneError::BodyReference)
            }
            _ => self.evaluate_topology_plane(r),
        }
    }

    fn evaluate_topology_plane(
        &self,
        r: &impl WorkPlaneExtendedResolver,
    ) -> Result<SketchPlane, WorkPlaneError> {
        match self {
            Self::MidplaneOfTorus { surface } => r.torus_midplane(surface),
            Self::NormalToEdgeAtPoint { edge, point } => {
                r.edge_normal_plane(edge, point.resolve(r)?)
            }
            Self::NormalToCurveAtPoint {
                sketch,
                curve,
                at_end,
            } => r.spatial_curve_normal_plane(*sketch, *curve, *at_end),
            _ => self.evaluate_tangent_plane(r),
        }
    }

    fn evaluate_tangent_plane(
        &self,
        r: &impl WorkPlaneExtendedResolver,
    ) -> Result<SketchPlane, WorkPlaneError> {
        match self {
            Self::TangentThroughEdge { surface, edge } => {
                r.tangent_through_edge(surface, edge.resolve(r)?)
            }
            Self::TangentThroughPoint { surface, point } => {
                r.tangent_through_point(surface, point.resolve(r)?)
            }
            Self::TangentParallelToPlane { surface, plane } => {
                r.tangent_parallel_to_plane(surface, plane.clone().frame(r)?)
            }
            _ => unreachable!(),
        }
    }
}

fn eval_midplane(
    first: &super::WorkPlaneReference,
    second: &super::WorkPlaneReference,
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    midplane_between(
        first.clone().frame(resolver)?,
        second.clone().frame(resolver)?,
    )
}

fn eval_coplanar_edges(
    first: &super::WorkPlaneEdgeReference,
    second: &super::WorkPlaneEdgeReference,
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    two_coplanar_edges(first.resolve(resolver)?, second.resolve(resolver)?)
}

fn eval_three_points(
    points: &[super::WorkPlaneVertexReference; 3],
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    SketchPlane::through_points(
        points[0].resolve(resolver)?,
        points[1].resolve(resolver)?,
        points[2].resolve(resolver)?,
        SketchPlaneOptions::default(),
    )
    .map_err(WorkPlaneError::Frame)
}

fn eval_parallel_through_point(
    base: &super::WorkPlaneReference,
    point: &super::WorkPlaneVertexReference,
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let plane = base.clone().frame(resolver)?;
    let mut recipe = plane.recipe();
    recipe.origin = point.resolve(resolver)?;
    SketchPlane::from_recipe(recipe, plane.options()).map_err(WorkPlaneError::Frame)
}

fn eval_normal_to_axis(
    axis: &super::WorkPlaneEdgeReference,
    point: &super::WorkPlaneVertexReference,
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let line = axis.resolve(resolver)?;
    let origin = point.resolve(resolver)?;
    SketchPlane::from_origin_normal(origin, line.direction(), SketchPlaneOptions::default())
        .map_err(WorkPlaneError::Frame)
}

fn eval_line_and_point(
    line: &super::WorkPlaneEdgeReference,
    point: &super::WorkPlaneVertexReference,
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let line = line.resolve(resolver)?;
    let (origin, direction) = (line.origin(), line.direction());
    let point = point.resolve(resolver)?;
    SketchPlane::through_line_and_point(origin, direction, point, SketchPlaneOptions::default())
        .map_err(WorkPlaneError::Frame)
}

fn eval_angle_around_edge(
    base: &super::WorkPlaneReference,
    edge: &super::WorkPlaneEdgeReference,
    angle: crate::feature::work_geometry::DatumAngle,
    parameters: &ParameterCollection<u64>,
    resolver: &impl WorkPlaneExtendedResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let plane = base.clone().frame(resolver)?;
    let line = edge.resolve(resolver)?;
    plane
        .at_angle_about_axis(line.origin(), line.direction(), angle.resolve(parameters)?)
        .map_err(WorkPlaneError::Frame)
}

fn midplane_between(
    first: SketchPlane,
    second: SketchPlane,
) -> Result<SketchPlane, WorkPlaneError> {
    let (n1, n2) = (first.normal(), second.normal());
    let dot = dot3(n1, n2);
    if dot.abs() >= 1.0 - crate::tolerances::CONFUSION_TOL {
        return parallel_midplane(first, second, n1);
    }
    intersecting_midplane(first, second, dot)
}

fn parallel_midplane(
    first: SketchPlane,
    second: SketchPlane,
    n1: [f64; 3],
) -> Result<SketchPlane, WorkPlaneError> {
    let (o1, o2) = (first.recipe().origin, second.recipe().origin);
    if dot3(point_difference(o1, o2), n1).abs() <= crate::tolerances::DIRECTION_TOL {
        return Err(WorkPlaneError::Frame(SketchError::Definition(
            "midplane references: expected two distinct parallel planes".into(),
        )));
    }
    let mut recipe = first.recipe();
    recipe.origin = std::array::from_fn(|i| 0.5 * (o1[i] + o2[i]));
    SketchPlane::from_recipe(recipe, first.options()).map_err(WorkPlaneError::Frame)
}

fn intersecting_midplane(
    first: SketchPlane,
    second: SketchPlane,
    dot: f64,
) -> Result<SketchPlane, WorkPlaneError> {
    let (n1, n2) = (first.normal(), second.normal());
    let (o1, o2) = (first.recipe().origin, second.recipe().origin);
    let line_dir = normalize_direction(cross3(n1, n2)).map_err(WorkPlaneError::Frame)?;
    let (d1, d2, denom) = (dot3(n1, o1), dot3(n2, o2), 1.0 - dot * dot);
    let (c1, c2) = ((d1 - d2 * dot) / denom, (d2 - d1 * dot) / denom);
    let origin = std::array::from_fn(|i| c1 * n1[i] + c2 * n2[i]);
    let s = if dot >= 0.0 { 1.0 } else { -1.0 };
    let bisector = normalize_direction(std::array::from_fn(|i| n1[i] + s * n2[i]))
        .map_err(WorkPlaneError::Frame)?;
    let y = normalize_direction(cross3(bisector, line_dir)).map_err(WorkPlaneError::Frame)?;
    SketchPlane::new(origin, line_dir, y, Default::default()).map_err(WorkPlaneError::Frame)
}

fn two_coplanar_edges(
    first: WorkAxisLine,
    second: WorkAxisLine,
) -> Result<SketchPlane, WorkPlaneError> {
    let (o1, o2) = (first.origin(), second.origin());
    let (d1, d2) = (first.direction(), second.direction());
    let cross = cross3(d1, d2);
    let cross_len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    let delta = point_difference(o1, o2);
    if cross_len > crate::tolerances::CONFUSION_TOL {
        return intersecting_coplanar_edges(o1, d1, d2, cross, cross_len, delta);
    }
    parallel_coplanar_edges(o1, d1, delta)
}

fn intersecting_coplanar_edges(
    o1: [f64; 3],
    d1: [f64; 3],
    d2: [f64; 3],
    cross: [f64; 3],
    cross_len: f64,
    delta: [f64; 3],
) -> Result<SketchPlane, WorkPlaneError> {
    let skew = dot3(delta, cross.map(|v| v / cross_len)).abs();
    if skew > crate::tolerances::COARSE_SOLVER_TOL {
        return Err(WorkPlaneError::Frame(SketchError::Definition(format!(
            "two coplanar edges skew distance {skew}: expected coplanar straight edges"
        ))));
    }
    SketchPlane::from_axis_directions(o1, d1, d2, SketchPlaneOptions::default())
        .map_err(WorkPlaneError::Frame)
}

fn parallel_coplanar_edges(
    o1: [f64; 3],
    d1: [f64; 3],
    delta: [f64; 3],
) -> Result<SketchPlane, WorkPlaneError> {
    let proj = dot3(delta, d1);
    let perp = std::array::from_fn(|i| delta[i] - proj * d1[i]);
    let perp_dir = normalize_direction(perp).map_err(|_| {
        WorkPlaneError::Frame(SketchError::Definition(
            "two coplanar edges: expected non-collinear distinct parallel edges".into(),
        ))
    })?;
    SketchPlane::new(o1, d1, perp_dir, SketchPlaneOptions::default()).map_err(WorkPlaneError::Frame)
}

use crate::vec3::dot as dot3;

use crate::vec3::cross as cross3;
