// SPDX-License-Identifier: GPL-2.0-only
//! The early check of Symmetric for a pair that is symmetric already (#4430).

use super::{SketchConstraintKind, SketchConstraintSlice, relation_edit::selected_ids};
use crate::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

impl SketchConstraintSlice {
    /// Refuse two points of Symmetric when a relation holds them already, because two points have
    /// only one axis (`symmetric-13`). Other geometry waits for the axis (`symmetric-08`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintKind, SketchConstraintSlice};
    /// let symmetric = SketchConstraintSlice::new(SketchConstraintKind::Symmetric);
    /// let picks = Default::default();
    /// assert!(symmetric.refuse_repeated_pair(&picks, &Sketch2D::default()).is_ok());
    /// ```
    pub fn refuse_repeated_pair(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
    ) -> Result<(), DomainError> {
        let picks = selected_ids(values)?;
        let [first, second] = picks[..] else {
            return Ok(());
        };
        let pair = [first, second].map(SketchEntityId);
        let is_symmetric = self.kind() == SketchConstraintKind::Symmetric;
        let are_points = pair.iter().all(|id| sketch.point(*id).is_ok());
        if !is_symmetric || !are_points || !holds_symmetric(sketch, pair) {
            return Ok(());
        }
        Err(DomainError::Validation {
            subject: format!("sketch constraint \"symmetry\" of {picks:?}"),
            expected: "a new constraint; this one already exists".into(),
        })
    }
}

fn holds_symmetric(sketch: &Sketch2D, [first, second]: [SketchEntityId; 2]) -> bool {
    sketch.constraints().iter().any(|it| match it.relation {
        PlanarConstraint::Symmetric { elements, .. } => {
            elements == [first, second] || elements == [second, first]
        }
        _ => false,
    })
}
