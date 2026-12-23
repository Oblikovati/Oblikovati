// SPDX-License-Identifier: GPL-2.0-only
//! Row-major placements of components, and the rigid motions that the solver adds to them.

use super::vector::{Vec3, dot, minus, plus, turned, unit};
use crate::eval::transform_point;

pub(crate) type Pose = [f64; 16];

pub(crate) const IDENTITY: Pose = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// A turn about a pivot, and then a shift. The solver moves a placement only with this, thus a
/// scale or a mirror image in the placement stays as it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RigidMotion {
    pub(crate) pivot: Vec3,
    pub(crate) axis: Vec3,
    pub(crate) angle: f64,
    pub(crate) shift: Vec3,
}

impl RigidMotion {
    fn direction(&self, a: Vec3) -> Vec3 {
        turned(a, self.axis, self.angle)
    }

    fn point(&self, at: Vec3) -> Vec3 {
        let turned = self.direction(minus(at, self.pivot));
        plus(plus(self.pivot, self.shift), turned)
    }

    /// Move a placement by this motion of the assembly space.
    pub(crate) fn applied_to(&self, pose: &Pose) -> Pose {
        let column = |c: usize| self.direction([pose[c], pose[4 + c], pose[8 + c]]);
        let [x, y, z] = [column(0), column(1), column(2)];
        let at = self.point([pose[3], pose[7], pose[11]]);
        [
            x[0], y[0], z[0], at[0], x[1], y[1], z[1], at[1], x[2], y[2], z[2], at[2], 0.0, 0.0,
            0.0, 1.0,
        ]
    }
}

pub(crate) fn placed_point(pose: &Pose, at: Vec3) -> Vec3 {
    transform_point(pose, at)
}

/// A direction of the component in the assembly, not normalized.
pub(crate) fn placed_direction(pose: &Pose, along: Vec3) -> Vec3 {
    let row = |r: usize| dot([pose[4 * r], pose[4 * r + 1], pose[4 * r + 2]], along);
    [row(0), row(1), row(2)]
}

/// The point of the assembly `at` in the frame of the component.
pub(crate) fn point_in_component(pose: &Pose, at: Vec3) -> Vec3 {
    crate::occurrence_frame::solve(pose, minus(at, [pose[3], pose[7], pose[11]]))
}

/// The unit direction in the component that `along` of the assembly comes from.
pub(crate) fn direction_in_component(pose: &Pose, along: Vec3) -> Vec3 {
    unit(crate::occurrence_frame::solve(pose, along)).unwrap_or(along)
}
