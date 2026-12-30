// SPDX-License-Identifier: GPL-2.0-only
//! Points from the length of edges, the area of a face, and the meeting of a curve with a plane
//! or a face, and the normal of a surface at a point (#4432).
use super::{edge_normal_plane::nearest_on_edge, snapshot::PICK_TOLERANCE, *};
use crate::{
    feature::{work_axis::WorkAxisLine, work_point::intersect_plane_and_line},
    sketch::SketchPlane,
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
    vec3,
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods,
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    geom::{GeomPlane, GeomSurface},
    top_abs::Orientation,
};
use martensite_tkgeomalgo::geom_api::{IntCS, ProjectPointOnSurf};
use martensite_tkgeombase::{extrema::ExtAlgo, gprop::GProps};
use martensite_tkmath::{
    geom_abs::{CurveType, SurfaceType},
    gp::{Axis2, Axis3, Direction3, Line3, Point3},
};
use martensite_tktopalgo::{brep_gprop::BRepGProp, int_curves_face::IntCurvesFaceShapeIntersector};

type Vec3 = [f64; 3];

/// A line without ends, or an edge of a body.
#[derive(Clone)]
pub(crate) enum MeetingCurve {
    Line(WorkAxisLine),
    Edge(Shape),
}

/// A plane without a border, or a face of a body inside its edges.
#[derive(Clone)]
pub(crate) enum MeetingSurface {
    Plane(SketchPlane),
    Face(Shape),
}

impl PartKernelEvaluator<'_> {
    /// Copy the handle of a named edge.
    pub(crate) fn edge_shape(&self, body: &NamedSolid, key: &[u8]) -> Result<Shape, String> {
        body.native_edge(self.history, self.document, key).cloned()
    }

    /// Copy the handle of a named face.
    pub(crate) fn face_shape(&self, body: &NamedSolid, key: &[u8]) -> Result<Shape, String> {
        body.native_face(self.history, self.document, key).cloned()
    }
}

