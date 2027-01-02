// SPDX-License-Identifier: GPL-2.0-only
//! The frames, the equations, and the positions of one joint record.

use super::{
    constraint::require_two_bodies,
    equation::Equation,
    extras::{JointExtras, LockedFrame},
    joint_frame::OriginFrames,
    pose::{Pose, direction_in_component, point_in_component},
    primitive::{Form, Primitive},
    relation::{Relation, RelationId},
    resolve::{Anchor, GeometrySource},
    state::Placements,
    vector::{Vec3, dot, minus, scaled, signed_angle},
};
use crate::{document::AssemblyDocument, eval::ComponentSnapshotRegistry};
use oblikovati_api::wire::{JointInfo, JointLimits};
use oblikovati_foundation::DomainError;
use std::f64::consts::TAU;

/// The coordinate along which a joint can move.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum JointVariable {
    Linear,
    Angular,
}

/// A joint with its two frames resolved on the present geometry.
#[derive(Clone, Debug)]
pub(crate) struct JointModel {
    pub(crate) row: JointInfo,
    pub(crate) a: Anchor,
    pub(crate) b: Anchor,
    locked: Option<LockedFrame>,
    /// The motions whose limits the user just changed.
    has_new_limits: Vec<JointVariable>,
}

/// The variables that the user can set, limit, and drive on a joint of this type.
pub(crate) fn joint_variables(kind: &str) -> &'static [JointVariable] {
    match kind {
        "rotational" => &[JointVariable::Angular],
        "slider" => &[JointVariable::Linear],
        "cylindrical" => &[JointVariable::Angular, JointVariable::Linear],
        _ => &[],
    }
}

/// Where the first origin of the joint `id` is in the assembly; none when its geometry is not there.
pub(crate) fn joint_frame(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    id: u64,
) -> Option<[Vec3; 3]> {
    let state = doc.wire_state();
    let row = state.joints.iter().find(|row| row.id == id)?;
    let extras = state.joint_extras.get(&id).cloned().unwrap_or_default();
    let model = JointModel::resolve(&GeometrySource::new(doc, components), row, &extras).ok()?;
    Some(model.frame(&Placements::read(doc).ok()?))
}

/// The number of motions that a joint of this type permits between its two components.
pub(crate) fn joint_freedom(kind: &str) -> i64 {
    match kind {
        "rotational" | "slider" => 1,
        "cylindrical" => 2,
        "planar" | "ball" => 3,
        _ => 0,
    }
}

impl JointModel {
    pub(crate) fn resolve(
        source: &GeometrySource<'_>,
        row: &JointInfo,
        extras: &JointExtras,
    ) -> Result<Self, DomainError> {
        let (a, b) = place_joint_anchors(source, row, extras)?;
        Ok(Self {
            row: row.clone(),
            a,
            b,
            locked: extras.locked.filter(|_| row.locked),
            has_new_limits: Vec::new(),
        })
    }
}

fn place_joint_anchors(
    source: &GeometrySource<'_>,
    row: &JointInfo,
    extras: &JointExtras,
) -> Result<(Anchor, Anchor), DomainError> {
    let (mut a, mut b) = (source.anchor(&row.a)?, source.anchor(&row.b)?);
    require_two_bodies(&row.name, a.body, b.body)?;
    let frames = OriginFrames { source, extras };
    a.primitive = frames.placed(a, [row.origin_one_x_offset, row.origin_one_y_offset], 0)?;
    b.primitive = frames.placed(b, [row.origin_two_x_offset, row.origin_two_y_offset], 1)?;
    if extras.inverted {
        b.primitive.across = scaled(b.primitive.across, -1.0);
    }
    Ok((a, b))
}

impl JointModel {
    /// Bring the joint into the limits that the user just gave to `variable`.
    pub(super) fn enforce_limits(&mut self, variable: JointVariable) {
        self.has_new_limits.push(variable);
    }

    const fn rest(&self, variable: JointVariable) -> f64 {
        match variable {
            JointVariable::Linear => self.row.linear_position,
            JointVariable::Angular => self.row.angular_position,
        }
    }

    const fn sense(&self) -> f64 {
        if self.row.flip { -1.0 } else { 1.0 }
    }

    pub(super) const fn release(&mut self) {
        self.locked = None;
    }

    /// The place of the first origin in the assembly, its axis, and the direction of the zero turn.
    fn frame(&self, placements: &Placements) -> [Vec3; 3] {
        let own = self.a.primitive.placed(placements.pose(self.a.body));
        [own.at, own.along, own.across]
    }

