// SPDX-License-Identifier: GPL-2.0-only
//! Body-level geometric queries, validation, tessellation, and topology inspection (#4217).
use crate::kernel::{NamedSolid, checked_shape};
use crate::vec3::{cross as cross3, dot as dot3, sub as sub3};
use crate::{history::DocumentEditHistory, identity::DocumentGuid};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::{ShapeEnum, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    bnd::{BoundingBox3, OrientedBoundingBox},
    gp::Point3,
};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib, brep_builder_api::BRepBuilderAPIMakeSolid,
    brep_check::BRepCheckAnalyzer, brep_class3d::BRepClass3dSolidClassifier, brep_gprop::BRepGProp,
};
use oblikovati_api::wire::{
    BodyRangeBoxResult, BodyShellsResult, BodyWiresResult, FaceShellInfo, FacetSetResult,
    ProblemEntityInfo, ValidateBodyResult, WireInfo,
};

mod adjacent_boundary;
mod bezier_pieces;
pub(crate) mod border_edges;
mod curvature_rate;
pub(crate) mod curve_ends;
pub(crate) mod curve_nearest;
pub(crate) mod deviation_range;
pub(crate) mod deviation_target;
#[cfg(test)]
pub(crate) use adjacent_boundary::face_outer_loop_length_cm;
mod definition_readback;
mod differential;
mod differential_helpers;
pub(crate) mod edge_length;
pub(crate) mod edge_stations;
mod entity_order;
mod evaluate;
mod evaluate_helpers;
pub(crate) mod face_curves;
mod facets;
#[cfg(test)]
pub(crate) use facets::tessellate_shape;
pub(crate) mod gap_sections;
mod geometry_readback;
#[cfg(test)]
mod hex_key_tests;
pub(crate) mod iso_curves;
pub(crate) mod locator_geometry;
pub(crate) mod nurbs_extract;
mod range_box;
pub(crate) mod sheet_sections;
mod spatial;
mod spatial_helpers;
mod strokes;
#[cfg(test)]
mod w2a_tests;
pub use definition_readback::shape_to_brep_model;
pub use differential::{
    BodyEdgeEvaluateOutput, EDGE_EVAL_CLOSEST_POINT, EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT,
    EDGE_EVAL_TANGENT, FACE_EVAL_CURVATURE, FaceCurvatureSample, FaceDifferentialOutput,
    FaceSecondDerivativeSample,
};
#[cfg(test)]
pub use differential::{
    EDGE_EVAL_SECOND_DERIVATIVE, FACE_EVAL_SECOND_DERIVATIVES, compute_surface_curvature,
    curve_curvature_and_normal,
};
pub(crate) use geometry_readback::extract_edge_geometry;
pub use geometry_readback::{BodyEdgeGeometryOutput, BodyFaceGeometryOutput};
pub(crate) use spatial::shape_distance_cm;
pub(crate) use strokes::{decode_hex_key, sample_edge_polyline};

