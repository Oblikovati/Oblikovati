// SPDX-License-Identifier: GPL-2.0-only
//! The placements that the solver reads from the document and writes back to it.

use super::pose::{IDENTITY, Pose};
use crate::{
    assembly::AssemblyOccurrenceRecipe, document::AssemblyDocument, document_ops::doc_err,
};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

/// The placement of each occurrence, and which of them the solver can move.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placements {
    poses: BTreeMap<u64, Pose>,
    movable: BTreeSet<u64>,
    /// The last known angle of each joint, which counts complete turns.
    angles: BTreeMap<u64, f64>,
}

impl Placements {
    pub(crate) fn read(doc: &AssemblyDocument) -> Result<Self, DomainError> {
        let rows = doc.occurrences();
        let poses = rows.iter().map(|row| Ok((row.session_id, cells(row)?)));
        let movable = rows.iter().filter(|row| !row.grounded && !row.suppressed);
        let joints = doc.wire_state().joints.iter();
        Ok(Self {
            angles: joints.map(|row| (row.id, row.angular_position)).collect(),
            poses: poses.collect::<Result<_, DomainError>>()?,
            movable: movable.map(|row| row.session_id).collect(),
        })
    }

    /// The placement of an occurrence; the assembly itself (zero) is at the origin.
    pub(crate) fn pose(&self, body: u64) -> &Pose {
        self.poses.get(&body).unwrap_or(&IDENTITY)
    }

    pub(crate) fn is_movable(&self, body: u64) -> bool {
        self.movable.contains(&body)
    }

    pub(crate) const fn movable(&self) -> &BTreeSet<u64> {
        &self.movable
    }

    pub(crate) fn poses(&self) -> impl Iterator<Item = (&u64, &Pose)> {
        self.poses.iter()
    }

    pub(crate) fn angle(&self, joint: u64) -> f64 {
        self.angles.get(&joint).copied().unwrap_or_default()
    }

    pub(crate) fn set_angle(&mut self, joint: u64, angle: f64) {
        let _ = self.angles.insert(joint, angle);
    }

    pub(crate) fn set(&mut self, body: u64, pose: Pose) {
        let _ = self.poses.insert(body, pose);
    }

    /// Write each changed placement; a document without a change keeps its generation.
    pub(crate) fn write(&self, doc: &mut AssemblyDocument) -> Result<(), DomainError> {
        for body in &self.movable {
            let pose = self.pose(*body);
            if cells(doc.find_occurrence(*body)?)? != *pose {
                doc.set_occurrence_transform(*body, pose.to_vec())?;
            }
        }
        Ok(())
    }
}

/// The placement of one occurrence, or the identity for the assembly itself.
pub(crate) fn pose_of(doc: &AssemblyDocument, body: u64) -> Result<Pose, DomainError> {
    if body == 0 {
        return Ok(IDENTITY);
    }
    cells(doc.find_occurrence(body)?)
}

fn cells(row: &AssemblyOccurrenceRecipe) -> Result<Pose, DomainError> {
    let placement = row
        .placement()
        .map_err(|cause| doc_err("placement", cause))?;
    Ok(placement.cells)
}
