// SPDX-License-Identifier: GPL-2.0-only
//! The frames, the equations, and the positions of one joint record.

use super::{
    constraint::require_two_bodies,
    equation::Equation,
    extras::{FacePair, JointExtras, LockedFrame},
    pose::{Pose, direction_in_component, point_in_component},
    primitive::{Form, Primitive},
    relation::{Relation, RelationId},
    resolve::{Anchor, resolve},
    vector::{cross, dot, minus, plus, scaled, signed_angle},
};
use crate::{
    document::AssemblyDocument, document_ops::doc_err, eval::ComponentSnapshotRegistry,
    tolerances::POSITION_ANGLE_TOL,
};
use oblikovati_api::wire::JointInfo;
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
        doc: &AssemblyDocument,
        components: &ComponentSnapshotRegistry,
        row: &JointInfo,
        extras: &JointExtras,
    ) -> Result<Self, DomainError> {
        let mut a = resolve(doc, components, &row.a)?;
        let mut b = resolve(doc, components, &row.b)?;
        require_two_bodies(&row.name, a.body, b.body)?;
        let one = [row.origin_one_x_offset, row.origin_one_y_offset];
        let two = [row.origin_two_x_offset, row.origin_two_y_offset];
        let [first, second] = &extras.origin_faces;
        a.primitive = origin(a.primitive, one, faces(doc, components, a.body, first)?);
        b.primitive = origin(b.primitive, two, faces(doc, components, b.body, second)?);
        Ok(Self {
            row: row.clone(),
            a,
            b,
            locked: extras.locked.filter(|_| row.locked),
        })
    }

    const fn sense(&self) -> f64 {
        if self.row.flip { -1.0 } else { 1.0 }
    }

    pub(super) const fn release(&mut self) {
        self.locked = None;
    }

    /// The equations of the joint. A locked joint holds the complete relative placement.
    pub(crate) fn relation(&self) -> Relation {
        let id = RelationId::Joint(self.row.id);
        let Some(frame) = self.locked else {
            return Relation::new(id, self.a, self.b, self.free_rows());
        };
        let held = Anchor {
            body: self.a.body,
            primitive: Primitive {
                form: Form::Plane,
                at: frame.at,
                along: frame.along,
                across: frame.across,
                radius: 0.0,
            },
        };
        let rows = vec![
            Equation::SameDirection { sense: 1.0 },
            Equation::Roll { angle: 0.0 },
            Equation::Seated { gap: 0.0 },
        ];
        Relation::new(id, held, self.b, rows)
    }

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

    /// The bound that `value` violates, if there is one.
    pub(crate) fn violated_bound(&self, variable: JointVariable, value: f64) -> Option<f64> {
        let limits = self.row.limits.as_deref()?;
        let (low, high) = match variable {
            JointVariable::Linear => (
                limits.has_linear_min.then_some(limits.linear_min),
                limits.has_linear_max.then_some(limits.linear_max),
            ),
            JointVariable::Angular => (
                limits.has_angular_min.then_some(limits.angular_min),
                limits.has_angular_max.then_some(limits.angular_max),
            ),
        };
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

/// The joint origin on the picked geometry: moved in its plane, or centred between two faces.
fn origin(picked: Primitive, [x, y]: [f64; 2], between: Option<[Primitive; 2]>) -> Primitive {
    let second = cross(picked.along, picked.across);
    let mut at = plus(picked.at, plus(scaled(picked.across, x), scaled(second, y)));
    if let Some([first, last]) = between {
        let middle = scaled(plus(first.at, last.at), 0.5);
        let excess = dot(minus(at, middle), first.along);
        at = minus(at, scaled(first.along, excess));
    }
    Primitive { at, ..picked }
}

fn faces(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    body: u64,
    pair: &Option<FacePair>,
) -> Result<Option<[Primitive; 2]>, DomainError> {
    let Some([first, last]) = pair else {
        return Ok(None);
    };
    let found = [
        resolve(doc, components, first)?,
        resolve(doc, components, last)?,
    ];
    let [first, last] = found.map(|anchor| anchor.primitive);
    let on_body = found.iter().all(|anchor| anchor.body == body);
    let flat = first.is_plane() && last.is_plane();
    let slope = cross(first.along, last.along);
    if on_body && flat && slope.iter().all(|part| part.abs() <= POSITION_ANGLE_TOL) {
        return Ok(Some([first, last]));
    }
    let expected = "expected two parallel flat faces of the component of this joint origin";
    let words = [first.word(), last.word()];
    let bodies = found.map(|anchor| anchor.body);
    Err(doc_err(
        "joint origin",
        format!("faces {words:?} of occurrences {bodies:?} for occurrence {body}: {expected}"),
    ))
}
