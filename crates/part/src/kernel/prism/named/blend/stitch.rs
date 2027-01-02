// SPDX-License-Identifier: GPL-2.0-only
//! B-rep surface sewing via `BRepBuilderAPISewing` with edge-condition classification (#3918).
use super::*;
use super::{
    stitch_detach::detached,
    thicken_offset_chain::{collect_shapes, ensure_positive_solid},
};
use crate::feature::{FeatureId, stitch::ResolvedStitch};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    topexp,
    topods::{Builder, Edge, Shape, Shell, face, shell},
    toptools::{IndexedDataMapOfShapeListOfShape, IndexedMapOfShape},
};
use martensite_tkernel::message::ProgressRange;
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeSolid, BRepBuilderAPISewing},
    brep_gprop::BRepGProp,
};

/// One remaining free boundary edge after B-rep surface sewing.
#[derive(Clone, Debug, PartialEq)]
pub struct StitchFreeEdgeReport {
    pub index: usize,
    pub length_mm: f64,
    pub max_gap_mm: Option<f64>,
    pub polyline: Vec<[f64; 3]>,
}

/// Edge-condition classification produced by `BRepBuilderAPISewing`.
#[derive(Clone, Debug, PartialEq)]
pub struct StitchAnalysisReport {
    pub stitched_edge_count: usize,
    pub free_edges: Vec<StitchFreeEdgeReport>,
    pub near_tangent_edges: Vec<Vec<[f64; 3]>>,
    pub stitched_polylines: Vec<Vec<[f64; 3]>>,
    pub closed_shell: bool,
}

/// Analyze edge conditions and sew selected surface bodies with `BRepBuilderAPISewing`.
/// Example: `analyze_stitch_surfaces(&[srf1, srf2], history, guid, 0.05)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn analyze_stitch_surfaces(
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tolerance_cm: f64,
) -> Result<StitchAnalysisReport, String> {
    let shapes = collect_input_shapes(surfaces, history, document)?;
    let (_, report) = sew_surface_shapes(&shapes, tolerance_cm)?;
    Ok(report)
}

/// Sew selected surface bodies and build a named surface shell (or closed solid when requested).
pub(in crate::kernel::prism::named) fn evaluate_stitch_result(
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    input: &ResolvedStitch,
) -> Result<NamedSolid, String> {
    if surfaces.len() < 2 {
        return Err(format!(
            "stitch surfaces count {}: expected at least two surface bodies",
            surfaces.len()
        ));
    }
    let res = surfaces.first().and_then(|s| body_resolution(s));
    let shapes = collect_input_shapes(surfaces, history, document)?;
    let shapes = detached(shapes, input.options)?;
    let (tol, keep_srf) = (input.maximum_tolerance_cm, input.maintain_as_surface);
    let (stitched, _) = stitch_shapes(&shapes, tol, keep_srf)?;
    wrap_stitched_shape(history, document, feature, stitched, res)
}

fn wrap_stitched_shape(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    stitched: Shape,
    res: Option<PrismResolution>,
) -> Result<NamedSolid, String> {
    let topo = if matches!(stitched.shape_type(), Ok(ShapeEnum::Solid)) {
        BlendNamedTopology::from_derived(history, document, feature, stitched, res)?
    } else {
        BlendNamedTopology::from_stitch_shell(history, document, feature, stitched, res)?
    };
    Ok(NamedSolid::Derived(Box::new(topo)))
}

/// Sew shapes into a closed solid, or into one shell when they stay open or must stay a surface.
/// The Stitch feature and `brep.stitch` share this path so that both give the same topology.
/// Example: `stitch_shapes(&[lateral, caps], 0.01, false)?`.
pub(crate) fn stitch_shapes(
    shapes: &[Shape],
    tolerance_cm: f64,
    maintain_as_surface: bool,
) -> Result<(Shape, BRepBuilderAPISewing), String> {
    let (sewed, sewing) = perform_sewing(shapes, tolerance_cm)?;
    if !maintain_as_surface
        && is_closed_shell(&sewed)?
        && let Some(solid) = try_make_closed_solid(&sewed)
    {
        return Ok((solid, sewing));
    }
    Ok((normalize_to_shell(&sewed)?, sewing))
}

