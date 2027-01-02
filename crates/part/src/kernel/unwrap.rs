// SPDX-License-Identifier: GPL-2.0-only
//! Certified Unwrap evaluation: unfold one developable face into an oriented planar surface.
//!
//! The parameters of a plane are lengths, and those of a cylinder are an angle and a length. So
//! a straight edge in parameters is a straight edge of the flat pattern, and the pattern is exact.
//! A face that this rule does not fit is refused; an approximate pattern is not made.
use crate::feature::{
    FeatureId,
    part::PartFeatureFailure,
    unwrap::{ResolvedUnwrap, UnwrapAlignment},
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
    body_queries::nurbs_extract::extract_edge_pcurve,
    unwrap_chain::{FlatFace, UnwrapEdge, edge_endpoints_3d, layout_chain},
};
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    brep_tools::{WireExplorer, outer_wire},
    topexp::Explorer,
    topods::{self, Builder, Edge, Face, Shape, Shell},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dSurface,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::{bnd::BoundingBox3, geom_abs::SurfaceType, gp::Point3};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon},
};

/// The free space between the source body and its flat pattern.
const PATTERN_GAP_CM: f64 = 0.5;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate an Unwrap feature against a live target solid, producing a planar Surface body.
    pub(crate) fn evaluate_named_unwrap(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedUnwrap<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        use EvaluationFailureKind::InvalidReference;
        let (h, d) = (self.history, self.document);
        let shell = self.build_unwrap_shell(feature, body, &input)?;
        BlendNamedTopology::from_unwrap_shell(h, d, feature, shell, None)
            .map(|t| NamedSolid::Derived(Box::new(t)))
            .map_err(|c| unwrap_err(feature, InvalidReference, c))
    }

    fn build_unwrap_shell(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedUnwrap<'_>,
    ) -> Result<Shape, PartFeatureFailure<EvaluationFailure>> {
        use EvaluationFailureKind::InvalidResult;
        let keys = unwrap_face_keys(input).map_err(|c| unwrap_err(feature, InvalidResult, c))?;
        let flat_faces = self.collect_flat_faces(feature, body, keys)?;
        let src = body
            .native_shape(self.history, self.document)
            .map_err(|c| unwrap_err(feature, InvalidResult, c))?;
        let origin = pattern_origin(src).map_err(|c| unwrap_err(feature, InvalidResult, c))?;
        let outlines = layout_chain(flat_faces, PATTERN_GAP_CM);
        planar_shell(&outlines, origin, input.alignment)
            .map_err(|c| unwrap_err(feature, InvalidResult, c))
    }

    fn collect_flat_faces(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        keys: &[Vec<u8>],
    ) -> Result<Vec<FlatFace>, PartFeatureFailure<EvaluationFailure>> {
        use EvaluationFailureKind::{InvalidReference, InvalidResult};
        keys.iter()
            .map(|key| {
                let face = body
                    .native_face(self.history, self.document, key)
                    .map_err(|c| {
                        unwrap_err(feature, InvalidReference, format!("unwrap face: {c}"))
                    })?;
                flat_face(face).map_err(|c| unwrap_err(feature, InvalidResult, c))
            })
            .collect()
    }
}

fn unwrap_err(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

fn unwrap_face_keys<'a>(input: &ResolvedUnwrap<'a>) -> Result<&'a [Vec<u8>], String> {
    if let Some(option) = input.unsupported_option {
        return Err(format!("unwrap {option}: this option is not available"));
    }
    if input.faces.is_empty() {
        return Err("unwrap of 0 faces: expected at least one face".into());
    }
    Ok(input.faces)
}

/// The boundary edges of one face in its flat pattern, seen from outside of the body.
fn flat_face(shape: &Shape) -> Result<FlatFace, String> {
    let face = topods::face(shape).map_err(text)?;
    let [u_scale, v_scale] = parameter_lengths(&face)?;
    require_no_holes(&face)?;
    let wire = outer_wire(&face).map_err(text)?;
    let mut explorer = WireExplorer::with_wire_on_face(&wire, &face).map_err(text)?;
    let mut edges = Vec::new();
    while explorer.more() {
        let edge = explorer.current();
        let ends = straight_edge(edge, &face)?;
        let p2d = ends.map(|[u, v]| [u * u_scale, v * v_scale]);
        let p3d = edge_endpoints_3d(edge)?;
        edges.push(UnwrapEdge { p2d, p3d });
        explorer.next().map_err(text)?;
    }
    let segs: Vec<[[f64; 2]; 2]> = edges.iter().map(|e| e.p2d).collect();
    closed_outline(&segs)?;
    Ok(FlatFace { edges })
}

