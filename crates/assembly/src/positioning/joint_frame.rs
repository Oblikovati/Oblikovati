// SPDX-License-Identifier: GPL-2.0-only
//! The frame of a joint origin: its point, its axis, and the direction that it turns to (#4378).

use super::{
    extras::{FacePair, JointExtras},
    primitive::Primitive,
    resolve::{Anchor, resolve},
    vector::{cross, dot, minus, plus, scaled, unit_beside},
};
use crate::{
    document::AssemblyDocument, document_ops::doc_err, eval::ComponentSnapshotRegistry,
    tolerances::POSITION_ANGLE_TOL,
};
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_foundation::DomainError;

/// Finds the geometry that places the two origins of one joint.
#[derive(Clone, Copy)]
pub(super) struct OriginFrames<'a> {
    pub(super) doc: &'a AssemblyDocument,
    pub(super) components: &'a ComponentSnapshotRegistry,
    pub(super) extras: &'a JointExtras,
}

impl OriginFrames<'_> {
    /// The frame of the origin `side` (0 or 1) on the picked geometry of `picked`.
    pub(super) fn placed(
        &self,
        picked: Anchor,
        offsets: [f64; 2],
        side: usize,
    ) -> Result<Primitive, DomainError> {
        let extras = self.extras;
        let mut frame = picked.primitive;
        if let Some(point) = &extras.origin_points[side] {
            frame.at = self.vertex(picked.body, point)?.at;
        }
        let between = extras.origin_faces[side].as_ref();
        let between = between.map(|pair| self.faces(picked.body, pair));
        let frame = origin(frame, offsets, between.transpose()?);
        let turned = extras.alignment[side].as_ref();
        turned.map_or(Ok(frame), |to| self.aligned(picked.body, frame, to))
    }

    fn vertex(&self, body: u64, reference: &ConstraintGeomRef) -> Result<Primitive, DomainError> {
        let found = resolve(self.doc, self.components, reference)?;
        if found.body == body && found.primitive.is_point() {
            return Ok(found.primitive);
        }
        let expected = "expected a vertex of the component of this joint origin";
        Err(refused(found, body, expected))
    }

    /// Turn the frame about its axis to the direction of an edge, an axis, or the normal of a face.
    fn aligned(
        &self,
        body: u64,
        frame: Primitive,
        to: &ConstraintGeomRef,
    ) -> Result<Primitive, DomainError> {
        let found = resolve(self.doc, self.components, to)?;
        let has_direction = found.body == body && !found.primitive.is_point();
        let across = unit_beside(found.primitive.along, frame.along);
        match across.filter(|_| has_direction) {
            Some(across) => Ok(Primitive { across, ..frame }),
            None => {
                let expected = "expected a direction on the component of this joint origin that is \
                                not parallel to the axis of the joint";
                Err(refused(found, body, expected))
            }
        }
    }

    fn faces(&self, body: u64, pair: &FacePair) -> Result<[Primitive; 2], DomainError> {
        let [first, last] = pair;
        let found = [
            resolve(self.doc, self.components, first)?,
            resolve(self.doc, self.components, last)?,
        ];
        let [first, last] = found.map(|anchor| anchor.primitive);
        let on_body = found.iter().all(|anchor| anchor.body == body);
        let flat = first.is_plane() && last.is_plane();
        let slope = cross(first.along, last.along);
        if on_body && flat && slope.iter().all(|part| part.abs() <= POSITION_ANGLE_TOL) {
            return Ok([first, last]);
        }
        let expected = "expected two parallel flat faces of the component of this joint origin";
        let words = [first.word(), last.word()];
        let bodies = found.map(|anchor| anchor.body);
        Err(doc_err(
            "joint origin",
            format!("faces {words:?} of occurrences {bodies:?} for occurrence {body}: {expected}"),
        ))
    }
}

fn refused(found: Anchor, body: u64, expected: &str) -> DomainError {
    let (word, other) = (found.primitive.word(), found.body);
    doc_err(
        "joint origin",
        format!("{word} of occurrence {other} for occurrence {body}: {expected}"),
    )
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
