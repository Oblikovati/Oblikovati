// SPDX-License-Identifier: GPL-2.0-only
//! Tangent-continuous face chaining and analytic surface normal queries for Thicken/Offset (#3918).
use super::rigid_motion::{RigidMotion, compose};
use super::*;
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp,
    topods::{self, Builder, Face, Shape, Solid},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::{geom_abs::SurfaceType, gp::Point3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use std::collections::{BTreeSet, VecDeque};

mod blend;
pub(super) use blend::try_coaxial_rounded_cylinder_blend;

impl NamedSolid {
    /// Expand a seed face to all edge-adjacent G1 tangent-continuous faces of matching curvature class.
    /// Example: `body.tangent_face_chain(&history, document, &seed_face)?`.
    pub fn tangent_face_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_face: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let keys = self.face_reference_keys(history, document)?;
        let seed_idx = keys
            .iter()
            .position(|key| key.as_slice() == seed_face)
            .ok_or("thicken face chain: expected a live named face on the target body")?;
        let faces: Vec<Shape> = keys
            .iter()
            .map(|k| self.native_face(history, document, k).cloned())
            .collect::<Result<_, _>>()?;
        let visited = bfs_tangent_faces(&faces, seed_idx)?;
        Ok(ordered_chain_keys(&keys, seed_idx, visited))
    }
}

fn bfs_tangent_faces(faces: &[Shape], seed_idx: usize) -> Result<BTreeSet<usize>, String> {
    let seed_curved = is_curved_face(&faces[seed_idx])?;
    let face_edges: Vec<Vec<Shape>> = faces
        .iter()
        .map(|face| collect_shapes(face, ShapeEnum::Edge))
        .collect::<Result<_, _>>()?;
    let (mut visited, mut queue) = (BTreeSet::from([seed_idx]), VecDeque::from([seed_idx]));
    while let Some(current) = queue.pop_front() {
        for other in 0..faces.len() {
            if should_visit_tangent(faces, &face_edges, (current, other, seed_curved), &visited)? {
                visited.insert(other);
                queue.push_back(other);
            }
        }
    }
    Ok(visited)
}

fn should_visit_tangent(
    faces: &[Shape],
    face_edges: &[Vec<Shape>],
    (current, other, seed_curved): (usize, usize, bool),
    visited: &BTreeSet<usize>,
) -> Result<bool, String> {
    if visited.contains(&other) || is_curved_face(&faces[other])? != seed_curved {
        return Ok(false);
    }
    let Some(shared) = face_edges[current]
        .iter()
        .find(|e| face_edges[other].iter().any(|c| e.is_same(c)))
    else {
        return Ok(false);
    };
    faces_tangent_at_edge(&faces[current], &faces[other], shared)
}

fn ordered_chain_keys(keys: &[Vec<u8>], seed_idx: usize, visited: BTreeSet<usize>) -> Vec<Vec<u8>> {
    let mut ordered = vec![keys[seed_idx].clone()];
    for idx in visited {
        if idx != seed_idx {
            ordered.push(keys[idx].clone());
        }
    }
    ordered
}

pub(super) fn planar_outward_normal(face: &Shape) -> Result<Option<[f64; 3]>, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    if adaptor.get_type().map_err(|cause| cause.to_string())? != SurfaceType::Plane {
        return Ok(None);
    }
    let plane = adaptor.plane().map_err(|cause| cause.to_string())?;
    let dir = *plane.position().direction().coordinates();
    // The normal of a mirrored plane is against its main direction.
    let direct = plane.position().direct();
    let is_mirrored = !direct.map_err(|cause| cause.to_string())?;
    let sign = match (face.orientation() == Orientation::Reversed) != is_mirrored {
        true => -1.0,
        false => 1.0,
    };
    Ok(Some([dir[0] * sign, dir[1] * sign, dir[2] * sign]))
}

pub(super) fn collect_shapes(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|cause| cause.to_string())?;
    (1..=map.extent())
        .map(|index| {
            map.find_key(index)
                .cloned()
                .map_err(|cause| cause.to_string())
        })
        .collect()
}

fn is_curved_face(face: &Shape) -> Result<bool, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    let kind = adaptor.get_type().map_err(|cause| cause.to_string())?;
    Ok(kind != SurfaceType::Plane)
}

fn faces_tangent_at_edge(face_a: &Shape, face_b: &Shape, edge: &Shape) -> Result<bool, String> {
    let native_edge = topods::edge(edge).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&native_edge).map_err(|cause| cause.to_string())?;
    let first = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let last = curve.last_parameter().map_err(|cause| cause.to_string())?;
    let point = curve
        .value(0.5 * (first + last))
        .map_err(|cause| cause.to_string())?;
    let Some(na) = face_normal_near(face_a, point)? else {
        return Ok(false);
    };
    let Some(nb) = face_normal_near(face_b, point)? else {
        return Ok(false);
    };
    let dot = (na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2]).abs();
    Ok(dot > 0.995)
}

