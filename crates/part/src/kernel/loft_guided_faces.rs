// SPDX-License-Identifier: GPL-2.0-only
//! Planar cap verification and profile-backed wall lineage for guided lofts (#4425).
use super::{NativeSection, history_failure, native};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase,
};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::ShapeEnum,
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::geom_abs::SurfaceType;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPIMakeVertex},
    brep_extrema::BRepExtremaDistShapeShape,
    brep_gprop::BRepGProp,
};
use oblikovati_sketch::SketchPlane;

const CAP_NORMAL_COS_TOL: f64 = 1.0e-4;

pub(super) struct GuidedFaceClassifier {
    planes: [SketchPlane; 2],
    tol: f64,
    pub(super) start: Option<Shape>,
    pub(super) end: Option<Shape>,
    pub(super) wall: Vec<Shape>,
}

impl GuidedFaceClassifier {
    pub(super) fn new(planes: [SketchPlane; 2], tol: f64) -> Self {
        Self {
            planes,
            tol,
            start: None,
            end: None,
            wall: Vec::new(),
        }
    }

    pub(super) fn classify(&mut self, face: Shape) {
        if self.start.is_none() && face_on_plane(&face, self.planes[0], self.tol) {
            self.start = Some(face);
        } else if self.end.is_none() && face_on_plane(&face, self.planes[1], self.tol) {
            self.end = Some(face);
        } else {
            self.wall.push(face);
        }
    }
}

pub(super) fn split_guided_faces(
    solid: &Shape,
    planes: [SketchPlane; 2],
    tol: f64,
) -> Result<([Shape; 2], Vec<Shape>), EvaluationFailure> {
    let mut cls = GuidedFaceClassifier::new(planes, tol);
    for face in collect_solid_faces(solid)? {
        cls.classify(face);
    }
    let (Some(start), Some(end)) = (cls.start, cls.end) else {
        let text = "guided loft result: expected start and end cap faces".into();
        return Err(Phase::History.refused(Kind::IncompleteHistory, Entity::Body, text));
    };
    Ok(([start, end], cls.wall))
}

fn collect_solid_faces(solid: &Shape) -> Result<Vec<Shape>, EvaluationFailure> {
    let mut explorer = Explorer::new(solid, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| native(Phase::History, "guided loft faces", cause))?;
    let mut faces = Vec::new();
    while explorer.more() {
        faces.push(explorer.current().clone());
        explorer
            .next()
            .map_err(|cause| native(Phase::History, "next guided loft face", cause))?;
    }
    Ok(faces)
}

pub(super) fn face_on_plane(face: &Shape, plane: SketchPlane, tol: f64) -> bool {
    is_coplanar_face(face, plane) && centroid_plane_distance(face, plane).is_some_and(|d| d <= tol)
}

fn is_coplanar_face(face: &Shape, plane: SketchPlane) -> bool {
    let Ok(f) = topods::face(face) else {
        return false;
    };
    let Ok(surf) = BRepAdaptorSurface::with_face(&f, false) else {
        return false;
    };
    if !matches!(surf.get_type(), Ok(SurfaceType::Plane)) {
        return false;
    }
    let Ok(pln) = surf.plane() else {
        return false;
    };
    let n = pln.axis().direction();
    let pn = plane.normal();
    (1.0 - (n.x() * pn[0] + n.y() * pn[1] + n.z() * pn[2]).abs()) <= CAP_NORMAL_COS_TOL
}

fn centroid_plane_distance(face: &Shape, plane: SketchPlane) -> Option<f64> {
    let mut props = GProps::default();
    BRepGProp::surface_properties(face, &mut props, false, false).ok()?;
    let c = props.centre_of_mass();
    let origin = plane.recipe().origin;
    let normal = plane.normal();
    let dist = (c.x() - origin[0]) * normal[0]
        + (c.y() - origin[1]) * normal[1]
        + (c.z() - origin[2]) * normal[2];
    Some(dist.abs())
}

struct WallFaceLineage {
    sources: Vec<u64>,
    start_param: f64,
    face: Shape,
}

pub(super) fn guided_wall_lineage(
    wall_faces: &[Shape],
    _caps: &[Shape; 2],
    sections: &[NativeSection],
    tol: f64,
) -> Result<Vec<(Vec<u64>, Shape)>, EvaluationFailure> {
    let mut entries = wall_faces
        .iter()
        .map(|face| resolve_wall_face_lineage(face, sections, tol))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort_by(|a, b| {
        a.sources
            .cmp(&b.sources)
            .then_with(|| a.start_param.total_cmp(&b.start_param))
    });
    Ok(entries.into_iter().map(|e| (e.sources, e.face)).collect())
}

