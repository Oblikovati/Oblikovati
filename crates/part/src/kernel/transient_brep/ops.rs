// SPDX-License-Identifier: GPL-2.0-only
//! Advanced transient B-Rep operations: section, deleteFaces, silhouette, offsetFaces,
//! ruledSurface, imprint, and identicalBodies (#4217).
use super::{TransientBrepRegistry, brep_stats, xyz_arg};
use crate::kernel::body_queries::{collect_unique_shapes, sample_edge_polyline};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPISection, BRepAlgoAPISplitter};
use martensite_tkbrep::{
    brep::BRepBuilder,
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Compound, Shape, Shell},
};
use martensite_tkernel::{message::ProgressRange, ncollection::List};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tkmath::{
    geom_abs::SurfaceType,
    gp::{Axis2, Circle3, Direction3, Plane3, Point3},
};
use martensite_tkoffset::brep_offset_api::{
    BRepOffsetAPIMakeOffsetShape, BRepOffsetAPIThruSections,
};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire,
};
use oblikovati_api::wire::{BrepHandleResult, BrepImprintResult, BrepWiresResult, WirePolyline};

impl TransientBrepRegistry {
    /// Intersect a transient body with a plane; adopt the resulting wires and return sampled polylines.
    pub fn section_with_plane(
        &mut self,
        source_handle: i64,
        plane_origin: Option<&[f64]>,
        plane_normal: Option<&[f64]>,
    ) -> Result<BrepWiresResult, String> {
        let origin = xyz_arg(plane_origin, "planeOrigin")?;
        let normal = xyz_arg(plane_normal, "planeNormal")?;
        let dir = Direction3::new(normal[0], normal[1], normal[2])
            .map_err(|cause| format!("brep sectionWithPlane normal: {cause}"))?;
        let plane = Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
            .map_err(|cause| format!("brep sectionWithPlane plane: {cause}"))?;
        let source = self.shape(source_handle)?.clone();
        let section = BRepAlgoAPISection::from_shape_plane(&source, plane, true)
            .map_err(|cause| format!("brep sectionWithPlane: {cause}"))?;
        let raw_shape = section.shape().to_shape();
        let (wire_shape, polylines) = assemble_wire_body(&raw_shape)?;
        let adopted = self.adopt(wire_shape)?;
        Ok(BrepWiresResult {
            handle: adopted.handle,
            wires: (!polylines.is_empty()).then_some(polylines),
        })
    }

