// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces and the meshes of a colored map, and the nearest place on them (#4405).

use super::{LocatorAnchor, document::refused, pick::SightArgs, tools::LocatorSlot};
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    kernel::{
        NamedFaceMesh, PrismMeshOptions,
        body_queries::{
            collect_unique_shapes,
            face_samples::face_place_on,
            hex_key,
            locator_geometry::nearest_place,
            mesh_deviation::mesh_vertices::is_mesh,
            mesh_triangles::{MeshTriangles, distance_to_box},
        },
        shape_bounding_box,
    },
    vec3::dist,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_foundation::DomainError;

type Vec3 = [f64; 3];

/// A face with the triangles of its display.
pub(super) struct SurfaceFace {
    pub(super) shape: Shape,
    pub(super) triangles: Vec<[Vec3; 3]>,
    /// The two corners of the box around it.
    limits: [Vec3; 2],
}

#[derive(Default)]
pub(super) struct SurfaceSet {
    pub(super) faces: Vec<SurfaceFace>,
    pub(super) meshes: Vec<MeshTriangles>,
}

/// The nearest place of a set.
#[derive(Clone, Copy, Debug)]
pub(super) struct NearPlace {
    pub(super) distance: f64,
    pub(super) at: Vec3,
    pub(super) normal: Vec3,
}

impl SurfaceSet {
    pub(super) fn triangles(&self) -> impl Iterator<Item = &[Vec3; 3]> {
        let faces = self.faces.iter().flat_map(|face| &face.triangles);
        faces.chain(self.meshes.iter().flat_map(MeshTriangles::corners))
    }

    pub(super) fn nearest(&self, at: Vec3) -> Result<NearPlace, String> {
        let on_face = self.nearest_on_faces(at)?;
        let on_mesh = self.meshes.iter().filter_map(|mesh| mesh.nearest(at));
        let on_mesh = on_mesh.map(|found| NearPlace {
            distance: found.distance,
            at: found.at,
            normal: found.normal,
        });
        let found = on_face.into_iter().chain(on_mesh);
        let found = found.min_by(|a, b| a.distance.total_cmp(&b.distance));
        found.ok_or_else(|| "expected a surface or a mesh to measure to".into())
    }

    /// The distance to the nearest place, which needs less work than the place itself.
    pub(super) fn distance(&self, at: Vec3) -> Result<f64, String> {
        let on_face = self.foot_on_faces(at)?.map(|(distance, ..)| distance);
        let on_mesh = self.meshes.iter().filter_map(|mesh| mesh.nearest(at));
        let found = on_face
            .into_iter()
            .chain(on_mesh.map(|found| found.distance));
        Ok(found.fold(f64::INFINITY, f64::min))
    }

    fn nearest_on_faces(&self, at: Vec3) -> Result<Option<NearPlace>, String> {
        let near = |(distance, face, foot)| {
            let place = face_place_on(face, foot)?;
            Ok(NearPlace {
                distance,
                at: foot,
                normal: place.normal,
            })
        };
        self.foot_on_faces(at)?.map(near).transpose()
    }

    fn foot_on_faces(&self, at: Vec3) -> Result<Option<(f64, &Shape, Vec3)>, String> {
        let mut best: Option<(f64, &Shape, Vec3)> = None;
        for face in &self.faces {
            let least = best.map_or(f64::INFINITY, |(least, ..)| least);
            if distance_to_box(at, face.limits) >= least {
                continue;
            }
            let foot = nearest_place(&face.shape, at)?;
            if dist(foot, at) < least {
                best = Some((dist(foot, at), &face.shape, foot));
            }
        }
        Ok(best)
    }
}

impl EvaluatedPart {
    /// An item that is more than the place at the cursor.
    pub(super) fn whole_anchor(
        &self,
        slot: LocatorSlot,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        match slot {
            LocatorSlot::Mesh => self.mesh_at(part, sight),
            LocatorSlot::Body => self.body_under(part, sight),
            _ => self.surface_or_mesh_anchor(part, sight),
        }
    }

