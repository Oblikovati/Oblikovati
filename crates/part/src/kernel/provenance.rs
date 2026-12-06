// SPDX-License-Identifier: GPL-2.0-only
//! Checked Martensite B-Rep solid wrapper, semantic `ReferenceKey` provenance (`ADR-0021`),
//! analytic face/edge picking, and B-Rep display tessellation.

use super::{
    analytic_body::{AnalyticBodyProperties, integrate_body},
    checked_shape::{copy_shape, measured_tolerances, require_geometry},
    profile_wire::shape_bounding_box,
};
use crate::tolerances::{
    DEFAULT_MESH_ANGULAR_DEFLECTION, DEFAULT_MESH_DEFLECTION, MAX_ACHIEVED_TOLERANCE,
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    topexp,
    topods::{self, Edge, Face, Shape},
    toptools,
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::poly::mesh_purpose;
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::{brep_builder_api::BRepBuilderAPIMakeShape, brep_gprop::BRepGProp};
use oblikovati_foundation::{
    BodyKey, DocumentId, DomainError, FeatureId, ProvenanceRecord, ReferenceKey, Vec3,
};
use std::collections::BTreeMap;

/// Oriented triangle produced by Martensite B-Rep tessellation for viewport rendering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyMeshTriangle {
    pub positions: [[f64; 3]; 3],
    pub normal: [f64; 3],
}

/// Generation-safe display tessellation snapshot for one evaluated solid body.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyTessellation {
    pub body_key: BodyKey,
    pub triangles: Vec<BodyMeshTriangle>,
}

/// Semantic reference entry binding a persistent [`ReferenceKey`] to its topology summary.
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceEntry {
    pub key: ReferenceKey,
    pub provenance: ProvenanceRecord,
    pub centroid: [f64; 3],
}

/// Validated, detached Martensite solid with analytic properties and semantic `ReferenceKey` map.
pub struct CheckedSolid {
    producer: FeatureId,
    body_key: BodyKey,
    shape: Shape,
    properties: AnalyticBodyProperties,
    bounding_box: [[f64; 3]; 2],
    face_keys: Vec<ReferenceKey>,
    edge_keys: Vec<ReferenceKey>,
    vertex_keys: Vec<ReferenceKey>,
    references: BTreeMap<ReferenceKey, ReferenceEntry>,
}

impl Clone for CheckedSolid {
    fn clone(&self) -> Self {
        let detached = copy_shape(&self.shape, "CheckedSolid clone")
            .and_then(|mut c| {
                c.shape().cloned().map_err(|e| {
                    super::evaluation_failure::EvaluationPhase::Copy.native(
                        super::evaluation_failure::EvaluationEntity::Body,
                        "detached clone".into(),
                        e,
                    )
                })
            })
            .unwrap_or_else(|_| self.shape.clone());
        Self {
            producer: self.producer,
            body_key: self.body_key.clone(),
            shape: detached,
            properties: self.properties.clone(),
            bounding_box: self.bounding_box,
            face_keys: self.face_keys.clone(),
            edge_keys: self.edge_keys.clone(),
            vertex_keys: self.vertex_keys.clone(),
            references: self.references.clone(),
        }
    }
}

impl CheckedSolid {
    /// Validate a Martensite B-Rep `Shape`, compute analytic properties, and index semantic keys.
    pub(crate) fn from_shape(
        producer: FeatureId,
        shape: Shape,
        context: &str,
    ) -> Result<Self, DomainError> {
        require_geometry(&shape, context).map_err(|e| err(context, &e.to_string()))?;
        let _ = measured_tolerances(&shape, MAX_ACHIEVED_TOLERANCE, context)
            .map_err(|e| err(context, &e.to_string()))?;
        let properties = integrate_body(&shape).map_err(|e| err(context, &e))?;
        let bounding_box = shape_bounding_box(&shape)?;
        let body_key = BodyKey::new(format!("part:body:f{}", producer.raw()).into_bytes())?;
        let (face_keys, edge_keys, vertex_keys, references) =
            index_semantic_references(producer, &body_key, &shape, properties.geometry.centroid)?;
        Ok(Self {
            producer,
            body_key,
            shape,
            properties,
            bounding_box,
            face_keys,
            edge_keys,
            vertex_keys,
            references,
        })
    }

    pub const fn producer(&self) -> FeatureId {
        self.producer
    }

    pub fn body_key(&self) -> &BodyKey {
        &self.body_key
    }

    pub fn properties(&self) -> &AnalyticBodyProperties {
        &self.properties
    }

    pub const fn bounding_box(&self) -> [[f64; 3]; 2] {
        self.bounding_box
    }

    pub fn face_keys(&self) -> &[ReferenceKey] {
        &self.face_keys
    }

    pub fn edge_keys(&self) -> &[ReferenceKey] {
        &self.edge_keys
    }

    pub fn vertex_keys(&self) -> &[ReferenceKey] {
        &self.vertex_keys
    }