    /// Delete (or keep only, when `keep_instead`) the named faces of a transient body in place without healing.
    pub fn delete_faces(
        &mut self,
        handle: i64,
        face_keys: &[String],
        keep_instead: bool,
    ) -> Result<BrepHandleResult, String> {
        let entry = self.entry(handle)?.clone();
        let faces = collect_unique_shapes(&entry.shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let selected = resolve_face_indices(&entry.face_keys, faces.len(), face_keys)?;

        let mut remaining_faces = Vec::new();
        let mut remaining_keys = Vec::new();
        for (idx, face) in faces.into_iter().enumerate() {
            let is_sel = selected.contains(&idx);
            let keep = if keep_instead { is_sel } else { !is_sel };
            if keep {
                remaining_faces.push(face);
                let key = entry
                    .face_keys
                    .get(idx)
                    .cloned()
                    .unwrap_or_else(|| format!("face:{idx}"));
                remaining_keys.push(key);
            }
        }
        if remaining_faces.is_empty() {
            return Err("brep deleteFaces: operation would leave zero faces".into());
        }
        let result_shape = build_shell_from_faces(&remaining_faces)?;
        let stats = brep_stats(&result_shape)?;
        self.replace_entry(handle, result_shape, remaining_keys)?;
        Ok(BrepHandleResult { handle, stats })
    }

    /// Compute silhouette wires of one face viewed along `view_direction`.
    pub fn silhouette(
        &mut self,
        source_handle: i64,
        face_key: &str,
        view_direction: Option<&[f64]>,
        include_boundary: bool,
    ) -> Result<BrepWiresResult, String> {
        let dir_raw = xyz_arg(view_direction, "viewDirection")?;
        let view_dir = normalize3(dir_raw)
            .ok_or_else(|| "brep silhouette: viewDirection must be nonzero".to_string())?;
        let entry = self.entry(source_handle)?.clone();
        let faces = collect_unique_shapes(&entry.shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let selected = resolve_face_indices(&entry.face_keys, faces.len(), &[face_key.to_owned()])?;
        let face_shape = &faces[selected[0]];

        let edges = compute_face_silhouette_edges(face_shape, view_dir, include_boundary)?;
        let compound = compound_from_shapes(&edges)?;
        let (wire_shape, polylines) = assemble_wire_body(&compound)?;
        let adopted = self.adopt(wire_shape)?;
        Ok(BrepWiresResult {
            handle: adopted.handle,
            wires: (!polylines.is_empty()).then_some(polylines),
        })
    }

    /// Offset selected faces of a source body along their surface normals into a new transient surface body.
    pub fn offset_faces(
        &mut self,
        source_handle: i64,
        face_keys: &[String],
        distance: f64,
        reverse: bool,
    ) -> Result<BrepHandleResult, String> {
        if !distance.is_finite() {
            return Err(format!(
                "brep offsetFaces distance {distance}: expected finite length"
            ));
        }
        let signed = if reverse { -distance } else { distance };
        let entry = self.entry(source_handle)?.clone();
        let faces = collect_unique_shapes(&entry.shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let selected = resolve_face_indices(&entry.face_keys, faces.len(), face_keys)?;
        let picked: Vec<Shape> = selected.iter().map(|&i| faces[i].clone()).collect();
        let picked_keys: Vec<String> = selected
            .iter()
            .map(|&i| {
                entry
                    .face_keys
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| format!("face:{i}"))
            })
            .collect();
        let input_shape = if picked.len() == 1 {
            picked[0].clone()
        } else {
            build_shell_from_faces(&picked)?
        };
        let mut maker = BRepOffsetAPIMakeOffsetShape::new();
        maker
            .perform_by_simple(&input_shape, signed)
            .map_err(|cause| format!("brep offsetFaces: {cause}"))?;
        let result = maker
            .shape()
            .map_err(|cause| format!("brep offsetFaces result: {cause}"))?
            .clone();
        self.adopt_with_keys(result, picked_keys)
    }

    /// Build a ruled surface between two wires addressed by `(handle, wire_index)`.
    pub fn ruled_surface(
        &mut self,
        handle_one: i64,
        wire_index_one: i64,
        handle_two: i64,
        wire_index_two: i64,
    ) -> Result<BrepHandleResult, String> {
        let w1 = self.resolve_wire(handle_one, wire_index_one)?;
        let w2 = self.resolve_wire(handle_two, wire_index_two)?;
        let mut thru = BRepOffsetAPIThruSections::new(
            false,
            true,
            crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        );
        thru.add_wire(&w1);
        thru.add_wire(&w2);
        thru.build(&ProgressRange::default())
            .map_err(|cause| format!("brep ruledSurface: {cause}"))?;
        let result = thru
            .shape()
            .map_err(|cause| format!("brep ruledSurface result: {cause}"))?
            .clone();
        self.adopt(result)
    }

    /// Imprint mutual intersections onto copies of two transient bodies.
    pub fn imprint(
        &mut self,
        handle_one: i64,
        handle_two: i64,
    ) -> Result<BrepImprintResult, String> {
        let shape_one = self.shape(handle_one)?.clone();
        let shape_two = self.shape(handle_two)?.clone();

        let (imprinted_one, one_faces, one_edges) = split_imprint(&shape_one, &shape_two)?;
        let (imprinted_two, two_faces, two_edges) = split_imprint(&shape_two, &shape_one)?;

        let res_one = self.adopt(imprinted_one)?;
        let res_two = self.adopt(imprinted_two)?;
        Ok(BrepImprintResult {
            handle_one: res_one.handle,
            handle_two: res_two.handle,
            one_touched_face_keys: (!one_faces.is_empty()).then_some(one_faces),
            two_touched_face_keys: (!two_faces.is_empty()).then_some(two_faces),
            one_imprinted_edge_keys: (!one_edges.is_empty()).then_some(one_edges),
            two_imprinted_edge_keys: (!two_edges.is_empty()).then_some(two_edges),
        })
    }

    fn resolve_wire(&self, handle: i64, wire_index: i64) -> Result<topods::Wire, String> {
        let shape = self.shape(handle)?;
        let mut wires = collect_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)?;
        if wires.is_empty() {
            wires = collect_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Shape)?;
        }
        let idx = usize::try_from(wire_index)
            .ok()
            .filter(|i| *i < wires.len())
            .ok_or_else(|| {
                format!(
                    "wire index {wire_index} out of range (body has {} wires)",
                    wires.len()
                )
            })?;
        topods::wire(&wires[idx])
            .map(|w| w.to_wire())
            .map_err(|cause| cause.to_string())
    }
}