    /// The equations of the joint. A locked joint holds the complete relative placement.
    pub(crate) fn relation(&self) -> Relation {
        let id = RelationId::Joint(self.row.id);
        let Some(frame) = self.locked else {
            return Relation::new(id, self.a, self.b, self.free_rows());
        };
        let held = Anchor {
            body: self.a.body,
            primitive: locked_plane(frame),
        };
        let rows = vec![
            Equation::SameDirection { sense: 1.0 },
            Equation::Roll { angle: 0.0 },
            Equation::Seated { gap: 0.0 },
        ];
        Relation::new(id, held, self.b, rows)
    }
}

fn locked_plane(frame: super::extras::LockedFrame) -> Primitive {
    Primitive {
        form: Form::Plane,
        at: frame.at,
        along: frame.along,
        across: frame.across,
        radius: 0.0,
    }
}

impl JointModel {
    fn free_rows(&self) -> Vec<Equation> {
        let gap = self.row.gap;
        let facing = Equation::SameDirection {
            sense: self.sense(),
        };
        let roll = Equation::Roll { angle: 0.0 };
        match self.row.type_.as_str() {
            "rotational" => vec![facing, Equation::Seated { gap }],
            "slider" => vec![facing, roll, Equation::OnAxis],
            "cylindrical" => vec![facing, Equation::OnAxis],
            "planar" => vec![facing, Equation::Gap { value: gap }],
            "ball" => vec![Equation::Seated { gap: 0.0 }],
            _ => vec![facing, roll, Equation::Seated { gap }],
        }
    }

    /// The turn that the joint permits, but that a new orientation gives to the component one time.
    pub(super) fn orientation(&self) -> Vec<Equation> {
        let facing = Equation::SameDirection {
            sense: self.sense(),
        };
        let roll = Equation::Roll {
            angle: self.row.angular_position,
        };
        match self.row.type_.as_str() {
            "ball" => vec![facing, roll],
            "rotational" | "cylindrical" | "planar" => vec![roll],
            _ => Vec::new(),
        }
    }

    /// The equation that holds `variable` at `value`.
    pub(crate) fn pin(&self, variable: JointVariable, value: f64) -> Equation {
        match variable {
            JointVariable::Linear => Equation::Gap {
                value: self.row.gap + value,
            },
            JointVariable::Angular => Equation::Roll { angle: value },
        }
    }

    /// Where the joint is now. An angle is the one nearest to `near`, thus a joint that turned more
    /// than half a turn does not jump back.
    pub(crate) fn position(&self, poses: [&Pose; 2], variable: JointVariable, near: f64) -> f64 {
        let (a, b) = (
            self.a.primitive.placed(poses[0]),
            self.b.primitive.placed(poses[1]),
        );
        match variable {
            JointVariable::Linear => dot(minus(b.at, a.at), a.along) - self.row.gap,
            JointVariable::Angular => {
                let angle = signed_angle(a.across, b.across, a.along);
                angle + ((near - angle) / TAU).round() * TAU
            }
        }
    }

    /// The bound that `value` violates, if there is one. A joint that the user put past a single
    /// limit can stay there, but it does not go farther; a closed interval `[low, high]` always
    /// clamps `value`.
    pub(crate) fn violated_bound(&self, variable: JointVariable, value: f64) -> Option<f64> {
        let (mut low, mut high) = bounds(self.row.limits.as_deref()?, variable);
        let is_closed = low.is_some() && high.is_some();
        if !self.has_new_limits.contains(&variable) && !is_closed {
            let rest = self.rest(variable);
            low = low.map(|bound| bound.min(rest));
            high = high.map(|bound| bound.max(rest));
        }
        let margin = crate::tolerances::LIMIT_TOL;
        low.filter(|bound| value < bound - margin)
            .or_else(|| high.filter(|bound| value > bound + margin))
    }

    /// Capture where the side `b` is, for a lock.
    pub(crate) fn capture(&self, poses: [&Pose; 2]) -> LockedFrame {
        let b = self.b.primitive.placed(poses[1]);
        LockedFrame {
            at: point_in_component(poses[0], b.at),
            along: direction_in_component(poses[0], b.along),
            across: direction_in_component(poses[0], b.across),
        }
    }
}

/// The smaller and the larger limit of a motion. The window keeps a start after the end, thus the
/// two can have the opposite order.
pub(crate) fn bounds(limits: &JointLimits, variable: JointVariable) -> (Option<f64>, Option<f64>) {
    let (first, last) = match variable {
        JointVariable::Linear => (
            limits.has_linear_min.then_some(limits.linear_min),
            limits.has_linear_max.then_some(limits.linear_max),
        ),
        JointVariable::Angular => (
            limits.has_angular_min.then_some(limits.angular_min),
            limits.has_angular_max.then_some(limits.angular_max),
        ),
    };
    match (first, last) {
        (Some(first), Some(last)) => (Some(first.min(last)), Some(first.max(last))),
        ends => ends,
    }
}

#[cfg(test)]
#[path = "joint_tests.rs"]
mod tests;