    pub fn references(&self) -> &BTreeMap<ReferenceKey, ReferenceEntry> {
        &self.references
    }

    pub(crate) fn shape(&self) -> &Shape {
        &self.shape
    }

    /// Resolve a semantic face key to its live Martensite `Face` handle.
    pub(crate) fn resolve_face(&self, key: &ReferenceKey) -> Result<Face, DomainError> {
        let idx = self
            .face_keys
            .iter()
            .position(|k| k == key)
            .ok_or_else(|| err("ResolveFace", &format!("existing face {key:?}")))?;
        let faces = indexed_subshapes(&self.shape, ShapeEnum::Face)?;
        let shape = faces
            .get(idx)
            .ok_or_else(|| err("ResolveFace", &format!("face[{idx}]")))?;
        topods::face(shape).map_err(|e| err("ResolveFace", &e.to_string()))
    }

    /// Resolve a semantic edge key to its live Martensite `Edge` handle.
    pub(crate) fn resolve_edge(&self, key: &ReferenceKey) -> Result<Edge, DomainError> {
        let idx = self
            .edge_keys
            .iter()
            .position(|k| k == key)
            .ok_or_else(|| err("ResolveEdge", &format!("existing edge {key:?}")))?;
        let edges = indexed_subshapes(&self.shape, ShapeEnum::Edge)?;
        let shape = edges
            .get(idx)
            .ok_or_else(|| err("ResolveEdge", &format!("edge[{idx}]")))?;
        topods::edge(shape).map_err(|e| err("ResolveEdge", &e.to_string()))
    }

    /// Pick the closest semantic face key to a 3D probe point using analytic face centroids.
    pub fn pick_face(&self, probe: [f64; 3]) -> Option<ReferenceKey> {
        pick_closest(&self.face_keys, &self.references, probe)
    }

    /// Pick the closest semantic edge key to a 3D probe point using analytic edge midpoints.
    pub fn pick_edge(&self, probe: [f64; 3]) -> Option<ReferenceKey> {
        pick_closest(&self.edge_keys, &self.references, probe)
    }

    /// Tessellate this validated B-Rep solid using Martensite `BRepMeshIncrementalMesh`.
    pub fn tessellate(&self, deflection: Option<f64>) -> Result<BodyTessellation, DomainError> {
        let linear = deflection
            .filter(|d| d.is_finite() && *d > 0.0)
            .unwrap_or(DEFAULT_MESH_DEFLECTION);
        let mut copy = copy_shape(&self.shape, "tessellate")
            .map_err(|e| err("TessellateCopy", &e.to_string()))?;
        let meshed = copy
            .shape()
            .map_err(|e| err("TessellateCopy", &e.to_string()))?
            .clone();
        let mesher = BRepMeshIncrementalMesh::with_shape(
            &meshed,
            linear,
            false,
            DEFAULT_MESH_ANGULAR_DEFLECTION,
            false,
        )
        .map_err(|e| err("BRepMeshIncrementalMesh", &e.to_string()))?;
        if !mesher.is_done() {
            return Err(err("BRepMeshIncrementalMesh", "completed triangulation"));
        }
        let triangles = collect_mesh_triangles(&meshed)?;
        Ok(BodyTessellation {
            body_key: self.body_key.clone(),
            triangles,
        })
    }
}

type IndexedRefs = (
    Vec<ReferenceKey>,
    Vec<ReferenceKey>,
    Vec<ReferenceKey>,
    BTreeMap<ReferenceKey, ReferenceEntry>,
);

fn index_semantic_references(
    producer: FeatureId,
    body_key: &BodyKey,
    shape: &Shape,
    centroid: [f64; 3],
) -> Result<IndexedRefs, DomainError> {
    let doc_id = DocumentId::new(1)?;
    let mut map = BTreeMap::new();
    let bkey = ReferenceKey::new(body_key.as_bytes().to_vec())?;
    map.insert(
        bkey.clone(),
        ReferenceEntry {
            key: bkey.clone(),
            provenance: ProvenanceRecord::new(doc_id, producer, "body", bkey)?,
            centroid,
        },
    );
    let faces = index_sub_refs(doc_id, producer, shape, ShapeEnum::Face, "face", &mut map)?;
    let edges = index_sub_refs(doc_id, producer, shape, ShapeEnum::Edge, "edge", &mut map)?;
    let verts = index_sub_refs(
        doc_id,
        producer,
        shape,
        ShapeEnum::Vertex,
        "vertex",
        &mut map,
    )?;
    Ok((faces, edges, verts, map))
}

fn index_sub_refs(
    doc_id: DocumentId,
    producer: FeatureId,
    shape: &Shape,
    kind: ShapeEnum,
    role: &str,
    map: &mut BTreeMap<ReferenceKey, ReferenceEntry>,
) -> Result<Vec<ReferenceKey>, DomainError> {
    let mut keys = Vec::new();
    for (idx, sub) in indexed_subshapes(shape, kind)?.iter().enumerate() {
        let key = ReferenceKey::new(format!("part:{role}:f{}:{idx}", producer.raw()).into_bytes())?;
        let centroid = subshape_centroid(sub, kind);
        let provenance = ProvenanceRecord::new(doc_id, producer, role, key.clone())?;
        map.insert(
            key.clone(),
            ReferenceEntry {
                key: key.clone(),
                provenance,
                centroid,
            },
        );
        keys.push(key);
    }
    Ok(keys)
}