    fn surface_or_mesh_anchor(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let Some(pick) = self.pick_surface(part, sight.0, sight.1)? else {
            return Ok(None);
        };
        let mesh = self.mesh_anchor(&pick.face_key).ok();
        Ok(mesh.or(Some(LocatorAnchor::Face(pick.face_key))))
    }

    fn body_under(
        &self,
        part: &PartDocument,
        sight: SightArgs<'_>,
    ) -> Result<Option<LocatorAnchor>, DomainError> {
        let pick = self.pick_surface(part, sight.0, sight.1)?;
        let body = pick
            .map(|pick| self.body_anchor(&pick.face_key))
            .transpose();
        body.map_err(|cause| refused(cause, "a surface"))
    }

    /// The faces and the meshes of the `anchors`.
    pub(super) fn surface_set(&self, anchors: &[LocatorAnchor]) -> Result<SurfaceSet, String> {
        let mut set = SurfaceSet::default();
        for anchor in anchors {
            match anchor {
                LocatorAnchor::Face(key) => set.faces.extend(self.surface_faces(key)?),
                LocatorAnchor::Body(key) => {
                    let body = self.locator_body(key)?;
                    match is_mesh(&body)? {
                        true => set.meshes.push(MeshTriangles::new(&body)?),
                        false => set.faces.extend(self.surface_faces(key)?),
                    }
                }
                other => return Err(format!("{other}: expected a surface or a mesh")),
            }
        }
        Ok(set)
    }

    /// The face with `key`, or the faces of the body with it.
    fn surface_faces(&self, key: &str) -> Result<Vec<SurfaceFace>, String> {
        let meshes = self.reference_mesh(key, PrismMeshOptions::DISPLAY);
        let meshes = meshes.map_err(|cause| cause.to_string())?;
        let meshes = meshes.ok_or("the surface is not in the model now")?;
        let face = |mesh: NamedFaceMesh| {
            let shape = self.locator_face(&hex_key(&mesh.key))?;
            Ok(SurfaceFace {
                limits: box_limits(&shape)?,
                shape,
                triangles: mesh.triangles,
            })
        };
        meshes.into_iter().map(face).collect()
    }

    /// The edges of the `anchors` between two of their faces.
    pub(super) fn edges_between_faces(
        &self,
        anchors: &[LocatorAnchor],
    ) -> Result<Vec<(Shape, [Shape; 2])>, String> {
        let mut shared = Vec::new();
        for anchor in anchors {
            if let LocatorAnchor::Body(key) = anchor {
                shared.extend(edges_of_two_faces(&self.locator_body(key)?)?);
            }
        }
        Ok(shared)
    }
}

/// The two corners of the box around `shape`.
pub(super) fn box_limits(shape: &Shape) -> Result<[Vec3; 2], String> {
    let [x0, y0, z0, x1, y1, z1] = shape_bounding_box(shape)?;
    Ok([[x0, y0, z0], [x1, y1, z1]])
}

fn edges_of_two_faces(body: &Shape) -> Result<Vec<(Shape, [Shape; 2])>, String> {
    let faces = collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)?;
    let mut uses: Vec<(Shape, Vec<Shape>)> = Vec::new();
    for face in faces {
        for edge in collect_unique_shapes(&face, ShapeEnum::Edge, ShapeEnum::Shape)? {
            match uses.iter_mut().find(|(known, _)| known.is_same(&edge)) {
                Some((_, faces)) => faces.push(face.clone()),
                None => uses.push((edge, vec![face.clone()])),
            }
        }
    }
    let pairs = uses.into_iter().filter_map(|(edge, faces)| {
        let pair: [Shape; 2] = faces.try_into().ok()?;
        Some((edge, pair))
    });
    Ok(pairs.collect())
}
