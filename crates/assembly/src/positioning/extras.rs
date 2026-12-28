// SPDX-License-Identifier: GPL-2.0-only
//! What a relationship must remember and its wire record cannot say (#4380).

use super::vector::Vec3;
use oblikovati_api::wire::ConstraintGeomRef;
use serde::{Deserialize, Serialize};

/// The two faces between which a joint origin is centred.
pub(crate) type FacePair = [ConstraintGeomRef; 2];

/// The inputs of a constraint after its two sides.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ConstraintExtras {
    /// The place of the relationship in the order of creation, for constraints and joints together.
    pub(crate) sequence: u64,
    /// The plane of a symmetry, or the reference vector of an angle.
    pub(crate) third: Option<ConstraintGeomRef>,
    /// The axis of a directed angle in the frame of the side `a`. It is captured one time, because
    /// the sign of the angle would change with an axis that follows the components.
    pub(crate) about: Option<Vec3>,
    /// All parameters of a custom constraint.
    pub(crate) params: Vec<f64>,
    /// The view shows the glyph of the relationship.
    pub(crate) shown: bool,
    /// An Insert constraint holds rotation around its axis fixed.
    pub(crate) lock_rotation: bool,
}

/// The inputs of a joint after its two sides.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct JointExtras {
    pub(crate) sequence: u64,
    /// The faces of each origin in the mode "betweenTwoFaces".
    pub(crate) origin_faces: [Option<FacePair>; 2],
    /// The vertex where each origin is. The side of the joint gives only the directions there.
    pub(crate) origin_points: [Option<ConstraintGeomRef>; 2],
    /// The geometry that each origin turns to. Without it the origin has the direction of its side.
    pub(crate) alignment: [Option<ConstraintGeomRef>; 2],
    /// The second component has a half turn about the axis of the joint.
    pub(crate) inverted: bool,
    /// Where the side `b` was in the frame of the side `a` when the user locked the joint.
    pub(crate) locked: Option<LockedFrame>,
    /// The view shows the glyph of the relationship.
    pub(crate) shown: bool,
}

/// The joint frame of the side `b`, in the component of the side `a`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct LockedFrame {
    pub(crate) at: Vec3,
    pub(crate) along: Vec3,
    pub(crate) across: Vec3,
}
