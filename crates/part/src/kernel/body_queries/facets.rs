// SPDX-License-Identifier: GPL-2.0-only
//! Tessellation and facet buffer extraction for body and face queries.

use super::collect_unique_shapes;
use crate::kernel::checked_shape;
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkmath::{
    gp::{Transform3, Vector3},
    poly::{Triangulation, mesh_purpose},
};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::{
    brep_builder_api::BRepBuilderAPIMakeShape, brep_lib::BRepLibToolTriangulatedShape,
};
use oblikovati_api::wire::FacetSetResult;

pub(crate) fn tessellate_shape(
    shape: &Shape,
    tolerance: f64,
    parallel: bool,
    include_uv: bool,
    copy_label: &str,
    err_prefix: &str,
) -> Result<FacetSetResult, String> {
    require_positive_tolerance(tolerance)?;
    if has_exact_mesh(shape, include_uv)? {
        return extract_facets(shape, include_uv);
    }
    let copied = copy_for_meshing(shape, copy_label)?;
    let mesher = BRepMeshIncrementalMesh::with_shape(&copied, tolerance, false, 0.5, parallel)
        .map_err(|cause| format!("{err_prefix}: {cause}"))?;
    if !mesher.is_done() {
        return Err(format!("{err_prefix}: meshing did not complete"));
    }
    extract_facets(&copied, include_uv)
}

/// Each face is a flat facet that carries its own triangle without an error: a new mesh would have
/// the same triangles, but the copy and the mesh of 200,000 facets took 18 s (#4405).
pub(in crate::kernel::body_queries) fn has_exact_mesh(
    shape: &Shape,
    include_uv: bool,
) -> Result<bool, String> {
    let mut faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| cause.to_string())?;
    let is_exact = |mesh: &Triangulation| {
        mesh.deflection() == 0.0 && mesh.nb_triangles() == 1 && mesh.has_uv_nodes() >= include_uv
    };
    let carries_it = |face: Shape| {
        let mesh =
            topods::face(&face).and_then(|face| BRepTool::triangulation(&face, mesh_purpose::NONE));
        mesh.is_ok_and(|(mesh, _)| mesh.get().is_some_and(is_exact))
    };
    Ok(faces.more() && faces.all(carries_it))
}

fn require_positive_tolerance(tolerance: f64) -> Result<(), String> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(format!(
            "facet tolerance {tolerance}: expected a finite positive length"
        ));
    }
    Ok(())
}

fn copy_for_meshing(shape: &Shape, label: &str) -> Result<Shape, String> {
    let mut copier = checked_shape::copy_shape(shape, label).map_err(|c| c.to_string())?;
    Ok(copier.shape().map_err(|c| c.to_string())?.clone())
}

pub(crate) fn extract_facets(shape: &Shape, include_uv: bool) -> Result<FacetSetResult, String> {
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    let mut buffers = FacetBuffers::new(faces.len(), include_uv);
    for face_shape in &faces {
        buffers.append_face(face_shape)?;
    }
    Ok(buffers.into_result())
}

struct FacetBuffers {
    coords: Vec<f64>,
    normals: Vec<f64>,
    indices: Vec<i64>,
    uvs: Vec<f64>,
    per_face: Vec<i64>,
    include_uv: bool,
}

impl FacetBuffers {
    fn new(face_count: usize, include_uv: bool) -> Self {
        Self {
            coords: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            uvs: Vec::new(),
            per_face: Vec::with_capacity(face_count),
            include_uv,
        }
    }

    fn reserve_for(&mut self, node_count: i32, tri_count: i32) {
        let node_usize = usize::try_from(node_count).unwrap_or(0);
        let tri_usize = usize::try_from(tri_count).unwrap_or(0);
        self.coords.reserve(node_usize * 3);
        self.normals.reserve(node_usize * 3);
        self.indices.reserve(tri_usize * 3);
        if self.include_uv {
            self.uvs.reserve(node_usize * 2);
        }
    }