fn resolve_wall_face_lineage(
    face: &Shape,
    sections: &[NativeSection],
    tol: f64,
) -> Result<WallFaceLineage, EvaluationFailure> {
    let edges = collect_edges(face)?;
    let matched = collect_section_matches(&edges, sections, tol)?;
    if matched.len() < 2 {
        return Err(history_failure(
            "guided loft wall face did not connect at least two section profiles",
        ));
    }
    let start_param = matched[0].2;
    let sources = matched.into_iter().flat_map(|(s, c, _)| [s, c]).collect();
    Ok(WallFaceLineage {
        sources,
        start_param,
        face: face.clone(),
    })
}

fn collect_section_matches(
    edges: &[Shape],
    sections: &[NativeSection],
    tol: f64,
) -> Result<Vec<(u64, u64, f64)>, EvaluationFailure> {
    let mut matched = Vec::new();
    for section in sections {
        if let Some((curve, param)) = match_face_to_section(edges, section, tol)? {
            matched.push((section.sketch, curve, param));
        }
    }
    Ok(matched)
}

fn collect_edges(shape: &Shape) -> Result<Vec<Shape>, EvaluationFailure> {
    let mut explorer = Explorer::new(shape, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| native(Phase::History, "guided loft edges", cause))?;
    let mut edges = Vec::new();
    while explorer.more() {
        edges.push(explorer.current().clone());
        explorer
            .next()
            .map_err(|cause| native(Phase::History, "next guided loft edge", cause))?;
    }
    Ok(edges)
}

fn match_face_to_section(
    face_edges: &[Shape],
    section: &NativeSection,
    tol: f64,
) -> Result<Option<(u64, f64)>, EvaluationFailure> {
    for edge in face_edges {
        if let Some(found) = exact_same_section_curve(edge, section) {
            return Ok(Some(found));
        }
    }
    for edge in face_edges {
        if let Some(found) = contained_section_curve(edge, section, tol)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn exact_same_section_curve(edge: &Shape, section: &NativeSection) -> Option<(u64, f64)> {
    section
        .path
        .edges
        .iter()
        .find(|(_, src)| src.as_ref().is_same(edge))
        .map(|(curve, _)| (curve.0, 0.0))
}

fn contained_section_curve(
    edge: &Shape,
    section: &NativeSection,
    tol: f64,
) -> Result<Option<(u64, f64)>, EvaluationFailure> {
    let samples = edge_sample_vertices(edge)?;
    for (curve, src_edge) in &section.path.edges {
        if let Some(param) = all_samples_on_edge(&samples, src_edge.as_ref(), tol)? {
            return Ok(Some((curve.0, param)));
        }
    }
    Ok(None)
}

fn all_samples_on_edge(
    samples: &[Shape; 3],
    src_edge: &Shape,
    tol: f64,
) -> Result<Option<f64>, EvaluationFailure> {
    let (d0, _) = vertex_edge_distance(&samples[0], src_edge)?;
    if d0 > tol {
        return Ok(None);
    }
    let (d1, param) = vertex_edge_distance(&samples[1], src_edge)?;
    if d1 > tol {
        return Ok(None);
    }
    let (d2, _) = vertex_edge_distance(&samples[2], src_edge)?;
    Ok((d2 <= tol).then_some(param))
}

fn edge_sample_vertices(edge: &Shape) -> Result<[Shape; 3], EvaluationFailure> {
    let err = |ctx, cause| native(Phase::History, ctx, cause);
    let edge_ref = topods::edge(edge).map_err(|c| err("wall section edge", c))?;
    let curve = BRepAdaptorCurve::with_edge(&edge_ref).map_err(|c| err("wall section curve", c))?;
    let first = curve
        .first_parameter()
        .map_err(|c| err("wall section first", c))?;
    let last = curve
        .last_parameter()
        .map_err(|c| err("wall section last", c))?;
    let params = [first, 0.5 * (first + last), last];
    Ok([
        curve_vertex(&curve, params[0])?,
        curve_vertex(&curve, params[1])?,
        curve_vertex(&curve, params[2])?,
    ])
}

fn curve_vertex(curve: &BRepAdaptorCurve, t: f64) -> Result<Shape, EvaluationFailure> {
    let err = |ctx, cause| native(Phase::History, ctx, cause);
    let pt = curve.value(t).map_err(|c| err("wall section sample", c))?;
    let mut maker =
        BRepBuilderAPIMakeVertex::new(pt).map_err(|c| err("wall section sample vertex", c))?;
    Ok(maker
        .shape()
        .map_err(|c| err("wall section sample shape", c))?
        .clone())
}

fn vertex_edge_distance(probe: &Shape, edge: &Shape) -> Result<(f64, f64), EvaluationFailure> {
    let ext = BRepExtremaDistShapeShape::with_shapes(probe, edge, Default::default())
        .map_err(|cause| native(Phase::History, "section curve distance", cause))?;
    let dist = ext
        .value()
        .map_err(|cause| native(Phase::History, "section curve extrema", cause))?;
    let param = ext.par_on_edge_s2(1).unwrap_or(0.0);
    Ok((dist, param))
}
