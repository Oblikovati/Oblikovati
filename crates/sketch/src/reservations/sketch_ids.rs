// SPDX-License-Identifier: GPL-2.0-only
//! Permanent sketch, entity, local constraint, and dimension-name high-water marks.

use std::collections::BTreeMap;

/// Permanent sketch, entity, local constraint and dimension-name marks; never part of an undo snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SketchReservationMarks {
    pub sketch: u64,
    pub entity: u64,
    pub constraints: BTreeMap<u64, u64>,
    /// Next generated dN ordinal per sketch; unlike IDs, the first ordinal is zero.
    pub dimension_names: BTreeMap<u64, u64>,
}
