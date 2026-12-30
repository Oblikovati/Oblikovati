// SPDX-License-Identifier: GPL-2.0-only
//! The volume and the center between one face and the world XY plane (#4432).
use martensite_tkbrep::topods::{self, Shape};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Direction3, Plane3, Point3},
};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_gprop::{BRepGPropDomain, BRepGPropFace, BRepGPropVinertGK, VinertGKOptions},
};

/// The plane of the volumes and the point of the first moments, which are the same for all
/// the faces of a body.
///
/// The integration stops on a relative error only. On a cone or a cylinder the first moments
/// about the middle of the face cancel, thus they never reach that error and the integration
/// makes thousands of subdivisions (2 to 6 s for one conical wall). The moments about a point outside
/// the body have one sign, and the sum of the faces does not depend on the point.
/// Oblikovati/Martensite#722 is the kernel issue; this type is not necessary after its correction.
pub(super) struct FaceVolumeReference {
    plane: Plane3,
    outside: Point3,
}

impl FaceVolumeReference {
    /// A reference at a distance of one body diagonal from the body.
    pub(super) fn outside(body: &Shape, context: &str) -> Result<Self, String> {
        let mut bounds = BoundingBox3::default();
        BRepBndLib::add(body, &mut bounds, false)
            .map_err(|cause| format!("{context}: bounds of the body: {cause}"))?;
        if bounds.is_void() || bounds.is_open() {
            return Err(format!("{context}: expected a body with finite bounds"));
        }
        let away = bounds.square_extent().sqrt();
        let up = Direction3::new(0.0, 0.0, 1.0).map_err(|cause| cause.to_string())?;
        let plane = Plane3::new(Point3::new(0.0, 0.0, 0.0), up).map_err(|c| c.to_string())?;
        let least = [bounds.x_min(), bounds.y_min(), bounds.z_min()].map(|side| side - away);
        let outside = Point3::new(least[0], least[1], least[2]);
        Ok(Self { plane, outside })
    }

    /// The volume and the center of the region between `face` and the plane, or `None` when
    /// the integration does not converge.
    pub(super) fn properties(&self, face: &Shape) -> Option<GProps> {
        let face = topods::face(face).ok()?;
        let mut surface = BRepGPropFace::new(false);
        surface.load_face(&face).ok()?;
        let options = VinertGKOptions {
            tolerance: crate::tolerances::COARSE_SOLVER_TOL,
            cg_flag: true,
            i_flag: false,
        };
        let mut region = BRepGPropVinertGK::new();
        region.set_location(self.outside);
        let error = if face.nb_children() == 0 {
            region.perform_plane(&mut surface, self.plane, options)
        } else {
            let mut domain = BRepGPropDomain::with_face(&face).ok()?;
            region.perform_domain_plane(&mut surface, &mut domain, self.plane, options)
        };
        matches!(error, Ok(error) if error >= 0.0).then(|| *region)
    }
}

#[cfg(test)]
#[path = "face_volume_tests.rs"]
mod tests;
