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
    NamedSolid, body_queries::nurbs_extract::extract_edge_pcurve,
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
        use EvaluationFailureKind::{InvalidReference, InvalidResult};
        let failure = |kind, message| {
            crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(
                feature, kind, message,
            )
        };
        let key = only_face(&input).map_err(|cause| failure(InvalidResult, cause))?;
        let face = body
            .native_face(self.history, self.document, key)
            .map_err(|cause| failure(InvalidReference, format!("unwrap face: {cause}")))?;
        let source = body
            .native_shape(self.history, self.document)
            .map_err(|cause| failure(InvalidResult, cause))?;
        let shell = flat_pattern(face)
            .and_then(|outline| planar_shell(&outline, pattern_origin(source)?, input.alignment))
            .map_err(|cause| failure(InvalidResult, cause))?;
        let (history, document) = (self.history, self.document);
        BlendNamedTopology::from_unwrap_shell(history, document, feature, shell, None)
            .map(|topology| NamedSolid::Derived(Box::new(topology)))
            .map_err(|cause| failure(InvalidReference, cause))
    }
}

fn only_face<'a>(input: &ResolvedUnwrap<'a>) -> Result<&'a [u8], String> {
    if let Some(option) = input.unsupported_option {
        return Err(format!("unwrap {option}: this option is not available"));
    }
    match input.faces {
        [only] => Ok(only),
        faces => Err(format!(
            "unwrap of {} faces: expected one face",
            faces.len()
        )),
    }
}

/// The corners of the flat pattern, seen from outside of the body.
fn flat_pattern(shape: &Shape) -> Result<Vec<[f64; 2]>, String> {
    let face = topods::face(shape).map_err(text)?;
    let [u_scale, v_scale] = parameter_lengths(&face)?;
    require_no_holes(&face)?;
    let wire = outer_wire(&face).map_err(text)?;
    let mut explorer = WireExplorer::with_wire_on_face(&wire, &face).map_err(text)?;
    let mut edges = Vec::new();
    while explorer.more() {
        let ends = straight_edge(explorer.current(), &face)?;
        edges.push(ends.map(|[u, v]| [u * u_scale, v * v_scale]));
        explorer.next().map_err(text)?;
    }
    closed_outline(&edges)
}

/// The length of one unit of each parameter. The sign of the first one shows the outside.
fn parameter_lengths(face: &Face) -> Result<[f64; 2], String> {
    let surface = BRepAdaptorSurface::with_face(face, false).map_err(text)?;
    let (u_length, is_direct) = match surface.get_type().map_err(text)? {
        SurfaceType::Plane => (
            1.0,
            surface
                .plane()
                .and_then(|plane| plane.direct())
                .map_err(text)?,
        ),
        SurfaceType::Cylinder => {
            let cylinder = surface.cylinder().map_err(text)?;
            (cylinder.radius(), cylinder.direct().map_err(text)?)
        }
        other => {
            let expected = "a planar or cylindrical face, which unfolds without distortion";
            return Err(format!("unwrap of a {other:?} face: expected {expected}"));
        }
    };
    let is_outside = is_direct == (face.orientation() != Orientation::Reversed);
    Ok([if is_outside { u_length } else { -u_length }, 1.0])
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
    let poles: Vec<[f64; 2]> = curve.poles.iter().map(|pole| [pole.x, pole.y]).collect();
    let (Some(&start), Some(&end)) = (poles.first(), poles.last()) else {
        return Err("unwrap edge: expected a curve with poles".into());
    };
    // A curve is in the hull of its poles; poles on one line prove a straight edge.
    if poles
        .iter()
        .any(|&pole| distance_to_line(pole, start, end) > GEOMETRIC_COINCIDENCE_TOL)
    {
        let expected = "edges that are straight in the flat pattern";
        return Err(format!(
            "unwrap of a face with a curved outline: expected {expected}"
        ));
    }
    match edge.orientation() {
        Orientation::Reversed => Ok([end, start]),
        _ => Ok([start, end]),
    }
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

fn planar_shell(
    outline: &[[f64; 2]],
    origin: [f64; 3],
    alignment: UnwrapAlignment,
) -> Result<Shape, String> {
    let (u, v) = match alignment {
        UnwrapAlignment::OriginXY => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        UnwrapAlignment::OriginXZ => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        UnwrapAlignment::OriginYZ => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        UnwrapAlignment::FlippedXY => ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
    };
    let least = |axis: usize| {
        outline
            .iter()
            .map(|corner| corner[axis])
            .fold(f64::MAX, f64::min)
    };
    let (u_min, v_min) = (least(0), least(1));
    let mut polygon = BRepBuilderAPIMakePolygon::new();
    for corner in outline {
        let (du, dv) = (corner[0] - u_min, corner[1] - v_min);
        let [x, y, z] = std::array::from_fn(|axis| origin[axis] + u[axis] * du + v[axis] * dv);
        polygon.add_point(Point3::new(x, y, z)).map_err(text)?;
    }
    polygon.close().map_err(text)?;
    let wire = polygon.wire().map_err(text)?;
    let maker = BRepBuilderAPIMakeFace::from_wire(&wire, true).map_err(text)?;
    shell_of(&maker.face().map_err(text)?.into_shape())
}

fn shell_of(face: &Shape) -> Result<Shape, String> {
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    Builder.add(&mut shape, face).map_err(text)?;
    Ok(shape)
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}
