// SPDX-License-Identifier: GPL-2.0-only
//! The volume and the center between one face and the world XY plane (#4432).
use martensite_tkbrep::topods::{self, Face, Shape};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Direction3, Plane3, Point3, Transform3, Vector3, Xyz},
    toploc::Location,
};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_gprop::{BRepGPropDomain, BRepGPropFace, BRepGPropVinertGK, VinertGKOptions},
};

/// tol:quadrature - the relative error of a region. The center gets this error times the distance
/// to the point of the first moments, thus 1e-5 gave 1.4e-4 cm in a spline body of 20 cm.
const REGION_ERROR: f64 = 1.0e-7;
const REGION_OPTIONS: VinertGKOptions = VinertGKOptions {
    tolerance: REGION_ERROR,
    cg_flag: true,
    i_flag: false,
};

/// The largest distance from the plane to the body, in heights of the body. A region is then at most
/// this much larger than the body.
const MOST_HEIGHTS: f64 = 8.0;

/// The plane of the volumes, which is the same for all the faces of a body, and the point of the
/// first moments.
///
/// The plane is parallel to XY and near the body, below it. With the world XY plane, a body of
/// 0.03 cm at z = 30 was the difference of regions that are 1000 times larger, and the errors of
/// the regions stayed in its center (#4430).
///
/// The integration stops on a relative error only. On a cone or a cylinder the first moments
/// about the middle of the face cancel, thus they never reach that error and the integration
/// makes thousands of subdivisions (2 to 6 s for one conical wall). The moments about a point outside
/// the body have one sign, and the sum of the faces does not depend on the point.
/// Oblikovati/Martensite#722 is the kernel issue; this type is not necessary after its correction.
pub(super) struct FaceVolumeReference {
    height: f64,
    outside: Point3,
}

impl FaceVolumeReference {
    /// A point at a distance of one body diagonal from the body, and a plane one body height below
    /// it. The plane stays at `previous` when that height is still good for this body, because
    /// the regions of the unchanged faces are then valid.
    pub(super) fn outside(
        body: &Shape,
        previous: Option<f64>,
        context: &str,
    ) -> Result<Self, String> {
        let mut bounds = BoundingBox3::default();
        BRepBndLib::add(body, &mut bounds, false)
            .map_err(|cause| format!("{context}: bounds of the body: {cause}"))?;
        if bounds.is_void() || bounds.is_open() {
            return Err(format!("{context}: expected a body with finite bounds"));
        }
        let away = bounds.square_extent().sqrt();
        let tall = bounds.z_max() - bounds.z_min();
        let near = |height: &f64| (0.0..=MOST_HEIGHTS * tall).contains(&(bounds.z_min() - height));
        let height = previous.filter(near).unwrap_or(bounds.z_min() - tall);
        let least = [bounds.x_min(), bounds.y_min(), bounds.z_min()].map(|side| side - away);
        let outside = Point3::new(least[0], least[1], least[2]);
        Ok(Self { height, outside })
    }

    /// The height of the plane of the volumes.
    pub(super) fn height(&self) -> f64 {
        self.height
    }

    /// The sum of the regions of all the faces: the volume and the center of the body.
    ///
    /// `GProps::add` keeps the center and not the moments, thus it lost them when the volume of
    /// the first regions was zero, for example below a step of half the area (#4430).
    pub(super) fn sum<'a>(&self, regions: impl Iterator<Item = &'a GProps>) -> GProps {
        let mut total = GProps::with_location(self.outside);
        let mut moments = Xyz::default();
        for region in regions {
            total.dim += region.dim;
            moments += (region.centre_of_mass().xyz() - self.outside.xyz()) * region.dim;
        }
        if total.dim != 0.0 {
            total.g = Point3::from(moments / total.dim);
        }
        total
    }

    /// The volume and the center of the region between `face` and the plane, or `None` when
    /// the integration does not converge.
    pub(super) fn properties(&self, face: &Shape) -> Option<GProps> {
        let face = self.lowered(face)?;
        let mut surface = BRepGPropFace::new(false);
        surface.load_face(&face).ok()?;
        let mut region = BRepGPropVinertGK::new();
        let [x, y, z] = *self.outside.coordinates();
        region.set_location(Point3::new(x, y, z - self.height));
        let up = Direction3::new(0.0, 0.0, 1.0).ok()?;
        let plane = Plane3::new(Point3::default(), up).ok()?;
        let error = if face.nb_children() == 0 {
            region.perform_plane(&mut surface, plane, REGION_OPTIONS)
        } else {
            let mut domain = BRepGPropDomain::with_face(&face).ok()?;
            region.perform_domain_plane(&mut surface, &mut domain, plane, REGION_OPTIONS)
        };
        let mut region = matches!(error, Ok(error) if error >= 0.0).then(|| *region)?;
        region.loc = self.outside;
        Some(region)
    }

    /// The face at the height that it has above the plane. The kernel reverses the distance of a
    /// plane that is not through the origin, thus the face moves, and not the plane.
    fn lowered(&self, face: &Shape) -> Option<Face> {
        let mut shift = Transform3::default();
        shift.set_translation(Vector3::new(0.0, 0.0, -self.height));
        let lowered = face.moved(&Location::new(shift), false).ok()?;
        topods::face(&lowered).ok()
    }
}

#[cfg(test)]
#[path = "face_volume_tests.rs"]
mod tests;
