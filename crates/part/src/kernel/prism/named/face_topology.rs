// SPDX-License-Identifier: GPL-2.0-only
//! Read analytic geometry from one current named face.
use super::*;
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::Orientation};
use martensite_tkmath::geom_abs::SurfaceType;

/// Surface classifications represented by the public topology contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrismSurfaceKind {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus,
    Spline,
}
/// Exact face reference data, independent from display tessellation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrismFaceTopology {
    pub point: [f64; 3],
    pub surface: PrismSurfaceKind,
}
impl NamedPrismSnapshot {
    /// Resolve a named planar face to an exact outward frame at the projected part origin.
    /// In-plane axes come from the kernel surface and can differ from a legacy face frame.
    /// Example: `body.face_plane(history, document, &key)?` for a dependent datum.
    pub fn face_plane(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<crate::sketch::SketchPlane, String> {
        let role = self
            .bindings
            .bind(history, document, key, 1)?
            .ok_or_else(|| "face reference: expected a face construction role".to_string())?;
        let lineage = unique_face(&self.snapshot, role)?;
        planar_shape_frame(&self.snapshot.shape, lineage)
    }

    /// Resolve a face key to its analytic range-box center and surface type.
    /// Example: `body.face_topology(history, document, &key)?`.
    pub fn face_topology(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<PrismFaceTopology, String> {
        let role = self
            .bindings
            .bind(history, document, key, 1)?
            .ok_or_else(|| "face reference: expected a face construction role".to_string())?;
        let face = unique_face(&self.snapshot, role)?;
        face_topology_from_shape(face)
    }
    /// Read an analytic cylindrical face radius in model units. Example: `body.face_cylinder_radius(history, guid, key)?`.
    pub fn face_cylinder_radius(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Option<f64>, String> {
        let role = self
            .bindings
            .bind(history, document, key, 1)?
            .ok_or_else(|| "face reference: expected a face construction role".to_string())?;
        cylindrical_face_radius(unique_face(&self.snapshot, role)?)
    }
}
pub(super) fn face_topology_from_shape(face: &Shape) -> Result<PrismFaceTopology, String> {
    let point = super::super::provenance::representative(face, "named face")
        .map_err(|cause| cause.to_string())?;
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    let surface = adaptor.get_type().map_err(|cause| cause.to_string())?;
    Ok(PrismFaceTopology {
        point,
        surface: surface_kind(surface)?,
    })
}
pub(super) fn cylindrical_face_radius(face: &Shape) -> Result<Option<f64>, String> {
    let native = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    if surface.get_type().map_err(|cause| cause.to_string())? != SurfaceType::Cylinder {
        return Ok(None);
    }
    let cylinder = surface.cylinder().map_err(|cause| cause.to_string())?;
    Ok(Some(cylinder.radius()))
}
pub(super) fn planar_shape_frame(
    body: &Shape,
    lineage: &Shape,
) -> Result<crate::sketch::SketchPlane, String> {
    let face = super::super::snapshot::unique_body_face(body, lineage)?;
    let native = topods::face(&face).map_err(|cause| cause.to_string())?;
    let adaptor =
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
    let surface = adaptor.get_type().map_err(|cause| cause.to_string())?;
    if surface != SurfaceType::Plane {
        return Err(format!(
            "face surface {surface:?}: expected a planar surface"
        ));
    }
    let plane = adaptor.plane().map_err(|cause| cause.to_string())?;
    projected_plane(plane, face.orientation())
}
fn surface_kind(surface: SurfaceType) -> Result<PrismSurfaceKind, String> {
    Ok(match surface {
        SurfaceType::Plane => PrismSurfaceKind::Plane,
        SurfaceType::Cylinder => PrismSurfaceKind::Cylinder,
        SurfaceType::Cone => PrismSurfaceKind::Cone,
        SurfaceType::Sphere => PrismSurfaceKind::Sphere,
        SurfaceType::Torus => PrismSurfaceKind::Torus,
        SurfaceType::BezierSurface
        | SurfaceType::BSplineSurface
        | SurfaceType::OffsetSurface
        | SurfaceType::SurfaceOfRevolution
        | SurfaceType::SurfaceOfExtrusion => PrismSurfaceKind::Spline,
        other => {
            return Err(format!(
                "face surface {other:?}: expected an enumerated analytic or spline surface"
            ));
        }
    })
}

fn projected_plane(
    plane: martensite_tkmath::gp::Plane3,
    orientation: Orientation,
) -> Result<crate::sketch::SketchPlane, String> {
    let frame = plane.position();
    let normal = *frame.direction().coordinates();
    let dist: f64 = normal
        .iter()
        .zip(*frame.location().coordinates())
        .map(|(a, b)| a * b)
        .sum();
    let x = *frame.x_direction().coordinates();
    let y = orient_axis(*frame.y_direction().coordinates(), orientation)?;
    crate::sketch::SketchPlane::from_directions(normal.map(|v| v * dist), x, y, Default::default())
        .map_err(|c| c.to_string())
}

fn orient_axis(axis: [f64; 3], orientation: Orientation) -> Result<[f64; 3], String> {
    match orientation {
        Orientation::Forward => Ok(axis),
        Orientation::Reversed => Ok(axis.map(|v| -v)),
        other => Err(format!(
            "face orientation {other:?}: expected Forward or Reversed"
        )),
    }
}

#[cfg(test)]
#[path = "face_topology_tests.rs"]
mod tests;
