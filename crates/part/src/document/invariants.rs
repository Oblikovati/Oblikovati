// SPDX-License-Identifier: GPL-2.0-only
//! Cross-field invariants enforced atomically by `PartDocument` over the real Part feature graph.

use crate::feature::{FeatureId, FeatureReadKey, FeatureSequence, part::PartFeatureDefinition};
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

/// Only a feature for which `needs_it` is true keeps the sketch.
pub(super) fn require_sketch_unreferenced(
    sketch_id: u64,
    features: &FeatureSequence<PartFeatureDefinition>,
    needs_it: impl Fn(FeatureId) -> bool,
) -> Result<(), DomainError> {
    let key = FeatureReadKey::Sketch(sketch_id);
    for feature in features.features() {
        if needs_it(feature.id()) && feature.definition().reads().keys().contains(&key) {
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

pub(super) fn require_feature_unreferenced_by_sketches(
    feature_id: oblikovati_foundation::DatumFeatureId,
    sketches: &DocumentSketches,
) -> Result<(), DomainError> {
    let key = FeatureReadKey::Feature(feature_id);
    for sketch in sketches.sketches() {
        if sketch.read_footprint().keys().contains(&key) {
            return Err(DomainError::Validation {
                subject: format!("delete feature {feature_id:?}"),
                expected: format!("unreferenced by sketch {:?}", sketch.id()),
            });
        }
    }
    Ok(())
}

pub(super) fn require_owned_scalars_unreferenced(
    feature_id: oblikovati_foundation::DatumFeatureId,
    scalars: &[u64],
    features: &FeatureSequence<PartFeatureDefinition>,
    sketches: &DocumentSketches,
) -> Result<(), DomainError> {
    for &param_id in scalars {
        let key = FeatureReadKey::Parameter(param_id);
        require_scalar_unused_by_features(feature_id, param_id, key, features)?;
        require_scalar_unused_by_sketches(param_id, key, sketches)?;
    }
    Ok(())
}

fn require_scalar_unused_by_features(
    owner: oblikovati_foundation::DatumFeatureId,
    param_id: u64,
    key: FeatureReadKey,
    features: &FeatureSequence<PartFeatureDefinition>,
) -> Result<(), DomainError> {
    if let Some(other) = features
        .features()
        .iter()
        .find(|f| f.id() != owner && f.reads().keys().contains(&key))
    {
        return Err(DomainError::Validation {
            subject: format!("delete owned scalar {param_id}"),
            expected: format!("unreferenced by feature {:?}", other.id()),
        });
    }
    Ok(())
}

fn require_scalar_unused_by_sketches(
    param_id: u64,
    key: FeatureReadKey,
    sketches: &DocumentSketches,
) -> Result<(), DomainError> {
    if let Some(sk) = sketches
        .sketches()
        .iter()
        .find(|s| s.read_footprint().keys().contains(&key))
    {
        return Err(DomainError::Validation {
            subject: format!("delete owned scalar {param_id}"),
            expected: format!("unreferenced by sketch {:?}", sk.id()),
        });
    }
    Ok(())
}