fn face_normal_near(face: &Shape, point: Point3) -> Result<Option<[f64; 3]>, String> {
    let native: Face = topods::face(face).map_err(|c| c.to_string())?;
    let adaptor = BRepAdaptorSurface::with_face(&native, false).map_err(|c| c.to_string())?;
    match adaptor.get_type().map_err(|c| c.to_string())? {
        SurfaceType::Plane => Ok(Some(
            *adaptor
                .plane()
                .map_err(|c| c.to_string())?
                .position()
                .direction()
                .coordinates(),
        )),
        SurfaceType::Cylinder => cylinder_normal_near(&adaptor, point),
        SurfaceType::Torus => torus_normal_near(&adaptor, point),
        SurfaceType::Sphere => sphere_normal_near(&adaptor, point),
        _ => Ok(None),
    }
}

fn cylinder_normal_near(
    adaptor: &BRepAdaptorSurface,
    point: Point3,
) -> Result<Option<[f64; 3]>, String> {
    let cyl = adaptor.cylinder().map_err(|c| c.to_string())?;
    let loc = *cyl.position().location().coordinates();
    let dir = *cyl.position().direction().coordinates();
    Ok(radial_unit([point.x(), point.y(), point.z()], loc, dir))
}

fn torus_normal_near(
    adaptor: &BRepAdaptorSurface,
    point: Point3,
) -> Result<Option<[f64; 3]>, String> {
    let torus = adaptor.torus().map_err(|c| c.to_string())?;
    let center = *torus.position().location().coordinates();
    let axis = *torus.position().direction().coordinates();
    let pt = [point.x(), point.y(), point.z()];
    let Some(r_unit) = radial_unit(pt, center, axis) else {
        return Ok(None);
    };
    let major = torus.major_radius();
    let tube = [0, 1, 2].map(|i| center[i] + r_unit[i] * major);
    Ok(normalize([
        pt[0] - tube[0],
        pt[1] - tube[1],
        pt[2] - tube[2],
    ]))
}

fn sphere_normal_near(
    adaptor: &BRepAdaptorSurface,
    point: Point3,
) -> Result<Option<[f64; 3]>, String> {
    let sphere = adaptor.sphere().map_err(|c| c.to_string())?;
    let c = *sphere.location().coordinates();
    Ok(normalize([
        point.x() - c[0],
        point.y() - c[1],
        point.z() - c[2],
    ]))
}

fn radial_unit(pt: [f64; 3], loc: [f64; 3], dir: [f64; 3]) -> Option<[f64; 3]> {
    let rel = [pt[0] - loc[0], pt[1] - loc[1], pt[2] - loc[2]];
    let along = rel[0] * dir[0] + rel[1] * dir[1] + rel[2] * dir[2];
    normalize([
        rel[0] - along * dir[0],
        rel[1] - along * dir[1],
        rel[2] - along * dir[2],
    ])
}

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > crate::tolerances::SINGULARITY_TOL).then(|| [v[0] / len, v[1] / len, v[2] / len])
}

pub(super) fn ensure_positive_solid(shape: Shape, label: &str) -> Result<Shape, String> {
    let Some(solid) = collect_shapes(&shape, ShapeEnum::Solid)?.into_iter().next() else {
        return Err(format!("{label}: expected a closed solid result"));
    };
    let props = crate::kernel::checked_shape::analytic_properties(&solid, label)
        .map_err(|c| c.to_string())?;
    let solid = if props.volume < 0.0 {
        reverse_solid_shells(&solid)?
    } else {
        solid
    };
    crate::kernel::checked_shape::require_geometry(&solid, label).map_err(|c| c.to_string())?;
    Ok(solid)
}

fn reverse_solid_shells(solid: &Shape) -> Result<Shape, String> {
    let mut rebuilt = Solid::default();
    Builder.make_solid(&mut rebuilt);
    let mut rebuilt_shape = rebuilt.into_shape();
    for mut shell in collect_shapes(solid, ShapeEnum::Shell)? {
        shell.reverse();
        Builder
            .add(&mut rebuilt_shape, &shell)
            .map_err(|c| c.to_string())?;
    }
    Ok(rebuilt_shape)
}

pub(super) fn translate_shape(shape: &Shape, delta: [f64; 3]) -> Result<Shape, String> {
    let trsf = compose(&[RigidMotion::Translation(delta)])?;
    let mut moved = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| cause.to_string())?;
    Ok(moved.shape().map_err(|cause| cause.to_string())?.clone())
}
