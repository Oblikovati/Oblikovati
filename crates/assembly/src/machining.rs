// SPDX-License-Identifier: GPL-2.0-only
//! The features of an assembly machine the placed copies of its components, never the components
//! themselves (#4428).

mod participants;
mod references;
mod sketch_tool;
mod step;
mod tool_part;

use crate::{
    document::AssemblyDocument, document_ops::StoredAssemblyFeatureOp, eval::EvaluatedOccurrence,
};
use oblikovati_api::wire::AssemblyFeatureInfo;
use oblikovati_foundation::DomainError;
use participants::participates;
use references::FoundReferences;
use std::collections::{BTreeMap, BTreeSet};
use step::{Outcome, Step, Work};
use tool_part::ToolParts;

/// The reason for each feature that could not change one of its components.
pub(crate) type Failures = BTreeMap<u64, String>;

type Done = BTreeMap<(Vec<u64>, u64), (Step, Outcome)>;

/// The last results. A Boolean operation runs again only when its component, its tool, or the
/// placement of the two to each other changed.
#[derive(Default)]
pub(crate) struct Machining {
    tools: ToolParts,
    done: Done,
}

impl Machining {
    /// Run the active features on `placed` in their order. A component that a feature cannot
    /// change keeps its shape, and the reason is in the result.
    pub(crate) fn run(
        &mut self,
        doc: &AssemblyDocument,
        placed: &mut [EvaluatedOccurrence],
    ) -> Result<Failures, DomainError> {
        let (mut failures, mut last) = (Failures::new(), std::mem::take(&mut self.done));
        if !doc.has_active_features() {
            return Ok(failures);
        }
        // The tool of a proxy cut is the component as its own document has it.
        let sources = placed.to_vec();
        for (feature, op) in doc.active_features() {
            let work = self.tools.work_of(feature.id, op, (doc, &sources));
            if let Err(c) = work.and_then(|w| self.machine_all(feature, &w, placed, &mut last)) {
                failures.insert(feature.id, c);
            }
        }
        refresh_body_summaries(placed)?;
        Ok(failures)
    }

    /// Machine each participant; one that fails does not stop the others.
    fn machine_all(
        &mut self,
        feature: &AssemblyFeatureInfo,
        work: &Work,
        placed: &mut [EvaluatedOccurrence],
        last: &mut Done,
    ) -> Result<(), String> {
        let mut outcome = Ok(());
        let mut found = FoundReferences::default();
        for occurrence in placed.iter_mut().filter(|it| participates(feature, it)) {
            match self.machine(feature.id, work, occurrence, last) {
                Ok(references) => found.add(occurrence, references),
                Err(cause) => {
                    let name = occurrence.name_path.join("/");
                    outcome = outcome.and(Err(format!("component {name:?}: {cause}")));
                }
            }
        }
        outcome.and_then(|()| found.require_all(work.references()))
    }

    /// The positions of the references that the component has.
    fn machine(
        &mut self,
        feature: u64,
        work: &Work,
        occurrence: &mut EvaluatedOccurrence,
        last: &mut Done,
    ) -> Result<BTreeSet<usize>, String> {
        let key = (occurrence.occurrence_path.clone(), feature);
        let (step, outcome) =
            cached_or_run(feature, Step::new(occurrence, work), last.remove(&key));
        let changed = outcome.clone();
        self.done.insert(key, (step, outcome));
        let (part, found) = changed?;
        occurrence.part = part;
        Ok(found)
    }
}

fn cached_or_run(feature: u64, step: Step, prior: Option<(Step, Outcome)>) -> (Step, Outcome) {
    match prior {
        Some((old, out)) if old.is_same(&step) => (old, out),
        _ => {
            let out = step.run(feature);
            (step, out)
        }
    }
}

fn refresh_body_summaries(placed: &mut [EvaluatedOccurrence]) -> Result<(), DomainError> {
    for occurrence in placed.iter_mut() {
        occurrence.bodies = occurrence.part.assembly_body_summaries()?;
    }
    Ok(())
}

impl AssemblyDocument {
    /// True when the assembly has a feature that is not suppressed and is before the end marker.
    ///
    /// # Example
    /// ```
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(!oblikovati_assembly::AssemblyDocument::new(id, "A").has_active_features());
    /// ```
    pub fn has_active_features(&self) -> bool {
        self.active_features().next().is_some()
    }

    fn active_features(
        &self,
    ) -> impl Iterator<Item = (&AssemblyFeatureInfo, &StoredAssemblyFeatureOp)> {
        let state = self.wire_state();
        let end = state.aux.end_of_features.unwrap_or(state.features.len());
        let before_end = state.features.iter().take(end);
        before_end
            .filter(|feature| !feature.suppressed)
            .filter_map(|feature| Some((feature, state.feature_ops.get(&feature.id)?)))
    }
}
