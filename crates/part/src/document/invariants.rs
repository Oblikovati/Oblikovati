// SPDX-License-Identifier: GPL-2.0-only
//! Cross-field invariants enforced atomically by `PartDocument` over the real Part feature graph.

use crate::feature::{FeatureReadKey, FeatureSequence, part::PartFeatureDefinition};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;

pub(super) fn validate_feature_reads(
    definition: &PartFeatureDefinition,
    features: &FeatureSequence<PartFeatureDefinition>,
    sketches: &DocumentSketches,
    parameters: &ParameterSheet,
) -> Result<(), DomainError> {
    let reads = definition.reads();
    for key in reads.keys() {
        match key {
            FeatureReadKey::Sketch(id) => require_sketch_exists(*id, sketches)?,
            FeatureReadKey::Parameter(id) => require_parameter_exists(*id, parameters)?,
            FeatureReadKey::Feature(id) => require_feature_exists(*id, features)?,
        }
    }
    Ok(())
}

fn require_sketch_exists(id: u64, sketches: &DocumentSketches) -> Result<(), DomainError> {
    if sketches.sketch_ids().contains(&id) {
        return Ok(());
    }
    Err(DomainError::Validation {
        subject: format!("feature sketch reference {id}"),
        expected: "an existing sketch in the document".into(),
    })
}

fn require_parameter_exists(id: u64, parameters: &ParameterSheet) -> Result<(), DomainError> {
    if parameters.get(id).is_some() {
        return Ok(());
    }
    Err(DomainError::Validation {
        subject: format!("feature parameter reference {id}"),
        expected: "an existing parameter in the document".into(),
    })
}

fn require_feature_exists(
    id: oblikovati_foundation::DatumFeatureId,
    features: &FeatureSequence<PartFeatureDefinition>,
) -> Result<(), DomainError> {
    if features.get(id).is_ok() {
        return Ok(());
    }
    Err(DomainError::Validation {
        subject: format!("feature upstream reference {id:?}"),
        expected: "an existing upstream feature in the document".into(),
    })
}

pub(super) fn require_sketch_unreferenced(
    sketch_id: u64,
    features: &FeatureSequence<PartFeatureDefinition>,
) -> Result<(), DomainError> {
    let key = FeatureReadKey::Sketch(sketch_id);
    for feature in features.features() {
        if feature.definition().reads().keys().contains(&key) {
            return Err(DomainError::Validation {
                subject: format!("delete sketch {sketch_id}"),
                expected: format!("unreferenced by feature {:?}", feature.id()),
            });
        }
    }
    Ok(())
}

pub(super) fn require_parameter_unreferenced(
    param_id: u64,
    features: &FeatureSequence<PartFeatureDefinition>,
) -> Result<(), DomainError> {
    let key = FeatureReadKey::Parameter(param_id);
    for feature in features.features() {
        if feature.definition().reads().keys().contains(&key) {
            return Err(DomainError::Validation {
                subject: format!("delete parameter {param_id}"),
                expected: format!("unreferenced by feature {:?}", feature.id()),
            });
        }
    }
    Ok(())
}