fn split_imprint(blank: &Shape, tool: &Shape) -> Result<(Shape, Vec<String>, Vec<String>), String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    let mut args = List::default();
    args.append(blank.clone());
    splitter.set_arguments(&args);
    let mut tools = List::default();
    tools.append(tool.clone());
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|cause| format!("brep imprint: {cause}"))?;
    let result = splitter.shape().to_shape();

    let sec = BRepAlgoAPISection::from_shapes(blank, tool, None, true)
        .map_err(|cause| format!("brep imprint section: {cause}"))?;
    let sec_edges =
        collect_unique_shapes(&sec.shape().to_shape(), ShapeEnum::Edge, ShapeEnum::Shape)?;
    let res_faces = collect_unique_shapes(&result, ShapeEnum::Face, ShapeEnum::Shape)?;
    let res_edges = collect_unique_shapes(&result, ShapeEnum::Edge, ShapeEnum::Shape)?;

    let mut touched_faces = Vec::new();
    let mut imprinted_edges = Vec::new();
    if !sec_edges.is_empty() {
        let blank_faces = collect_unique_shapes(blank, ShapeEnum::Face, ShapeEnum::Shape)?;
        let blank_edges = collect_unique_shapes(blank, ShapeEnum::Edge, ShapeEnum::Shape)?;
        for (fi, f) in res_faces.iter().enumerate() {
            if !blank_faces.iter().any(|bf| bf.is_same(f)) {
                touched_faces.push(format!("face:{fi}"));
            }
        }
        for (ei, e) in res_edges.iter().enumerate() {
            if !blank_edges.iter().any(|be| be.is_same(e)) {
                imprinted_edges.push(format!("edge:{ei}"));
            }
        }
    }
    Ok((result, touched_faces, imprinted_edges))
}

