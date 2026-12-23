// SPDX-License-Identifier: GPL-2.0-only
//! The features of an assembly machine the placed copies of its components, never the components
//! themselves (#4428).

mod participants;
mod tool_part;

use crate::{
    document::AssemblyDocument,
    document_ops::StoredAssemblyFeatureOp,
    eval::{EvaluatedOccurrence, compose_placements},
};
use oblikovati_api::wire::AssemblyFeatureInfo;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use participants::participates;
use std::{collections::BTreeMap, sync::Arc};
use tool_part::ToolParts;

/// A feature can have a subassembly with many parts as its tool; each part has its own number.
const TOOL_NUMBER_BITS: u32 = 16;

/// The reason for each feature that could not change one of its components.
pub(crate) type Failures = BTreeMap<u64, String>;

/// A tool in the frame of the assembly, or in the frame of the component that it machines.
#[derive(Clone)]
struct PlacedTool {
    part: Arc<EvaluatedPart>,
    pose: [f64; 16],
}

impl PlacedTool {
    fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.part, &other.part) && self.pose == other.pose
    }
}

/// What one feature does to one component.
struct Step {
    input: Arc<EvaluatedPart>,
    operation: String,
    tools: Vec<PlacedTool>,
}

impl Step {
    fn is_same(&self, other: &Self) -> bool {
        let mut pairs = self.tools.iter().zip(&other.tools);
        Arc::ptr_eq(&self.input, &other.input)
            && self.operation == other.operation
            && self.tools.len() == other.tools.len()
            && pairs.all(|(a, b)| a.is_same(b))
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn run(&self, feature: u64) -> Outcome {
        let mut part = Arc::clone(&self.input);
        for (index, tool) in (0..).zip(&self.tools) {
            let number = (feature << TOOL_NUMBER_BITS) | index;
            let machined = part.machined(number, &self.operation, &tool.part, &tool.pose);
            part = Arc::new(machined.map_err(|cause| cause.to_string())?);
        }
        Ok(part)
    }
}

type Outcome = Result<Arc<EvaluatedPart>, String>;

/// The last results. A Boolean operation runs again only when its component, its tool, or the
/// placement of the two to each other changed.
#[derive(Default)]
pub(crate) struct Machining {
    tools: ToolParts,
    done: BTreeMap<(Vec<u64>, u64), (Step, Outcome)>,
}

impl Machining {
    /// Run the active features on `placed` in their order. A component that a feature cannot
    /// change keeps its shape, and the reason is in the result.
    pub(crate) fn run(
        &mut self,
        doc: &AssemblyDocument,
        placed: &mut [EvaluatedOccurrence],
    ) -> Result<Failures, DomainError> {
        let mut failures = Failures::new();
        let mut last = std::mem::take(&mut self.done);
        // The tool of a proxy cut is the component as its own document has it.
        let sources = match doc.has_active_features() {
            true => placed.to_vec(),
            false => return Ok(failures),
        };
        for (feature, op) in doc.active_features() {
            let changed = self.tools.of(feature.id, op, &sources).and_then(|tools| {
                self.machine_all(feature, (operation(op), &tools), placed, &mut last)
            });
            if let Err(cause) = changed {
                let _ = failures.insert(feature.id, cause);
            }
        }
        for occurrence in placed.iter_mut() {
            occurrence.bodies = occurrence.part.assembly_body_summaries()?;
        }
        Ok(failures)
    }

    /// Machine each participant; one that fails does not stop the others.
    fn machine_all(
        &mut self,
        feature: &AssemblyFeatureInfo,
        (operation, tools): (&str, &[PlacedTool]),
        placed: &mut [EvaluatedOccurrence],
        last: &mut BTreeMap<(Vec<u64>, u64), (Step, Outcome)>,
    ) -> Result<(), String> {
        let mut outcome = Ok(());
        for occurrence in placed.iter_mut() {
            if !participates(feature, occurrence) {
                continue;
            }
            let key = (occurrence.occurrence_path.clone(), feature.id);
            let step = step(occurrence, operation, tools);
            let (step, machined) = match last.remove(&key) {
                Some((old, outcome)) if old.is_same(&step) => (old, outcome),
                _ => {
                    let machined = step.run(feature.id);
                    (step, machined)
                }
            };
            match &machined {
                Ok(part) => occurrence.part = Arc::clone(part),
                Err(cause) => {
                    let name = occurrence.name_path.join("/");
                    outcome = outcome.and(Err(format!("component {name:?}: {cause}")));
                }
            }
            let _ = self.done.insert(key, (step, machined));
        }
        outcome
    }
}

fn step(occurrence: &EvaluatedOccurrence, operation: &str, tools: &[PlacedTool]) -> Step {
    let into_part = inverse(&occurrence.world_transform);
    let tools = tools.iter().map(|tool| PlacedTool {
        part: Arc::clone(&tool.part),
        pose: compose_placements(&into_part, &tool.pose),
    });
    Step {
        input: Arc::clone(&occurrence.part),
        operation: operation.to_owned(),
        tools: tools.collect(),
    }
}

/// The inverse of a rotation, with or without a mirror image, and a translation. The part refuses
/// a placement with a scale, thus the inverse needs no division.
fn inverse(m: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    out[15] = 1.0;
    for row in 0..3 {
        for column in 0..3 {
            out[4 * row + column] = m[4 * column + row];
        }
        out[4 * row + 3] = -(0..3).map(|i| m[4 * i + row] * m[4 * i + 3]).sum::<f64>();
    }
    out
}

fn operation(op: &StoredAssemblyFeatureOp) -> &str {
    match op {
        StoredAssemblyFeatureOp::BoxCut { operation, .. }
        | StoredAssemblyFeatureOp::Extrude { operation, .. }
        | StoredAssemblyFeatureOp::Revolve { operation, .. }
        | StoredAssemblyFeatureOp::Sweep { operation, .. }
        | StoredAssemblyFeatureOp::ProxyCut { operation, .. } => operation,
        _ => "difference",
    }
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
        let end = state.end_of_features.unwrap_or(state.features.len());
        let before_end = state.features.iter().take(end);
        before_end
            .filter(|feature| !feature.suppressed)
            .filter_map(|feature| Some((feature, state.feature_ops.get(&feature.id)?)))
    }
}