    fn append_face(&mut self, face_shape: &Shape) -> Result<(), String> {
        let face = topods::face(face_shape).map_err(|c| c.to_string())?;
        let (tri, loc) =
            BRepTool::triangulation(&face, mesh_purpose::NONE).map_err(|c| c.to_string())?;
        let _ =
            (!tri.is_null()).then(|| BRepLibToolTriangulatedShape::compute_normals(&face, &tri));
        let Some(mesh) = tri.get() else {
            self.per_face.push(0);
            return Ok(());
        };
        let base_vertex = (self.coords.len() / 3) as i64;
        self.reserve_for(mesh.nb_nodes(), mesh.nb_triangles());
        let reversed = face_shape.orientation() == Orientation::Reversed;
        self.append_nodes(mesh, loc.transformation(), reversed)?;
        let count = self.append_triangles(mesh, base_vertex, reversed)?;
        self.per_face.push(count);
        Ok(())
    }

    fn append_nodes(
        &mut self,
        tri: &Triangulation,
        trsf: Transform3,
        reversed: bool,
    ) -> Result<(), String> {
        let has_normals = tri.has_normals();
        let has_uv = self.include_uv && tri.has_uv_nodes();
        for i in 1..=tri.nb_nodes() {
            let mut pt = tri.node(i).map_err(|cause| cause.to_string())?;
            pt.transform(trsf);
            self.coords.extend_from_slice(&[pt.x(), pt.y(), pt.z()]);
            self.append_node_normal(tri, i, trsf, has_normals, reversed)?;
            if self.include_uv {
                self.append_node_uv(tri, i, has_uv)?;
            }
        }
        Ok(())
    }

    fn append_node_normal(
        &mut self,
        tri: &Triangulation,
        index: i32,
        trsf: Transform3,
        has_normals: bool,
        reversed: bool,
    ) -> Result<(), String> {
        if !has_normals {
            self.normals.extend_from_slice(&[0.0, 0.0, 1.0]);
            return Ok(());
        }
        let n = tri.normal(index).map_err(|cause| cause.to_string())?;
        let mut v = Vector3::new(n.x(), n.y(), n.z());
        v.transform(trsf);
        let sign = if reversed { -1.0 } else { 1.0 };
        self.normals
            .extend_from_slice(&[v.x() * sign, v.y() * sign, v.z() * sign]);
        Ok(())
    }

    fn append_node_uv(
        &mut self,
        tri: &Triangulation,
        index: i32,
        has_uv: bool,
    ) -> Result<(), String> {
        if has_uv {
            let uv = tri.uv_node(index).map_err(|cause| cause.to_string())?;
            self.uvs.extend_from_slice(&[uv.x(), uv.y()]);
        } else {
            self.uvs.extend_from_slice(&[0.0, 0.0]);
        }
        Ok(())
    }

    fn append_triangles(
        &mut self,
        tri: &Triangulation,
        base_vertex: i64,
        reversed: bool,
    ) -> Result<i64, String> {
        let mut face_index_count = 0_i64;
        for t in 1..=tri.nb_triangles() {
            let (a, b, c) = tri.triangle(t).map_err(|cause| cause.to_string())?.get();
            let (i1, i2, i3) = if reversed { (a, c, b) } else { (a, b, c) };
            self.indices.push(base_vertex + i64::from(i1 - 1));
            self.indices.push(base_vertex + i64::from(i2 - 1));
            self.indices.push(base_vertex + i64::from(i3 - 1));
            face_index_count += 3;
        }
        Ok(face_index_count)
    }

    fn into_result(self) -> FacetSetResult {
        FacetSetResult {
            vertex_count: (self.coords.len() / 3) as i64,
            facet_count: (self.indices.len() / 3) as i64,
            vertex_coordinates: (!self.coords.is_empty()).then_some(self.coords),
            normal_vectors: (!self.normals.is_empty()).then_some(self.normals),
            vertex_indices: (!self.indices.is_empty()).then_some(self.indices),
            texture_coordinates: (self.include_uv && !self.uvs.is_empty()).then_some(self.uvs),
            index_count_per_face: (!self.per_face.is_empty()).then_some(self.per_face),
        }
    }
}