fn compute_face_silhouette_edges(
    face_shape: &Shape,
    view_dir: [f64; 3],
    include_boundary: bool,
) -> Result<Vec<Shape>, String> {
    let mut out = Vec::new();
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
    let kind = surf.get_type().map_err(|cause| cause.to_string())?;
    match kind {
        SurfaceType::Cylinder => {
            let cyl = surf.cylinder().map_err(|cause| cause.to_string())?;
            let axis = cyl.axis().direction();
            let ax = [axis.x(), axis.y(), axis.z()];
            let perp = cross3(ax, view_dir);
            if let Some(side) = normalize3(perp) {
                let loc = cyl.location();
                let r = cyl.radius();
                let v0 = surf
                    .first_v_parameter()
                    .map_err(|cause| cause.to_string())?;
                let v1 = surf.last_v_parameter().map_err(|cause| cause.to_string())?;
                for sign in [1.0, -1.0] {
                    let p0 = Point3::new(
                        loc.x() + sign * r * side[0] + v0 * ax[0],
                        loc.y() + sign * r * side[1] + v0 * ax[1],
                        loc.z() + sign * r * side[2] + v0 * ax[2],
                    );
                    let p1 = Point3::new(
                        loc.x() + sign * r * side[0] + v1 * ax[0],
                        loc.y() + sign * r * side[1] + v1 * ax[1],
                        loc.z() + sign * r * side[2] + v1 * ax[2],
                    );
                    if let Ok(maker) = BRepBuilderAPIMakeEdge::from_points(p0, p1)
                        && let Ok(edge) = maker.edge()
                    {
                        out.push(Shape::from(edge));
                    }
                }
            }
        }
        SurfaceType::Sphere => {
            let sph = surf.sphere().map_err(|cause| cause.to_string())?;
            let dir = Direction3::new(view_dir[0], view_dir[1], view_dir[2])
                .map_err(|cause| cause.to_string())?;
            let frame = Axis2::new(sph.location(), dir).map_err(|cause| cause.to_string())?;
            let circ = Circle3::new(frame, sph.radius()).map_err(|cause| cause.to_string())?;
            let edge = BRepBuilderAPIMakeEdge::from_circ(circ)
                .map_err(|cause| cause.to_string())?
                .edge()
                .map_err(|cause| cause.to_string())?;
            out.push(Shape::from(edge));
        }
        _ => {}
    }
    if include_boundary {
        let boundary = collect_unique_shapes(face_shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
        out.extend(boundary);
    }
    Ok(out)
}

fn assemble_wire_body(shape: &Shape) -> Result<(Shape, Vec<WirePolyline>), String> {
    let edges = collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    let mut polylines = Vec::new();
    for edge_shape in &edges {
        let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
        let wire = BRepBuilderAPIMakeWire::from_edge(&edge)
            .map_err(|cause| cause.to_string())?
            .wire()
            .map_err(|cause| cause.to_string())?;
        let wire_shape = Shape::from(wire);
        let closed = wire_shape.closed().unwrap_or(false);
        builder
            .add(&mut compound, &wire_shape)
            .map_err(|cause| cause.to_string())?;
        let pts = sample_edge_polyline(edge_shape, 1e-2)?;
        if pts.len() >= 2 {
            let mut flat = Vec::with_capacity(pts.len() * 3);
            for p in &pts {
                flat.extend_from_slice(p);
            }
            let end_closed =
                closed || dist3(pts[0], pts[pts.len() - 1]) <= crate::tolerances::COARSE_SOLVER_TOL;
            polylines.push(WirePolyline {
                points: Some(flat),
                closed: end_closed,
            });
        }
    }
    Ok((Shape::from(compound), polylines))
}

fn build_shell_from_faces(faces: &[Shape]) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    for f in faces {
        builder
            .add(&mut shell, f)
            .map_err(|cause| format!("build shell: {cause}"))?;
    }
    Ok(Shape::from(shell))
}

fn compound_from_shapes(shapes: &[Shape]) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    for s in shapes {
        builder
            .add(&mut compound, s)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(Shape::from(compound))
}

fn resolve_face_indices(
    known_keys: &[String],
    face_count: usize,
    requested: &[String],
) -> Result<Vec<usize>, String> {
    let mut indices = Vec::with_capacity(requested.len());
    for key in requested {
        let found = known_keys
            .iter()
            .position(|k| k == key)
            .or_else(|| {
                key.strip_prefix("face:")
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|&i| i < face_count)
            })
            .or_else(|| key.parse::<usize>().ok().filter(|&i| i < face_count));
        let Some(idx) = found else {
            return Err(format!("no face with key {key:?} on the source body"));
        };
        if !indices.contains(&idx) {
            indices.push(idx);
        }
    }
    Ok(indices)
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

use crate::vec3::cross as cross3;

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}