fn body_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification.as_ref().map(|c| c.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}

fn collect_input_shapes(
    surfaces: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<Vec<Shape>, String> {
    let mut shapes = Vec::with_capacity(surfaces.len());
    for surface in surfaces {
        let native = surface.native_shape(history, document)?;
        let copied = crate::kernel::checked_shape::copy_shape(native, "stitch surface input")
            .map_err(|cause| cause.to_string())?
            .shape()
            .map_err(|cause| cause.to_string())?
            .clone();
        shapes.push(copied);
    }
    Ok(shapes)
}

/// Execute `BRepBuilderAPISewing` on isolated surface copies and classify stitched/free/near-tangent edges.
pub(crate) fn sew_surface_shapes(
    shapes: &[Shape],
    tolerance_cm: f64,
) -> Result<(Shape, StitchAnalysisReport), String> {
    let (sewed, sewing) = perform_sewing(shapes, tolerance_cm)?;
    let report = classify_sewed_edges(&sewing, &sewed)?;
    Ok((sewed, report))
}

fn perform_sewing(shapes: &[Shape], tol: f64) -> Result<(Shape, BRepBuilderAPISewing), String> {
    if !tol.is_finite() || tol <= 0.0 {
        return Err(format!(
            "stitch tolerance {tol}: expected a finite positive tolerance in cm"
        ));
    }
    let mut sewing = init_sewing(shapes, tol.max(crate::tolerances::CONFUSION_TOL))?;
    sewing
        .perform(&ProgressRange::default())
        .map_err(|c| format!("stitch sewing perform: {c}"))?;
    let sewed = sewing.sewed_shape().clone();
    if sewed.is_null() || collect_shapes(&sewed, ShapeEnum::Face)?.is_empty() {
        return Err("stitch sewing produced no valid faces".into());
    }
    Ok((sewed, sewing))
}

fn init_sewing(shapes: &[Shape], eff: f64) -> Result<BRepBuilderAPISewing, String> {
    let mut sewing = BRepBuilderAPISewing::new(eff, true, true, true, false);
    for shape in shapes {
        sewing
            .add(shape)
            .map_err(|c| format!("stitch add surface: {c}"))?;
    }
    Ok(sewing)
}

fn is_seam_edge(edge: &Edge, faces: &martensite_tkernel::ncollection::List<Shape>) -> bool {
    faces
        .first()
        .and_then(|f| face(f).ok())
        .and_then(|f| BRepTool::is_closed_on_face(edge, &f).ok())
        .unwrap_or(false)
}

fn is_closed_shell(sewed: &Shape) -> Result<bool, String> {
    if !matches!(sewed.shape_type(), Ok(ShapeEnum::Shell | ShapeEnum::Solid)) {
        return Ok(false);
    }
    let mut edge_faces = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(sewed, ShapeEnum::Edge, ShapeEnum::Face, &mut edge_faces)
        .map_err(|c| c.to_string())?;
    for i in 1..=edge_faces.extent() {
        let Some((edge, faces)) = non_degenerate_edge_faces(&edge_faces, i) else {
            continue;
        };
        if count_distinct_shapes(faces) == 1 && !is_seam_edge(&edge, faces) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn non_degenerate_edge_faces(
    map: &IndexedDataMapOfShapeListOfShape,
    i: usize,
) -> Option<(Edge, &martensite_tkernel::ncollection::List<Shape>)> {
    let edge = martensite_tkbrep::topods::edge(map.find_key(i).ok()?).ok()?;
    if BRepTool::degenerated(&edge).unwrap_or(true) {
        return None;
    }
    Some((edge, map.find_from_index(i).ok()?))
}

fn classify_sewed_edges(
    sewing: &BRepBuilderAPISewing,
    sewed: &Shape,
) -> Result<StitchAnalysisReport, String> {
    let (stitched, near_tan, raw_free) = collect_classified_edges(sewed)?;
    let nb = usize::try_from(sewing.nb_contigous_edges().max(0)).unwrap_or(0);
    let free = build_free_edge_reports(&raw_free);
    let closed =
        free.is_empty() && matches!(sewed.shape_type(), Ok(ShapeEnum::Shell | ShapeEnum::Solid));
    Ok(StitchAnalysisReport {
        stitched_edge_count: stitched.len().max(nb),
        free_edges: free,
        near_tangent_edges: near_tan,
        stitched_polylines: stitched,
        closed_shell: closed,
    })
}

type ClassifiedEdges = (
    Vec<Vec<[f64; 3]>>,
    Vec<Vec<[f64; 3]>>,
    Vec<(Edge, f64, Vec<[f64; 3]>)>,
);

fn collect_classified_edges(sewed: &Shape) -> Result<ClassifiedEdges, String> {
    let mut map = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(sewed, ShapeEnum::Edge, ShapeEnum::Face, &mut map)
        .map_err(|c| c.to_string())?;
    let (mut stitched, mut near_tan, mut raw_free) = (Vec::new(), Vec::new(), Vec::new());
    for i in 1..=map.extent() {
        if let Some((e, fs)) = non_degenerate_edge_faces(&map, i) {
            classify_one_sewed_edge(e, fs, &mut stitched, &mut near_tan, &mut raw_free);
        }
    }
    Ok((stitched, near_tan, raw_free))
}

fn classify_one_sewed_edge(
    edge: Edge,
    faces: &martensite_tkernel::ncollection::List<Shape>,
    stitched: &mut Vec<Vec<[f64; 3]>>,
    near_tan: &mut Vec<Vec<[f64; 3]>>,
    raw_free: &mut Vec<(Edge, f64, Vec<[f64; 3]>)>,
) {
    let count = count_distinct_shapes(faces);
    let poly = sample_edge_polyline(&edge);
    if count >= 2 {
        if is_near_tangent_pair(&edge, faces) {
            near_tan.push(poly.clone());
        }
        stitched.push(poly);
    } else if count == 1 && !is_seam_edge(&edge, faces) {
        let len = edge_length_mm(&edge);
        raw_free.push((edge, len, poly));
    }
}

fn count_distinct_shapes(list: &martensite_tkernel::ncollection::List<Shape>) -> usize {
    let mut map = IndexedMapOfShape::default();
    for shape in list.iter() {
        map.add(shape.clone());
    }
    map.extent()
}

fn edge_length_mm(edge: &Edge) -> f64 {
    let mut props = GProps::default();
    if BRepGProp::linear_properties(edge.as_ref(), &mut props, false, false).is_ok() {
        let len = props.mass();
        if len.is_finite() && len >= 0.0 {
            return len * 10.0;
        }
    }
    0.0
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn sample_edge_polyline(edge: &Edge) -> Vec<[f64; 3]> {
    let Ok(curve) = BRepAdaptorCurve::with_edge(edge) else {
        return Vec::new();
    };
    let (Ok(first), Ok(last)) = (curve.first_parameter(), curve.last_parameter()) else {
        return Vec::new();
    };
    if !first.is_finite() || !last.is_finite() {
        return Vec::new();
    }
    let steps = 16usize;
    let mut pts = Vec::with_capacity(steps + 1);
    for idx in 0..=steps {
        let t = first + (last - first) * (idx as f64 / steps as f64);
        if let Ok(p) = curve.value(t) {
            pts.push([p.x(), p.y(), p.z()]);
        }
    }
    pts
}

fn build_free_edge_reports(raw: &[(Edge, f64, Vec<[f64; 3]>)]) -> Vec<StitchFreeEdgeReport> {
    raw.iter()
        .enumerate()
        .map(|(idx, (_, length_mm, polyline))| {
            let max_gap_mm = nearest_other_free_edge_gap_mm(idx, polyline, raw);
            StitchFreeEdgeReport {
                index: idx + 1,
                length_mm: *length_mm,
                max_gap_mm,
                polyline: polyline.clone(),
            }
        })
        .collect()
}

fn nearest_other_free_edge_gap_mm(
    current: usize,
    polyline: &[[f64; 3]],
    all: &[(Edge, f64, Vec<[f64; 3]>)],
) -> Option<f64> {
    let mid = *polyline.get(polyline.len() / 2)?;
    let best = all
        .iter()
        .enumerate()
        .filter(|&(i, (_, _, o))| i != current && !o.is_empty())
        .filter_map(|(_, (_, _, o))| o.get(o.len() / 2).map(|&m| crate::vec3::dist(mid, m)))
        .fold(f64::INFINITY, f64::min);
    best.is_finite().then_some(best * 10.0)
}

fn is_near_tangent_pair(edge: &Edge, faces: &martensite_tkernel::ncollection::List<Shape>) -> bool {
    let Some((f1, f2)) = first_two_unique_faces(faces) else {
        return false;
    };
    let (Some(n1), Some(n2)) = (face_mid_normal(edge, &f1), face_mid_normal(edge, &f2)) else {
        return false;
    };
    let deg = crate::vec3::dot(n1, n2)
        .clamp(-1.0, 1.0)
        .abs()
        .acos()
        .to_degrees();
    deg > 0.1 && deg <= 15.0
}

fn first_two_unique_faces(
    faces: &martensite_tkernel::ncollection::List<Shape>,
) -> Option<(
    martensite_tkbrep::topods::Face,
    martensite_tkbrep::topods::Face,
)> {
    let mut unique = IndexedMapOfShape::default();
    for shape in faces.iter() {
        unique.add(shape.clone());
    }
    Some((
        unique.find_key(1).and_then(face).ok()?,
        unique.find_key(2).and_then(face).ok()?,
    ))
}

fn face_mid_normal(edge: &Edge, face: &martensite_tkbrep::topods::Face) -> Option<[f64; 3]> {
    let pcurve = BRepTool::curve_on_face(edge, face).ok()?;
    let mid_t = 0.5 * (pcurve.first + pcurve.last);
    let uv = pcurve.pcurve.get()?.value(mid_t).ok()?;
    let surf = BRepTool::surface(face).ok()?;
    let geom = surf.get()?;
    let d1 = geom.d1(uv.x(), uv.y()).ok()?;
    let (du, dv) = (d1.d1u, d1.d1v);
    let n = [
        du.y() * dv.z() - du.z() * dv.y(),
        du.z() * dv.x() - du.x() * dv.z(),
        du.x() * dv.y() - du.y() * dv.x(),
    ];
    let mag = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (mag > crate::tolerances::SINGULARITY_TOL).then_some([n[0] / mag, n[1] / mag, n[2] / mag])
}

fn try_make_closed_solid(sewed: &Shape) -> Option<Shape> {
    if matches!(sewed.shape_type(), Ok(ShapeEnum::Solid)) {
        return ensure_positive_solid(sewed.clone(), "stitch solid").ok();
    }
    let sh = shell(sewed).ok()?;
    let maker = BRepBuilderAPIMakeSolid::from_shell(&sh).ok()?;
    let solid = maker.solid().ok()?.into_shape();
    ensure_positive_solid(solid, "stitch solid").ok()
}

fn normalize_to_shell(sewed: &Shape) -> Result<Shape, String> {
    if matches!(sewed.shape_type(), Ok(ShapeEnum::Shell)) {
        return Ok(sewed.clone());
    }
    let faces = collect_shapes(sewed, ShapeEnum::Face)?;
    let mut out = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut out);
    let mut shape = out.into_shape();
    for face in &faces {
        builder
            .add(&mut shape, face)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(shape)
}
