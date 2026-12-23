// SPDX-License-Identifier: GPL-2.0-only
//! Body-level geometric queries, validation, tessellation, and topology inspection (#4217).
use crate::kernel::{NamedSolid, checked_shape};
use crate::{history::DocumentEditHistory, identity::DocumentGuid};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    bnd::{BoundingBox3, OrientedBoundingBox},
    gp::Point3,
    poly::mesh_purpose,
};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPIMakeSolid},
    brep_check::BRepCheckAnalyzer,
    brep_class3d::BRepClass3dSolidClassifier,
    brep_gprop::BRepGProp,
    brep_lib::BRepLibToolTriangulatedShape,
};
use oblikovati_api::wire::{
    BodyRangeBoxResult, BodyShellsResult, BodyWiresResult, FaceShellInfo, FacetSetResult,
    ProblemEntityInfo, ValidateBodyResult, WireInfo,
};

mod adjacent_boundary;
#[cfg(test)]
pub(crate) use adjacent_boundary::face_outer_loop_length_cm;
mod definition_readback;
mod differential;
mod entity_order;
mod evaluate;
pub(crate) mod face_curves;
mod geometry_readback;
pub(crate) mod nurbs_extract;
mod range_box;
mod spatial;
mod strokes;
#[cfg(test)]
mod w2a_tests;
pub use definition_readback::shape_to_brep_model;
pub(crate) use differential::project_point_on_curve;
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
            return if self.is_surface() {
                range_box::surface_trimmed_obb(shape)
            } else {
                oriented_range_box(shape)
            };
        }
        let has_faces = count_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)? > 0;
        if self.is_surface() || (precise && !has_faces) {
            let [x_min, y_min, z_min, x_max, y_max, z_max] =
                range_box::surface_trimmed_aabb(shape, precise)?;
            return Ok(BodyRangeBoxResult {
                min: Some(vec![x_min, y_min, z_min]),
                max: Some(vec![x_max, y_max, z_max]),
                ..Default::default()
            });
        }
        let mut bounds = BoundingBox3::default();
        if precise {
            BRepBndLib::add_optimal(shape, &mut bounds, false, false)
                .map_err(|cause| format!("body rangeBox (precise): {cause}"))?;
        } else {
            BRepBndLib::add(shape, &mut bounds, false)
                .map_err(|cause| format!("body rangeBox: {cause}"))?;
        }
        let [x_min, y_min, z_min, x_max, y_max, z_max] = bounds
            .get()
            .map_err(|cause| format!("body rangeBox bounds: {cause}"))?;
        Ok(BodyRangeBoxResult {
            min: Some(vec![x_min, y_min, z_min]),
            max: Some(vec![x_max, y_max, z_max]),
            ..Default::default()
        })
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
        let tol = if on_tolerance > 0.0 && on_tolerance.is_finite() {
            on_tolerance
        } else {
            crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        };
        let shape = self.native_shape(history, document)?;
        let target = match shell_index {
            None => shape.clone(),
            Some(index) => {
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
                Shape::from(
                    maker
                        .solid()
                        .map_err(|cause| format!("shell {index} solid: {cause}"))?,
                )
            }
        };
        let pt = Point3::new(point[0], point[1], point[2]);
        let classifier = BRepClass3dSolidClassifier::with_point(&target, &pt, tol)
            .map_err(|cause| format!("body isPointInside: {cause}"))?;
        let spelling = match classifier.state() {
            State::In => "inside",
            State::On => "on",
            _ => "outside",
        };
        Ok(spelling.to_owned())
    }

    /// Validate this body's B-Rep topology and (when `check_level >= 2`) geometry.
    pub fn body_validate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        check_level: i64,
    ) -> Result<ValidateBodyResult, String> {
        let shape = self.native_shape(history, document)?;
        let geom_controls = check_level >= 2;
        let parallel = checked_shape::kernel_parallel_enabled();
        let checker = BRepCheckAnalyzer::new(shape, geom_controls, parallel, true)
            .map_err(|cause| format!("body validate: {cause}"))?;
        let valid = checker
            .is_valid()
            .map_err(|cause| format!("body validate: {cause}"))?;
        if valid {
            return Ok(ValidateBodyResult {
                valid: true,
                problems: None,
            });
        }
        let body_key = hex_key(self.body_reference_key(history, document)?);
        let mut problems = Vec::new();
        for key in self.face_reference_keys(history, document)? {
            if let Ok(face) = self.native_face(history, document, &key)
                && checker.is_valid_shape(face) == Ok(false)
            {
                problems.push(ProblemEntityInfo {
                    kind: "face".into(),
                    key: hex_key(&key),
                    transient_key: 0,
                    issue: "invalid face geometry or topology".into(),
                });
            }
        }
        if problems.is_empty() {
            problems.push(ProblemEntityInfo {
                kind: "body".into(),
                key: body_key,
                transient_key: 0,
                issue: "B-Rep validation failed".into(),
            });
        }
        Ok(ValidateBodyResult {
            valid: false,
            problems: Some(problems),
        })
    }

    /// Tessellate this body at the requested chordal tolerance.
    pub fn body_calculate_facets(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tolerance: f64,
        include_texture_map: bool,
    ) -> Result<FacetSetResult, String> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(format!(
                "facet tolerance {tolerance}: expected a finite positive length"
            ));
        }
        let shape = self.native_shape(history, document)?;
        let mut copier = checked_shape::copy_shape(shape, "body.calculateFacets")
            .map_err(|cause| cause.to_string())?;
        let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
        let parallel = checked_shape::kernel_parallel_enabled();
        let mesher = BRepMeshIncrementalMesh::with_shape(&copied, tolerance, false, 0.5, parallel)
            .map_err(|cause| format!("body calculateFacets: {cause}"))?;
        if !mesher.is_done() {
            return Err("body calculateFacets: meshing did not complete".into());
        }
        extract_facets(&copied, include_texture_map)
    }

    /// Enumerate shells of this body with closedness, volume, bounds, and counts.
    pub fn body_shells(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BodyShellsResult, String> {
        let shape = self.native_shape(history, document)?;
        let body_key = hex_key(self.body_reference_key(history, document)?);
        let offsets = evaluate::transient_key_offsets(self, history, document)?;
        let shells = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?;
        let mut out = Vec::with_capacity(shells.len());
        for (index, shell_shape) in shells.iter().enumerate() {
            let faces = count_unique_shapes(shell_shape, ShapeEnum::Face, ShapeEnum::Shape)?;
            let edges = count_unique_shapes(shell_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
            let closed = shell_shape.closed().map_err(|cause| cause.to_string())?;
            let mut props = GProps::new();
            let signed_vol = if BRepGProp::volume_properties(
                shell_shape,
                &mut props,
                true,
                false,
                false,
            )
            .is_ok()
            {
                let mass = props.mass();
                if mass.is_finite() { mass } else { 0.0 }
            } else {
                0.0
            };
            let range_box = if self.is_surface() {
                range_box::surface_trimmed_aabb(shell_shape, false)
                    .ok()
                    .map(|b| b.to_vec())
            } else {
                let mut bounds = BoundingBox3::default();
                if BRepBndLib::add(shell_shape, &mut bounds, false).is_ok() {
                    bounds.get().ok().map(|b| b.to_vec())
                } else {
                    None
                }
            };
            out.push(FaceShellInfo {
                index: index as i64,
                closed,
                void: closed && signed_vol < 0.0,
                faces: faces as i64,
                edges: edges as i64,
                volume: signed_vol.abs(),
                range_box,
                key: format!("{body_key}:shell:{index}"),
                transient_key: offsets.shell_base + (index as u64) + 1,
            });
        }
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
        let mut out = Vec::with_capacity(wires.len());
        for (index, wire_shape) in wires.iter().enumerate() {
            let edges = count_unique_shapes(wire_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
            let closed = wire_shape.closed().map_err(|cause| cause.to_string())?;
            let planar = wire_is_planar(wire_shape)?;
            out.push(WireInfo {
                index: index as i64,
                closed,
                planar,
                edges: edges as i64,
                key: format!("{body_key}:wire:{index}"),
                transient_key: offsets.wire_base + (index as u64) + 1,
            });
        }
        Ok(BodyWiresResult {
            wires: (!out.is_empty()).then_some(out),
        })
    }
}

fn oriented_range_box(shape: &Shape) -> Result<BodyRangeBoxResult, String> {
    let mut obb = OrientedBoundingBox::default();
    BRepBndLib::add_obb(shape, &mut obb, false, false, true)
        .map_err(|cause| format!("body rangeBox (oriented): {cause}"))?;
    Ok(range_box::obb_to_result(&obb))
}

pub(crate) fn extract_facets(shape: &Shape, include_uv: bool) -> Result<FacetSetResult, String> {
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    let mut coords = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut uvs = Vec::new();
    let mut per_face = Vec::with_capacity(faces.len());

    for face_shape in &faces {
        let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        let (tri, location) = BRepTool::triangulation(&face, mesh_purpose::NONE)
            .map_err(|cause| cause.to_string())?;
        if tri.is_null() {
            per_face.push(0);
            continue;
        }
        let _ = BRepLibToolTriangulatedShape::compute_normals(&face, &tri);
        let trsf = location.transformation();
        let base_vertex = (coords.len() / 3) as i64;
        let node_count = tri.nb_nodes();
        let tri_count = tri.nb_triangles();
        let node_usize = usize::try_from(node_count).unwrap_or(0);
        let tri_usize = usize::try_from(tri_count).unwrap_or(0);
        coords.reserve(node_usize * 3);
        normals.reserve(node_usize * 3);
        indices.reserve(tri_usize * 3);
        if include_uv {
            uvs.reserve(node_usize * 2);
        }
        let reversed = face_shape.orientation() == Orientation::Reversed;
        let has_normals = tri.has_normals();
        let has_uv = include_uv && tri.has_uv_nodes();

        for i in 1..=node_count {
            let mut pt = tri.node(i).map_err(|cause| cause.to_string())?;
            pt.transform(trsf);
            coords.extend_from_slice(&[pt.x(), pt.y(), pt.z()]);
            if has_normals {
                let n = tri.normal(i).map_err(|cause| cause.to_string())?;
                let mut v = martensite_tkmath::gp::Vector3::new(n.x(), n.y(), n.z());
                v.transform(trsf);
                let sign = if reversed { -1.0 } else { 1.0 };
                normals.extend_from_slice(&[v.x() * sign, v.y() * sign, v.z() * sign]);
            } else {
                normals.extend_from_slice(&[0.0, 0.0, 1.0]);
            }
            if include_uv {
                if has_uv {
                    let uv = tri.uv_node(i).map_err(|cause| cause.to_string())?;
                    uvs.extend_from_slice(&[uv.x(), uv.y()]);
                } else {
                    uvs.extend_from_slice(&[0.0, 0.0]);
                }
            }
        }

        let mut face_index_count = 0_i64;
        for t in 1..=tri_count {
            let (a, b, c) = tri.triangle(t).map_err(|cause| cause.to_string())?.get();
            let (i1, i2, i3) = if reversed { (a, c, b) } else { (a, b, c) };
            indices.push(base_vertex + i64::from(i1 - 1));
            indices.push(base_vertex + i64::from(i2 - 1));
            indices.push(base_vertex + i64::from(i3 - 1));
            face_index_count += 3;
        }
        per_face.push(face_index_count);
    }

    let vertex_count = (coords.len() / 3) as i64;
    let facet_count = (indices.len() / 3) as i64;
    Ok(FacetSetResult {
        vertex_count,
        facet_count,
        vertex_coordinates: (!coords.is_empty()).then_some(coords),
        normal_vectors: (!normals.is_empty()).then_some(normals),
        vertex_indices: (!indices.is_empty()).then_some(indices),
        texture_coordinates: (include_uv && !uvs.is_empty()).then_some(uvs),
        index_count_per_face: (!per_face.is_empty()).then_some(per_face),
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
    let vertices = collect_unique_shapes(wire, ShapeEnum::Vertex, ShapeEnum::Shape)?;
    let mut pts = Vec::with_capacity(vertices.len());
    for v_shape in &vertices {
        let v = topods::vertex(v_shape).map_err(|cause| cause.to_string())?;
        let p = BRepTool::pnt(&v).map_err(|cause| cause.to_string())?;
        pts.push([p.x(), p.y(), p.z()]);
    }
    if pts.len() <= 3 {
        return Ok(true);
    }
    let p0 = pts[0];
    let mut normal: Option<[f64; 3]> = None;
    for i in 1..pts.len() {
        let a = sub3(pts[i], p0);
        for &pj in &pts[(i + 1)..] {
            let b = sub3(pj, p0);
            let n = cross3(a, b);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len > crate::tolerances::DIRECTION_TOL {
                normal = Some([n[0] / len, n[1] / len, n[2] / len]);
                break;
            }
        }
        if normal.is_some() {
            break;
        }
    }
    let Some(n) = normal else {
        return Ok(true);
    };
    Ok(pts
        .iter()
        .all(|&p| dot3(sub3(p, p0), n).abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL))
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
    let mut digits = vec![0_u8; bytes.len() * 2];
    for (pair, byte) in digits.as_chunks_mut::<2>().0.iter_mut().zip(bytes) {
        *pair = [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0x0f)]];
    }
    String::from_utf8(digits).expect("hexadecimal digits are ASCII")
}

use crate::vec3::sub as sub3;

use crate::vec3::cross as cross3;

use crate::vec3::dot as dot3;