impl NamedSolid {
    /// Compute axis-aligned, optimal, or oriented bounding box for this body.
    pub fn body_range_box(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        precise: bool,
        oriented: bool,
    ) -> Result<BodyRangeBoxResult, String> {
        let shape = self.native_shape(history, document)?;
        if oriented {
            return oriented_range_box_for(shape, self.is_surface());
        }
        let has_faces = count_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)? > 0;
        let bounds = if self.is_surface() || (precise && !has_faces) {
            range_box::surface_trimmed_aabb(shape, precise)?
        } else {
            solid_aabb(shape, precise)?
        };
        Ok(aabb_result(bounds))
    }

    /// Classify a 3D point against this body or one indexed shell.
    pub fn body_is_point_inside(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        shell_index: Option<i64>,
        point: [f64; 3],
        on_tolerance: f64,
    ) -> Result<String, String> {
        require_finite_point(point, "point")?;
        let tol = valid_positive_tol(on_tolerance);
        let shape = self.native_shape(history, document)?;
        let target = match shell_index {
            None => shape.clone(),
            Some(index) => shell_as_solid(shape, index)?,
        };
        classify_point_in_solid(&target, point, tol)
    }

    /// Validate this body's B-Rep topology and (when `check_level >= 2`) geometry.
    pub fn body_validate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        check_level: i64,
    ) -> Result<ValidateBodyResult, String> {
        let shape = self.native_shape(history, document)?;
        let (checker, is_valid) = run_brep_check(shape, check_level >= 2)?;
        if is_valid {
            return Ok(ValidateBodyResult {
                valid: true,
                problems: None,
            });
        }
        let problems = self.collect_validation_problems(history, document, &checker)?;
        Ok(ValidateBodyResult {
            valid: false,
            problems: Some(problems),
        })
    }

    fn collect_validation_problems(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        checker: &BRepCheckAnalyzer,
    ) -> Result<Vec<ProblemEntityInfo>, String> {
        let mut problems = self.collect_invalid_face_problems(history, document, checker)?;
        if problems.is_empty() {
            let body_key = hex_key(self.body_reference_key(history, document)?);
            problems.push(problem_info("body", body_key, "B-Rep validation failed"));
        }
        Ok(problems)
    }

    fn collect_invalid_face_problems(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        checker: &BRepCheckAnalyzer,
    ) -> Result<Vec<ProblemEntityInfo>, String> {
        let mut problems = Vec::new();
        for key in self.face_reference_keys(history, document)? {
            if let Ok(face) = self.native_face(history, document, &key)
                && checker.is_valid_shape(face) == Ok(false)
            {
                let msg = "invalid face geometry or topology";
                problems.push(problem_info("face", hex_key(&key), msg));
            }
        }
        Ok(problems)
    }

    /// Tessellate this body at the requested chordal tolerance.
    pub fn body_calculate_facets(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tolerance: f64,
        include_texture_map: bool,
    ) -> Result<FacetSetResult, String> {
        let shape = self.native_shape(history, document)?;
        let parallel = checked_shape::kernel_parallel_enabled();
        facets::tessellate_shape(
            shape,
            tolerance,
            parallel,
            include_texture_map,
            "body.calculateFacets",
            "body calculateFacets",
        )
    }

    /// Enumerate shells of this body with closedness, volume, bounds, and counts.
    pub fn body_shells(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BodyShellsResult, String> {
        let shape = self.native_shape(history, document)?;
        let body_key = hex_key(self.body_reference_key(history, document)?);
        let shell_base = evaluate::transient_key_offsets(self, history, document)?.shell_base;
        let shells = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?;
        let ctx = ShellInfoCtx {
            body_key: &body_key,
            shell_base,
            is_surface: self.is_surface(),
        };
        let out = collect_shell_infos(&ctx, &shells)?;
        Ok(BodyShellsResult {
            shells: (!out.is_empty()).then_some(out),
        })
    }

    /// Enumerate free wires of this body (wires not belonging to any face).
    pub fn body_wires(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BodyWiresResult, String> {
        let shape = self.native_shape(history, document)?;
        let body_key = hex_key(self.body_reference_key(history, document)?);
        let offsets = evaluate::transient_key_offsets(self, history, document)?;
        let wires = collect_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)?;
        let out: Vec<WireInfo> = wires
            .iter()
            .enumerate()
            .map(|(i, w)| build_wire_info(&body_key, offsets.wire_base, i, w))
            .collect::<Result<_, _>>()?;
        Ok(BodyWiresResult {
            wires: (!out.is_empty()).then_some(out),
        })
    }
}

fn oriented_range_box_for(shape: &Shape, is_surface: bool) -> Result<BodyRangeBoxResult, String> {
    if is_surface {
        range_box::surface_trimmed_obb(shape)
    } else {
        oriented_range_box(shape)
    }
}

fn oriented_range_box(shape: &Shape) -> Result<BodyRangeBoxResult, String> {
    let mut obb = OrientedBoundingBox::default();
    BRepBndLib::add_obb(shape, &mut obb, false, false, true)
        .map_err(|cause| format!("body rangeBox (oriented): {cause}"))?;
    Ok(range_box::obb_to_result(&obb))
}

fn solid_aabb(shape: &Shape, precise: bool) -> Result<[f64; 6], String> {
    let mut bounds = BoundingBox3::default();
    if precise {
        BRepBndLib::add_optimal(shape, &mut bounds, false, false)
            .map_err(|cause| format!("body rangeBox (precise): {cause}"))?;
    } else {
        BRepBndLib::add(shape, &mut bounds, false)
            .map_err(|cause| format!("body rangeBox: {cause}"))?;
    }
    bounds
        .get()
        .map_err(|cause| format!("body rangeBox bounds: {cause}"))
}