fn subshape_centroid(sub: &Shape, kind: ShapeEnum) -> [f64; 3] {
    match kind {
        ShapeEnum::Face => face_centroid(sub),
        ShapeEnum::Edge => edge_midpoint(sub),
        _ => vertex_position(sub),
    }
}

pub(crate) fn indexed_subshapes(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, DomainError> {
    let mut map = toptools::IndexedMapOfShape::new(32);
    topexp::map_shapes_of_type(shape, kind, &mut map)
        .map_err(|e| err("MapShapes", &e.to_string()))?;
    let mut out = Vec::with_capacity(map.len());
    for i in 1..=map.len() {
        if let Ok(s) = map.find_key(i) {
            out.push(s.to_owned());
        }
    }
    Ok(out)
}

fn face_centroid(shape: &Shape) -> [f64; 3] {
    let mut props = GProps::new();
    if BRepGProp::surface_properties(shape, &mut props, false, false).is_ok() {
        let c = props.centre_of_mass();
        return [c.x(), c.y(), c.z()];
    }
    [0.0, 0.0, 0.0]
}

fn edge_midpoint(shape: &Shape) -> [f64; 3] {
    let Ok(edge) = topods::edge(shape) else {
        return [0.0, 0.0, 0.0];
    };
    let Ok(curve) = BRepAdaptorCurve::with_edge(&edge) else {
        return [0.0, 0.0, 0.0];
    };
    let (Ok(first), Ok(last)) = (curve.first_parameter(), curve.last_parameter()) else {
        return [0.0, 0.0, 0.0];
    };
    let mid = 0.5 * (first + last);
    let Ok(p) = curve.value(mid) else {
        return [0.0, 0.0, 0.0];
    };
    [p.x(), p.y(), p.z()]
}

fn vertex_position(shape: &Shape) -> [f64; 3] {
    let Ok(vtx) = topods::vertex(shape) else {
        return [0.0, 0.0, 0.0];
    };
    let Ok(p) = BRepTool::pnt(&vtx) else {
        return [0.0, 0.0, 0.0];
    };
    [p.x(), p.y(), p.z()]
}

fn pick_closest(
    keys: &[ReferenceKey],
    refs: &BTreeMap<ReferenceKey, ReferenceEntry>,
    probe: [f64; 3],
) -> Option<ReferenceKey> {
    keys.iter()
        .filter_map(|k| refs.get(k).map(|e| (k, Vec3::dist_sq(e.centroid, probe))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(k, _)| k.clone())
}

fn collect_mesh_triangles(shape: &Shape) -> Result<Vec<BodyMeshTriangle>, DomainError> {
    let mut tris = Vec::new();
    for face_shape in indexed_subshapes(shape, ShapeEnum::Face)? {
        let face = topods::face(&face_shape).map_err(|e| err("MeshFace", &e.to_string()))?;
        let Ok((handle, loc)) = BRepTool::triangulation(&face, mesh_purpose::NONE) else {
            continue;
        };
        let Some(tri) = handle.get() else {
            continue;
        };
        let trsf = loc.transformation();
        let reversed = face.orientation() == Orientation::Reversed;
        append_face_triangles(tri, &trsf, reversed, &mut tris);
    }
    Ok(tris)
}

fn append_face_triangles(
    tri: &martensite_tkmath::poly::Triangulation,
    trsf: &martensite_tkmath::gp::Transform3,
    reversed: bool,
    out: &mut Vec<BodyMeshTriangle>,
) {
    for idx in 1..=tri.nb_triangles() {
        let Ok(t) = tri.triangle(idx) else { continue };
        let (n1, n2, n3) = t.get();
        let (i2, i3) = if reversed { (n3, n2) } else { (n2, n3) };
        let (Ok(p1), Ok(p2), Ok(p3)) = (tri.node(n1), tri.node(i2), tri.node(i3)) else {
            continue;
        };
        let pts = [p1, p2, p3].map(|p| {
            let q = p.transformed(*trsf);
            [q.x(), q.y(), q.z()]
        });
        let normal = flat_normal(pts);
        out.push(BodyMeshTriangle {
            positions: pts,
            normal,
        });
    }
}

fn flat_normal(pts: [[f64; 3]; 3]) -> [f64; 3] {
    let c = Vec3::cross(Vec3::sub(pts[1], pts[0]), Vec3::sub(pts[2], pts[0]));
    let len = Vec3::norm(c);
    if len > crate::tolerances::SINGULARITY_TOL {
        Vec3::scale(c, 1.0 / len)
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn err(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
