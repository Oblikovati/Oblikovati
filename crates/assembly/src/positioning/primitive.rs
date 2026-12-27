// SPDX-License-Identifier: GPL-2.0-only
//! The point, axis, or plane that one side of a relationship refers to.

use super::{
    pose::{Pose, placed_direction, placed_point},
    vector::{Vec3, any_across, cross, length, scaled, unit, unit_beside},
};
use oblikovati_part::ReferenceShape;

/// What a reference is for the relationships. A circle has an axis and a plane.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Form {
    Point,
    Axis,
    /// An axis of the origin of a component; its point is the origin.
    OriginAxis,
    Plane,
    Circle,
    Cylinder,
    Sphere,
}

/// A frame on the geometry: `along` is the normal or the axis, `across` is square to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Primitive {
    pub(crate) form: Form,
    pub(crate) at: Vec3,
    pub(crate) along: Vec3,
    pub(crate) across: Vec3,
    /// The radius of a circle, a cylinder, or a sphere in cm; zero for the other forms.
    pub(crate) radius: f64,
}

impl Primitive {
    pub(crate) fn new(form: Form, at: Vec3, along: Vec3, radius: f64) -> Self {
        Self {
            form,
            at,
            along,
            across: any_across(along),
            radius,
        }
    }

    pub(crate) fn plane(at: Vec3, normal: Vec3, across: Vec3) -> Self {
        let across = unit_beside(across, normal).unwrap_or_else(|| any_across(normal));
        Self {
            across,
            ..Self::new(Form::Plane, at, normal, 0.0)
        }
    }

    pub(crate) fn from_shape(shape: ReferenceShape) -> Self {
        const UP: Vec3 = [0.0, 0.0, 1.0];
        match shape {
            ReferenceShape::Point { at } => Self::new(Form::Point, at, UP, 0.0),
            ReferenceShape::Line { at, along } => Self::new(Form::Axis, at, along, 0.0),
            ReferenceShape::Circle {
                center,
                normal,
                radius,
            } => Self::new(Form::Circle, center, normal, radius),
            ReferenceShape::Plane { at, normal, across } => Self::plane(at, normal, across),
            ReferenceShape::Cylinder { at, axis, radius } => {
                Self::new(Form::Cylinder, at, axis, radius)
            }
            ReferenceShape::Sphere { center, radius } => {
                Self::new(Form::Sphere, center, UP, radius)
            }
        }
    }

    pub(crate) fn is_plane(&self) -> bool {
        self.form == Form::Plane
    }

    pub(crate) fn has_axis(&self) -> bool {
        matches!(
            self.form,
            Form::Axis | Form::OriginAxis | Form::Circle | Form::Cylinder
        )
    }

    pub(crate) fn is_point(&self) -> bool {
        matches!(self.form, Form::Point | Form::Sphere)
    }

    /// The word for this geometry in a refusal.
    pub(crate) fn word(&self) -> &'static str {
        match self.form {
            Form::Point => "a point",
            Form::Axis => "an axis",
            Form::OriginAxis => "an origin axis",
            Form::Plane => "a plane",
            Form::Circle => "a circular edge",
            Form::Cylinder => "a cylindrical face",
            Form::Sphere => "a spherical face",
        }
    }

    /// This geometry in the assembly. A normal stays square to its surface under a scale, thus it
    /// changes other than an axis does.
    pub(crate) fn placed(&self, pose: &Pose) -> Self {
        let across = placed_direction(pose, self.across);
        let along = if self.has_axis() && self.form != Form::Circle {
            placed_direction(pose, self.along)
        } else {
            placed_normal(pose, self.along)
        };
        let along = unit(along).unwrap_or(self.along);
        Self {
            form: self.form,
            at: placed_point(pose, self.at),
            along,
            across: unit_beside(across, along).unwrap_or_else(|| any_across(along)),
            radius: self.radius * length(across),
        }
    }
}

/// The outward normal after the placement: the cofactor matrix times the normal, with the sign of
/// the determinant, so that a mirror image also looks out of the solid.
fn placed_normal(pose: &Pose, normal: Vec3) -> Vec3 {
    let column = |c: usize| [pose[c], pose[4 + c], pose[8 + c]];
    let [x, y, z] = [column(0), column(1), column(2)];
    let cofactors = [cross(y, z), cross(z, x), cross(x, y)];
    let turned: Vec3 =
        std::array::from_fn(|i| (0..3).map(|c| cofactors[c][i] * normal[c]).sum::<f64>());
    let determinant = (0..3).map(|i| x[i] * cofactors[0][i]).sum::<f64>();
    scaled(turned, determinant.signum())
}