fn aabb_result([x_min, y_min, z_min, x_max, y_max, z_max]: [f64; 6]) -> BodyRangeBoxResult {
    BodyRangeBoxResult {
        min: Some(vec![x_min, y_min, z_min]),
        max: Some(vec![x_max, y_max, z_max]),
        ..Default::default()
    }
}

fn valid_positive_tol(on_tolerance: f64) -> f64 {
    if on_tolerance > 0.0 && on_tolerance.is_finite() {
        on_tolerance
    } else {
        crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    }
}

fn shell_as_solid(shape: &Shape, index: i64) -> Result<Shape, String> {
    let shells = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?;
    let idx = usize::try_from(index).ok().filter(|i| *i < shells.len());
    let Some(idx) = idx else {
        return Err(format!(
            "shell index {index} out of range (body has {} shells)",
            shells.len()
        ));
    };
    let shell = topods::shell(&shells[idx]).map_err(|cause| cause.to_string())?;
    let maker = BRepBuilderAPIMakeSolid::from_shell(&shell)
        .map_err(|cause| format!("shell {index} solid: {cause}"))?;
    let solid = maker
        .solid()
        .map_err(|cause| format!("shell {index} solid: {cause}"))?;
    Ok(Shape::from(solid))
}

fn classify_point_in_solid(target: &Shape, point: [f64; 3], tol: f64) -> Result<String, String> {
    let pt = Point3::new(point[0], point[1], point[2]);
    let classifier = BRepClass3dSolidClassifier::with_point(target, &pt, tol)
        .map_err(|cause| format!("body isPointInside: {cause}"))?;
    let spelling = match classifier.state() {
        State::In => "inside",
        State::On => "on",
        _ => "outside",
    };
    Ok(spelling.to_owned())
}

fn problem_info(kind: &str, key: String, issue: &str) -> ProblemEntityInfo {
    ProblemEntityInfo {
        kind: kind.into(),
        key,
        transient_key: 0,
        issue: issue.into(),
    }
}

fn run_brep_check(shape: &Shape, geom_controls: bool) -> Result<(BRepCheckAnalyzer, bool), String> {
    let parallel = checked_shape::kernel_parallel_enabled();
    let checker = BRepCheckAnalyzer::new(shape, geom_controls, parallel, true)
        .map_err(|cause| format!("body validate: {cause}"))?;
    let valid = checker
        .is_valid()
        .map_err(|cause| format!("body validate: {cause}"))?;
    Ok((checker, valid))
}

struct ShellInfoCtx<'a> {
    body_key: &'a str,
    shell_base: u64,
    is_surface: bool,
}

fn collect_shell_infos(
    ctx: &ShellInfoCtx<'_>,
    shells: &[Shape],
) -> Result<Vec<FaceShellInfo>, String> {
    shells
        .iter()
        .enumerate()
        .map(|(i, s)| build_shell_info(ctx, i, s))
        .collect()
}

fn build_shell_info(
    ctx: &ShellInfoCtx<'_>,
    i: usize,
    shell: &Shape,
) -> Result<FaceShellInfo, String> {
    let (faces, edges) = shell_entity_counts(shell)?;
    let closed = shell.closed().map_err(|c| c.to_string())?;
    let vol = shell_signed_volume(shell);
    Ok(FaceShellInfo {
        index: i as i64,
        closed,
        void: closed && vol < 0.0,
        faces,
        edges,
        volume: vol.abs(),
        range_box: shell_range_box(shell, ctx.is_surface),
        key: format!("{}:shell:{i}", ctx.body_key),
        transient_key: ctx.shell_base + (i as u64) + 1,
    })
}

fn shell_entity_counts(shell: &Shape) -> Result<(i64, i64), String> {
    let faces = count_unique_shapes(shell, ShapeEnum::Face, ShapeEnum::Shape)? as i64;
    let edges = count_unique_shapes(shell, ShapeEnum::Edge, ShapeEnum::Shape)? as i64;
    Ok((faces, edges))
}

