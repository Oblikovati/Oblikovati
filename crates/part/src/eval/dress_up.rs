// SPDX-License-Identifier: GPL-2.0-only
//! A copy of an evaluated part with changed edges or faces, for the features of an assembly
//! (#4428).

use super::{
    default_part_policy,
    evaluated::{EvaluatedPart, eval_err},
    machining::{first_name, with_resolution},
};
use crate::{
    feature::{
        FeatureId,
        direct_edit::{DirectEditOperationKind, DirectEditSelectionFilter, ResolvedDirectEdit},
        part::{PartBlendKind, PartFeatureFailure},
    },
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator, body_queries::decode_hex_key},
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

type Keys = BTreeSet<Vec<u8>>;

/// The change of the selected edges or faces. The sizes are in cm.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum DressUp {
    Fillet {
        radius: f64,
    },
    Chamfer {
        distance: f64,
    },
    /// The vector is in the frame of the part.
    MoveFaces {
        translation: [f64; 3],
    },
}

/// The changed copy, and the references that the part has.
#[derive(Clone)]
pub(super) struct DressedPart {
    pub(super) part: EvaluatedPart,
    /// The positions in the request of the references that the part has.
    pub(super) found: BTreeSet<usize>,
}

impl DressedPart {
    fn into_changed(self) -> (EvaluatedPart, BTreeSet<usize>) {
        (self.part, self.found)
    }
}

/// The changed copy, and the positions in the request of the references that the part has.
type Changed = Result<(EvaluatedPart, BTreeSet<usize>), DomainError>;

impl EvaluatedPart {
    /// Round the edges that `references` name in a copy of this part. The copy has no change when
    /// no body has one of them. The set holds the positions of the references that the part has.
    /// `feature` is the number of the assembly feature; it names the new faces.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let empty = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let (_same, found) = empty.filleted(1, 0.2, &["00ff".to_owned()]).unwrap();
    /// assert!(found.is_empty());
    /// ```
    pub fn filleted(&self, feature: u64, radius: f64, references: &[String]) -> Changed {
        self.dressed(feature, &DressUp::Fillet { radius }, references)
            .map(DressedPart::into_changed)
    }

    /// Bevel the edges that `references` name; the rules of [`Self::filleted`] apply.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let empty = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(empty.chamfered(1, 0.2, &["not a key".to_owned()]).is_err());
    /// ```
    pub fn chamfered(&self, feature: u64, distance: f64, references: &[String]) -> Changed {
        self.dressed(feature, &DressUp::Chamfer { distance }, references)
            .map(DressedPart::into_changed)
    }

    /// Move the flat faces that `references` name by a vector in the frame of the part; the rules
    /// of [`Self::filleted`] apply.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let empty = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let (_same, found) = empty.with_moved_faces(1, [0.0, 0.0, 1.0], &[]).unwrap();
    /// assert!(found.is_empty());
    /// ```
    pub fn with_moved_faces(
        &self,
        feature: u64,
        translation: [f64; 3],
        references: &[String],
    ) -> Changed {
        self.dressed(feature, &DressUp::MoveFaces { translation }, references)
            .map(DressedPart::into_changed)
    }

    pub(super) fn dressed(
        &self,
        feature: u64,
        change: &DressUp,
        references: &[String],
    ) -> Result<DressedPart, DomainError> {
        let keys = references.iter().map(|text| {
            let key = decode_hex_key(text);
            key.map_err(|cause| eval_err(format!("edge or face reference {text:?}"), cause))
        });
        let keys = keys.collect::<Result<Vec<_>, _>>()?;
        let mut left: Keys = keys.iter().cloned().collect();
        let changed = self.evaluation().map_bodies(|body| {
            let own = self.take_own(body, &mut left)?;
            match own.is_empty() {
                true => Ok(body.clone()),
                false => self.dress_body(body, FeatureId(first_name(feature)), change, own),
            }
        });
        let changed = changed.map_err(|cause| eval_err("dress-up", cause))?;
        let found = (0..keys.len()).filter(|index| !left.contains(&keys[*index]));
        Ok(DressedPart {
            part: self.with_evaluation(changed),
            found: found.collect(),
        })
    }

    /// Move the keys that `body` has out of `left`.
    fn take_own(&self, body: &NamedSolid, left: &mut Keys) -> Result<Vec<Vec<u8>>, String> {
        if body.is_surface() || left.is_empty() {
            return Ok(Vec::new());
        }
        let (scope, document) = (self.scope(), self.document_guid());
        let mut own = body.subentity_reference_keys(scope, document)?;
        own.extend(body.face_reference_keys(scope, document)?);
        own.retain(|key| left.remove(key));
        Ok(own)
    }

    fn dress_body(
        &self,
        body: &NamedSolid,
        name: FeatureId,
        change: &DressUp,
        keys: Vec<Vec<u8>>,
    ) -> Result<NamedSolid, String> {
        let shape = body.native_shape(self.scope(), self.document_guid())?;
        let body = with_resolution(body, shape)?;
        let (scope, document) = (self.scope(), self.document_guid());
        let mut kernel = PartKernelEvaluator::with_policy(scope, document, default_part_policy());
        let result = match change {
            DressUp::Fillet { radius } => {
                kernel.evaluate_blend(PartBlendKind::Fillet, name, &body, &keys, *radius)
            }
            DressUp::Chamfer { distance } => {
                kernel.evaluate_blend(PartBlendKind::Chamfer, name, &body, &keys, *distance)
            }
            DressUp::MoveFaces { translation } => {
                kernel.evaluate_direct_edit(name, &body, face_move(keys, *translation))
            }
        };
        result.map_err(reason)
    }
}

fn face_move(faces: Vec<Vec<u8>>, translation: [f64; 3]) -> ResolvedDirectEdit {
    let filter = DirectEditSelectionFilter::Faces;
    ResolvedDirectEdit {
        operations: vec![DirectEditOperationKind::Move {
            filter,
            faces,
            translation,
        }],
    }
}

fn reason(failure: PartFeatureFailure<EvaluationFailure>) -> String {
    match failure {
        PartFeatureFailure::Kernel(cause) => cause.to_string(),
        PartFeatureFailure::BodyReference(cause) | PartFeatureFailure::Unsupported(cause) => cause,
        other => format!("{other:?}"),
    }
}
