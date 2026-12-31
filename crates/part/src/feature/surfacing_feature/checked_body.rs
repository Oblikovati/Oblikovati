// SPDX-License-Identifier: GPL-2.0-only
//! The body that the check of a new feature makes. The first evaluation takes it, thus the
//! application does not build the same body two times. For a mesh of a scan, one build takes
//! seconds (#4405).
use super::{SurfacingEvalOptions, SurfacingOperation};
use crate::feature::non_parametric_base::BrepBodyModel;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Debug)]
struct Checked {
    operation: SurfacingOperation,
    options: SurfacingEvalOptions,
    body: BrepBodyModel,
}

/// The body of the check, until an evaluation with the same input takes it.
#[derive(Clone, Debug, Default)]
pub struct CheckedBody(Arc<Mutex<Option<Checked>>>);

/// The body is a stored result and not a part of the definition.
impl PartialEq for CheckedBody {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl CheckedBody {
    /// Build the body of a new feature. An operation without a body is refused.
    ///
    /// # Example
    /// `let checked = CheckedBody::build(&operation, &options)?;`
    pub(super) fn build(
        operation: &SurfacingOperation,
        options: &SurfacingEvalOptions,
    ) -> Result<Self, String> {
        let body = operation
            .build_body_model_with_options(options)
            .map_err(|cause| format!("surfacing feature validation: {cause}"))?;
        let checked = Checked {
            operation: operation.clone(),
            options: options.clone(),
            body,
        };
        Ok(Self(Arc::new(Mutex::new(Some(checked)))))
    }

    /// The body for this input: the one of the check, or a new one when the input is different or
    /// an evaluation took the body before.
    ///
    /// # Example
    /// `let body = checked.take_or_build(&operation, &options)?;`
    pub(super) fn take_or_build(
        &self,
        operation: &SurfacingOperation,
        options: &SurfacingEvalOptions,
    ) -> Result<BrepBodyModel, String> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        match kept.filter(|it| it.operation == *operation && it.options == *options) {
            Some(checked) => Ok(checked.body),
            None => operation.build_body_model_with_options(options),
        }
    }
}

#[cfg(test)]
#[path = "checked_body_tests.rs"]
mod tests;
