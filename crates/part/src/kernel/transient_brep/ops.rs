// SPDX-License-Identifier: GPL-2.0-only
//! Advanced transient B-Rep operations: section, deleteFaces, silhouette, offsetFaces,
//! ruledSurface, imprint, and identicalBodies (#4217).
use super::{TransientBrepRegistry, brep_stats, wire_chains::assemble_wire_body, xyz_arg};
use crate::kernel::{body_queries::collect_unique_shapes, face_outline::face_outline};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPISection, BRepAlgoAPISplitter};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{self, Compound, Shape, Shell},
};
use martensite_tkernel::{message::ProgressRange, ncollection::List};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tkoffset::brep_offset_api::{
    BRepOffsetAPIMakeOffsetShape, BRepOffsetAPIThruSections,
};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_api::wire::{BrepHandleResult, BrepImprintResult, BrepWiresResult};

impl TransientBrepRegistry {
    /// Intersect a transient body with a plane; adopt the resulting wires and return sampled polylines.
    pub fn section_with_plane(
        &mut self,
        source_handle: i64,
        plane_origin: Option<&[f64]>,
        plane_normal: Option<&[f64]>,
    ) -> Result<BrepWiresResult, String> {
        let plane = build_section_plane(plane_origin, plane_normal)?;
        let source = self.shape(source_handle)?.clone();
        let section = BRepAlgoAPISection::from_shape_plane(&source, plane, true)
            .map_err(|cause| format!("brep sectionWithPlane: {cause}"))?;
        self.adopt_wire_result(&section.shape().to_shape())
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
        let (remaining_faces, remaining_keys) =
            filter_entry_faces(faces, &entry.face_keys, &selected, keep_instead);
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
        let edges = compute_face_silhouette_edges(&faces[selected[0]], view_dir, include_boundary)?;
        let compound = compound_from_shapes(&edges)?;
        self.adopt_wire_result(&compound)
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
        let (input_shape, picked_keys) = self.pick_faces_shape(source_handle, face_keys)?;
        let result = offset_shape_simple(&input_shape, signed)?;
        self.adopt_with_keys(result, picked_keys)
    }

    fn adopt_wire_result(&mut self, raw_shape: &Shape) -> Result<BrepWiresResult, String> {
        let (wire_shape, polylines) = assemble_wire_body(raw_shape)?;
        let adopted = self.adopt(wire_shape)?;
        Ok(BrepWiresResult {
            handle: adopted.handle,
            wires: (!polylines.is_empty()).then_some(polylines),
        })
    }

    fn pick_faces_shape(
        &self,
        source_handle: i64,
        face_keys: &[String],
    ) -> Result<(Shape, Vec<String>), String> {
        let entry = self.entry(source_handle)?.clone();
        let faces = collect_unique_shapes(&entry.shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let selected = resolve_face_indices(&entry.face_keys, faces.len(), face_keys)?;
        let picked: Vec<Shape> = selected.iter().map(|&i| faces[i].clone()).collect();
        let keys = selected
            .iter()
            .map(|&i| {
                entry
                    .face_keys
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| format!("face:{i}"))
            })
            .collect();
        let shape = if picked.len() == 1 {
            picked[0].clone()
        } else {
            build_shell_from_faces(&picked)?
        };
        Ok((shape, keys))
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

fn build_section_plane(
    plane_origin: Option<&[f64]>,
    plane_normal: Option<&[f64]>,
) -> Result<Plane3, String> {
    let origin = xyz_arg(plane_origin, "planeOrigin")?;
    let normal = xyz_arg(plane_normal, "planeNormal")?;
    let dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|cause| format!("brep sectionWithPlane normal: {cause}"))?;
    Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
        .map_err(|cause| format!("brep sectionWithPlane plane: {cause}"))
}

fn filter_entry_faces(
    faces: Vec<Shape>,
    face_keys: &[String],
    selected: &[usize],
    keep_instead: bool,
) -> (Vec<Shape>, Vec<String>) {
    let (mut kept_faces, mut kept_keys) = (Vec::new(), Vec::new());
    for (idx, face) in faces.into_iter().enumerate() {
        let keep = if keep_instead {
            selected.contains(&idx)
        } else {
            !selected.contains(&idx)
        };
        if keep {
            kept_faces.push(face);
            let key = face_keys
                .get(idx)
                .cloned()
                .unwrap_or_else(|| format!("face:{idx}"));
            kept_keys.push(key);
        }
    }
    (kept_faces, kept_keys)
}

fn offset_shape_simple(input: &Shape, signed: f64) -> Result<Shape, String> {
    let mut maker = BRepOffsetAPIMakeOffsetShape::new();
    maker
        .perform_by_simple(input, signed)
        .map_err(|cause| format!("brep offsetFaces: {cause}"))?;
    maker
        .shape()
        .map(|s| s.clone())
        .map_err(|cause| format!("brep offsetFaces result: {cause}"))
}

fn split_imprint(blank: &Shape, tool: &Shape) -> Result<(Shape, Vec<String>, Vec<String>), String> {
    let result = run_pair_splitter(blank, tool)?;
    let sec = BRepAlgoAPISection::from_shapes(blank, tool, None, true)
        .map_err(|cause| format!("brep imprint section: {cause}"))?;
    let sec_edges =
        collect_unique_shapes(&sec.shape().to_shape(), ShapeEnum::Edge, ShapeEnum::Shape)?;
    if sec_edges.is_empty() {
        return Ok((result, Vec::new(), Vec::new()));
    }
    let touched = collect_new_keys(blank, &result, ShapeEnum::Face, "face")?;
    let imprinted = collect_new_keys(blank, &result, ShapeEnum::Edge, "edge")?;
    Ok((result, touched, imprinted))
}

fn run_pair_splitter(blank: &Shape, tool: &Shape) -> Result<Shape, String> {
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
    Ok(splitter.shape().to_shape())
}

fn collect_new_keys(
    blank: &Shape,
    result: &Shape,
    kind: ShapeEnum,
    prefix: &str,
) -> Result<Vec<String>, String> {
    let before = collect_unique_shapes(blank, kind, ShapeEnum::Shape)?;
    let after = collect_unique_shapes(result, kind, ShapeEnum::Shape)?;
    Ok(after
        .iter()
        .enumerate()
        .filter(|(_, s)| !before.iter().any(|b| b.is_same(s)))
        .map(|(i, _)| format!("{prefix}:{i}"))
        .collect())
}

fn compute_face_silhouette_edges(
    face_shape: &Shape,
    view_dir: [f64; 3],
    include_boundary: bool,
) -> Result<Vec<Shape>, String> {
    let mut edges = face_outline(face_shape, view_dir)?.interior;
    if include_boundary {
        edges.extend(collect_unique_shapes(
            face_shape,
            ShapeEnum::Edge,
            ShapeEnum::Shape,
        )?);
    }
    Ok(edges)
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
        let idx = find_face_index(known_keys, face_count, key)
            .ok_or_else(|| format!("no face with key {key:?} on the source body"))?;
        if !indices.contains(&idx) {
            indices.push(idx);
        }
    }
    Ok(indices)
}

fn find_face_index(known_keys: &[String], face_count: usize, key: &str) -> Option<usize> {
    known_keys
        .iter()
        .position(|k| k == key)
        .or_else(|| {
            key.strip_prefix("face:")?
                .parse::<usize>()
                .ok()
                .filter(|&i| i < face_count)
        })
        .or_else(|| key.parse::<usize>().ok().filter(|&i| i < face_count))
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}