impl NamedSolid {
    /// True for a sphere or a torus, which have a center; example: `body.has_center(&history, guid, key)?`.
    pub(crate) fn has_center(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<bool, String> {
        let face = topods::face(self.native_face(history, document, key)?).map_err(text)?;
        let surface = BRepAdaptorSurface::with_face(&face, false).map_err(text)?;
        let kind = surface.get_type().map_err(text)?;
        Ok(matches!(kind, SurfaceType::Sphere | SurfaceType::Torus))
    }
}

/// The center of the length of all `edges`.
pub(crate) fn edges_centroid(edges: &[Shape]) -> Result<Vec3, String> {
    let mut total = GProps::new();
    for edge in edges {
        let mut length = GProps::new();
        BRepGProp::linear_properties(edge, &mut length, false, false).map_err(text)?;
        total.add(&length, 1.0).map_err(text)?;
    }
    center_of(&total, "length of the edges")
}

/// The center of the area of a face.
pub(crate) fn face_centroid(face: &Shape) -> Result<Vec3, String> {
    let mut area = GProps::new();
    BRepGProp::surface_properties(face, &mut area, false, false).map_err(text)?;
    center_of(&area, "area of the face")
}

fn center_of(properties: &GProps, what: &str) -> Result<Vec3, String> {
    let amount = properties.mass();
    if !amount.is_finite() || amount <= 0.0 {
        return Err(format!("{what} {amount}: expected more than zero"));
    }
    Ok(*properties.centre_of_mass().coordinates())
}

/// The line through `point` that is normal to the surface of a face. The surface continues past
/// the edges of the face, as the plane of a planar face does.
pub(crate) fn surface_normal_line(face: &Shape, point: Vec3) -> Result<WorkAxisLine, String> {
    let surface = BRepTool::surface(&topods::face(face).map_err(text)?).map_err(text)?;
    let [x, y, z] = point;
    let foot = ProjectPointOnSurf::with_surface(Point3::new(x, y, z), &surface, ExtAlgo::Grad);
    let foot = foot.map_err(text)?.lower_distance_parameters();
    let refuse = || format!("point {point:?}: expected one nearest point on the surface");
    let (u, v) = foot.map_err(|_| refuse())?;
    let frame = surface.d1(u, v).map_err(text)?;
    let normal = frame.d1u.crossed(frame.d1v);
    let normal = [normal.x(), normal.y(), normal.z()];
    let sides = frame.d1u.magnitude() * frame.d1v.magnitude();
    if vec3::norm(normal) <= DIRECTION_TOL * sides || sides <= DIRECTION_TOL {
        return Err(format!("{}, which has a normal", refuse()));
    }
    let is_reversed = face.orientation() == Orientation::Reversed;
    let outward = vec3::scale(normal, if is_reversed { -1.0 } else { 1.0 });
    WorkAxisLine::new(point, outward).map_err(|cause| cause.to_string())
}

/// All points where a curve meets a plane or a face, in the direction of the curve. A straight
/// edge goes on past its ends, and another edge stops there.
pub(crate) fn curve_meetings(
    curve: MeetingCurve,
    surface: &MeetingSurface,
) -> Result<Vec<Vec3>, String> {
    let curve = match curve {
        MeetingCurve::Edge(edge) => without_ends(edge)?,
        line => line,
    };
    match (curve, surface) {
        (MeetingCurve::Line(line), MeetingSurface::Plane(plane)) => {
            let point = intersect_plane_and_line(*plane, line);
            point.map(|at| vec![at]).map_err(|cause| cause.to_string())
        }
        (MeetingCurve::Line(line), MeetingSurface::Face(face)) => line_on_face(line, face),
        (MeetingCurve::Edge(edge), MeetingSurface::Plane(plane)) => edge_on_plane(&edge, plane),
        (MeetingCurve::Edge(edge), MeetingSurface::Face(face)) => edge_on_face(&edge, face),
    }
}

/// The line of a straight edge; another edge stays as it is.
fn without_ends(edge: Shape) -> Result<MeetingCurve, String> {
    let curve = adaptor(&edge)?;
    if curve.get_type().map_err(text)? != CurveType::Line {
        return Ok(MeetingCurve::Edge(edge));
    }
    let line = curve.line().map_err(text)?;
    let (at, along) = (*line.location().coordinates(), line.direction());
    let line = WorkAxisLine::new(at, *along.coordinates());
    line.map(MeetingCurve::Line)
        .map_err(|cause| cause.to_string())
}

fn line_on_face(line: WorkAxisLine, face: &Shape) -> Result<Vec<Vec3>, String> {
    let ([x, y, z], [dx, dy, dz]) = (line.origin(), line.direction());
    let along = Direction3::new(dx, dy, dz).map_err(text)?;
    let line = Line3::new(Point3::new(x, y, z), along);
    let mut hits = face_intersector(face)?;
    hits.perform_line(&line, -f64::MAX / 2.0, f64::MAX / 2.0)
        .map_err(text)?;
    hit_points(&hits)
}

fn edge_on_face(edge: &Shape, face: &Shape) -> Result<Vec<Vec3>, String> {
    let curve = adaptor(edge)?;
    let first = curve.first_parameter().map_err(text)?;
    let last = curve.last_parameter().map_err(text)?;
    let mut hits = face_intersector(face)?;
    let curve = Handle::new(curve).cast::<dyn Adaptor3dCurve>();
    hits.perform_curve(&curve, first, last).map_err(text)?;
    hit_points(&hits)
}

fn face_intersector(face: &Shape) -> Result<IntCurvesFaceShapeIntersector, String> {
    let mut hits = IntCurvesFaceShapeIntersector::new();
    hits.load(face, PICK_TOLERANCE).map_err(text)?;
    Ok(hits)
}

fn hit_points(hits: &IntCurvesFaceShapeIntersector) -> Result<Vec<Vec3>, String> {
    let points = (1..=hits.nb_pnt()).map(|index| hits.pnt(index).map(|at| *at.coordinates()));
    points.collect::<Result<_, _>>().map_err(text)
}

fn edge_on_plane(edge: &Shape, plane: &SketchPlane) -> Result<Vec<Vec3>, String> {
    let (curve, ..) = BRepTool::curve(&topods::edge(edge).map_err(text)?).map_err(text)?;
    let hits = IntCS::with_curve(&curve, &plane_surface(plane)?).map_err(text)?;
    let mut found = Vec::new();
    let bounded = adaptor(edge)?;
    for index in 1..=hits.nb_points().map_err(text)? {
        let at = *hits.point(index).map_err(text)?.coordinates();
        // The curve of the edge has no ends, thus a point can be past the end of the edge.
        let (parameter, nearest) = nearest_on_edge(&bounded, at)?;
        if vec3::dist(nearest, at) <= GEOMETRIC_COINCIDENCE_TOL {
            found.push((parameter, at));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(found.into_iter().map(|(_, at)| at).collect())
}

fn plane_surface(plane: &SketchPlane) -> Result<Handle<dyn GeomSurface>, String> {
    let ([x, y, z], [nx, ny, nz]) = (plane.recipe().origin, plane.normal());
    let normal = Direction3::new(nx, ny, nz).map_err(text)?;
    let frame = Axis2::new(Point3::new(x, y, z), normal).map_err(text)?;
    Ok(Handle::new(GeomPlane::new(Axis3::from_axis2(frame))).cast())
}

fn adaptor(edge: &Shape) -> Result<BRepAdaptorCurve, String> {
    BRepAdaptorCurve::with_edge(&topods::edge(edge).map_err(text)?).map_err(text)
}

fn text(cause: Failure) -> String {
    cause.to_string()
}

#[cfg(test)]
#[path = "work_point_queries_tests.rs"]
mod tests;
