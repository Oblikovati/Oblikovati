// SPDX-License-Identifier: GPL-2.0-only
//! The pattern features of an evaluated part, for the component patterns that follow them (#4378).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    feature::{FeatureId, move_body::ResolvedBodyMotion, part::PatternTrace},
    kernel::{NamedSolid, body_queries::decode_hex_key},
};
use oblikovati_foundation::DomainError;

const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

impl EvaluatedPart {
    /// The pattern that made the face `entity` (a hexadecimal reference key), or that repeats it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(part.pattern_of_face("0a").is_err(), "the part has no pattern");
    /// ```
    pub fn pattern_of_face(&self, entity: &str) -> Result<u64, DomainError> {
        let refused = |cause: &str| {
            let expected = "expected a face of a pattern feature, or of a feature that a pattern \
                            repeats";
            eval_err("feature pattern", format!("{entity:?}: {expected}{cause}"))
        };
        let key = decode_hex_key(entity).map_err(|cause| refused(&format!(" ({cause})")))?;
        let is_own = |(feature, trace): &(FeatureId, &PatternTrace)| {
            let mut makers = trace.sources.clone();
            makers.push(*feature);
            NamedSolid::is_face_of(&key, &makers)
        };
        let found = self.evaluation().pattern_traces().find(is_own);
        found.map(|(id, _)| id.0).ok_or_else(|| refused(""))
    }

    /// The name of a pattern feature, for example "Rectangular Pattern1".
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(part.pattern_name(7).is_err(), "the part has no pattern");
    /// ```
    pub fn pattern_name(&self, feature: u64) -> Result<String, DomainError> {
        let _ = self.pattern_trace(feature)?;
        let source = self.evaluation().replay_snapshot();
        let found = source.and_then(|source| source.work_geometry.get(FeatureId(feature)).ok());
        let name = found.map(|found| found.name().to_owned());
        name.ok_or_else(|| no_pattern(feature))
    }

    /// The motions (row-major matrices, cm) from the sources of a pattern feature to its copies, in
    /// the order of the pattern. The place of the sources is not in the list.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(part.pattern_motions(7).is_err(), "the part has no pattern");
    /// ```
    pub fn pattern_motions(&self, feature: u64) -> Result<Vec<[f64; 16]>, DomainError> {
        let motions = self.pattern_trace(feature)?.motions.as_ref();
        let motions = motions.map_err(|cause| eval_err(format!("pattern {feature}"), cause))?;
        Ok(motions.iter().map(matrix).collect())
    }

    fn pattern_trace(&self, feature: u64) -> Result<&PatternTrace, DomainError> {
        let mut traces = self.evaluation().pattern_traces();
        let found = traces.find(|(id, _)| id.0 == feature);
        found
            .map(|(_, trace)| trace)
            .ok_or_else(|| no_pattern(feature))
    }
}

fn no_pattern(feature: u64) -> DomainError {
    let expected = "expected a pattern feature of the part without a failure";
    eval_err("feature pattern", format!("feature {feature}: {expected}"))
}

fn matrix(motion: &ResolvedBodyMotion) -> [f64; 16] {
    let at = motion.moved([0.0; 3]);
    let columns = AXES.map(|axis| motion.moved(axis));
    std::array::from_fn(|cell| match (cell / 4, cell % 4) {
        (3, column) => f64::from(u8::from(column == 3)),
        (row, 3) => at[row],
        (row, column) => columns[column][row] - at[row],
    })
}