fn shell_signed_volume(shell_shape: &Shape) -> f64 {
    let mut props = GProps::new();
    if BRepGProp::volume_properties(shell_shape, &mut props, true, false, false).is_ok() {
        let mass = props.mass();
        if mass.is_finite() { mass } else { 0.0 }
    } else {
        0.0
    }
}

fn shell_range_box(shell_shape: &Shape, is_surface: bool) -> Option<Vec<f64>> {
    if is_surface {
        return range_box::surface_trimmed_aabb(shell_shape, false)
            .ok()
            .map(|b| b.to_vec());
    }
    let mut bounds = BoundingBox3::default();
    if BRepBndLib::add(shell_shape, &mut bounds, false).is_ok() {
        bounds.get().ok().map(|b| b.to_vec())
    } else {
        None
    }
}

fn build_wire_info(
    body_key: &str,
    wire_base: u64,
    index: usize,
    wire_shape: &Shape,
) -> Result<WireInfo, String> {
    let edges = count_unique_shapes(wire_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let closed = wire_shape.closed().map_err(|cause| cause.to_string())?;
    let planar = wire_is_planar(wire_shape)?;
    Ok(WireInfo {
        index: index as i64,
        closed,
        planar,
        edges: edges as i64,
        key: format!("{body_key}:wire:{index}"),
        transient_key: wire_base + (index as u64) + 1,
    })
}

pub(crate) fn collect_unique_shapes(
    shape: &Shape,
    kind: ShapeEnum,
    avoid: ShapeEnum,
) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::new(16);
    for item in Explorer::new(shape, kind, avoid).map_err(|cause| cause.to_string())? {
        map.add(item);
    }
    let mut out = Vec::with_capacity(map.extent());
    for i in 1..=map.extent() {
        if let Ok(s) = map.find_key(i) {
            out.push(s.clone());
        }
    }
    Ok(out)
}

pub(crate) fn count_unique_shapes(
    shape: &Shape,
    kind: ShapeEnum,
    avoid: ShapeEnum,
) -> Result<usize, String> {
    Ok(collect_unique_shapes(shape, kind, avoid)?.len())
}

fn wire_is_planar(wire: &Shape) -> Result<bool, String> {
    let pts = wire_vertex_points(wire)?;
    if pts.len() <= 3 {
        return Ok(true);
    }
    let Some(n) = first_noncollinear_normal(&pts) else {
        return Ok(true);
    };
    Ok(pts
        .iter()
        .all(|&p| dot3(sub3(p, pts[0]), n).abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL))
}

fn wire_vertex_points(wire: &Shape) -> Result<Vec<[f64; 3]>, String> {
    let vertices = collect_unique_shapes(wire, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    let mut pts = Vec::with_capacity(vertices.len());
    for v_shape in &vertices {
        let v = topods::vertex(v_shape).map_err(|cause| cause.to_string())?;
        let p = BRepTool::pnt(&v).map_err(|cause| cause.to_string())?;
        pts.push([p.x(), p.y(), p.z()]);
    }
    Ok(pts)
}

fn first_noncollinear_normal(pts: &[[f64; 3]]) -> Option<[f64; 3]> {
    let p0 = pts[0];
    for i in 1..pts.len() {
        let a = sub3(pts[i], p0);
        for &pj in &pts[(i + 1)..] {
            let n = cross3(a, sub3(pj, p0));
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len > crate::tolerances::DIRECTION_TOL {
                return Some([n[0] / len, n[1] / len, n[2] / len]);
            }
        }
    }
    None
}

pub(crate) fn require_finite_point(p: [f64; 3], label: &str) -> Result<(), String> {
    if p.iter().any(|v| !v.is_finite()) {
        return Err(format!("{label} {p:?}: expected three finite coordinates"));
    }
    Ok(())
}

/// Encode raw reference key bytes as a lowercase hexadecimal string.
pub(crate) fn hex_key(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    // The reply for a large mesh has millions of keys, thus the digits go directly to their places.
    let mut digits = vec![0; bytes.len() * 2];
    for (pair, byte) in digits.chunks_exact_mut(2).zip(bytes) {
        pair[0] = HEX[usize::from(*byte >> 4)];
        pair[1] = HEX[usize::from(*byte & 0x0f)];
    }
    String::from_utf8(digits).expect("hexadecimal digits are ASCII")
}