/// The length of one unit of each parameter. The sign of the first one shows the outside.
fn parameter_lengths(face: &Face) -> Result<[f64; 2], String> {
    let surface = BRepAdaptorSurface::with_face(face, false).map_err(text)?;
    let (u_len, direct) = match surface.get_type().map_err(text)? {
        SurfaceType::Plane => (1.0, surface.plane().and_then(|p| p.direct()).map_err(text)?),
        SurfaceType::Cylinder => {
            let cyl = surface.cylinder().map_err(text)?;
            (cyl.radius(), cyl.direct().map_err(text)?)
        }
        other => {
            return Err(format!(
                "unwrap of a {other:?} face: expected a planar or cylindrical face, which unfolds without distortion"
            ));
        }
    };
    let outside = direct == (face.orientation() != Orientation::Reversed);
    Ok([if outside { u_len } else { -u_len }, 1.0])
}

fn require_no_holes(face: &Face) -> Result<(), String> {
    let wires = Explorer::new(face, ShapeEnum::Wire, ShapeEnum::Shape).map_err(text)?;
    match wires.count() {
        1 => Ok(()),
        count => Err(format!(
            "unwrap of a face with {count} boundary loops: expected one loop, without holes"
        )),
    }
}

/// The start and the end of an edge in parameters, in the direction of the wire.
fn straight_edge(edge: &Edge, face: &Face) -> Result<[[f64; 2]; 2], String> {
    let curve = extract_edge_pcurve(edge, face)
        .ok_or("unwrap edge: expected a boundary curve in the parameters of the face")?;
    let poles: Vec<_> = curve.poles.iter().map(|p| [p.x, p.y]).collect();
    let (Some(&start), Some(&end)) = (poles.first(), poles.last()) else {
        return Err("unwrap edge: expected a curve with poles".into());
    };
    if poles
        .iter()
        .any(|&p| distance_to_line(p, start, end) > GEOMETRIC_COINCIDENCE_TOL)
    {
        return Err("unwrap of a face with a curved outline: expected edges that are straight in the flat pattern".into());
    }
    Ok(if edge.orientation() == Orientation::Reversed {
        [end, start]
    } else {
        [start, end]
    })
}

fn distance_to_line(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let along = [end[0] - start[0], end[1] - start[1]];
    let offset = [point[0] - start[0], point[1] - start[1]];
    let length = along[0].hypot(along[1]);
    if length <= GEOMETRIC_COINCIDENCE_TOL {
        return offset[0].hypot(offset[1]);
    }
    ((along[0] * offset[1] - along[1] * offset[0]) / length).abs()
}

fn closed_outline(edges: &[[[f64; 2]; 2]]) -> Result<Vec<[f64; 2]>, String> {
    for (index, [_, end]) in edges.iter().enumerate() {
        let [next, _] = edges[(index + 1) % edges.len()];
        let gap = (next[0] - end[0]).hypot(next[1] - end[1]);
        if gap > GEOMETRIC_COINCIDENCE_TOL {
            return Err(format!(
                "unwrap outline has a gap of {gap} cm after edge {index}: expected a closed loop"
            ));
        }
    }
    match edges.len() {
        0..=2 => Err(format!(
            "unwrap outline of {} edges: expected three or more",
            edges.len()
        )),
        _ => Ok(edges.iter().map(|[start, _]| *start).collect()),
    }
}

/// The pattern is beside the source body, so that it does not hide the body.
fn pattern_origin(source: &Shape) -> Result<[f64; 3], String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(source, &mut bounds, false, false).map_err(text)?;
    let [_, y_min, z_min, x_max, _, _] = bounds.get().map_err(text)?;
    Ok([x_max + PATTERN_GAP_CM, y_min, z_min])
}

fn unwrap_axes(alignment: UnwrapAlignment) -> ([f64; 3], [f64; 3]) {
    match alignment {
        UnwrapAlignment::OriginXY => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        UnwrapAlignment::OriginXZ => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        UnwrapAlignment::OriginYZ => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        UnwrapAlignment::FlippedXY => ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
    }
}

fn planar_shell(
    outlines: &[Vec<[f64; 2]>],
    origin: [f64; 3],
    alignment: UnwrapAlignment,
) -> Result<Shape, String> {
    let (u, v) = unwrap_axes(alignment);
    let all = outlines.iter().flatten();
    let u_min = all.clone().map(|c| c[0]).fold(f64::MAX, f64::min);
    let v_min = all.map(|c| c[1]).fold(f64::MAX, f64::min);
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    for outline in outlines {
        let face = make_planar_face(outline, origin, (u, v), [u_min, v_min])?;
        Builder.add(&mut shape, &face).map_err(text)?;
    }
    Ok(shape)
}

fn make_planar_face(
    outline: &[[f64; 2]],
    origin: [f64; 3],
    (u, v): ([f64; 3], [f64; 3]),
    [u_min, v_min]: [f64; 2],
) -> Result<Shape, String> {
    let mut polygon = BRepBuilderAPIMakePolygon::new();
    for c in outline {
        let [x, y, z] =
            std::array::from_fn(|a| origin[a] + u[a] * (c[0] - u_min) + v[a] * (c[1] - v_min));
        polygon.add_point(Point3::new(x, y, z)).map_err(text)?;
    }
    polygon.close().map_err(text)?;
    let maker =
        BRepBuilderAPIMakeFace::from_wire(&polygon.wire().map_err(text)?, true).map_err(text)?;
    Ok(maker.face().map_err(text)?.into_shape())
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}
