// SPDX-License-Identifier: GPL-2.0-only
//! The API names of the constraint state of a sketch (#4436).

use crate::Sketch2D;
use oblikovati_api::types::{CONSTRAINT_OVER, CONSTRAINT_UNDER, CONSTRAINT_WELL};
use oblikovati_solve::diagnostics::ConstraintStatus;

impl Sketch2D {
    /// Give the frozen API name of a state, so that all methods use the same three names.
    ///
    /// ```
    /// use oblikovati_sketch::Sketch2D;
    /// use oblikovati_solve::diagnostics::ConstraintStatus;
    /// assert_eq!(Sketch2D::constraint_status_name(ConstraintStatus::WellConstrained), "well");
    /// ```
    pub fn constraint_status_name(status: ConstraintStatus) -> String {
        let name = match status {
            ConstraintStatus::WellConstrained => CONSTRAINT_WELL,
            ConstraintStatus::UnderConstrained => CONSTRAINT_UNDER,
            ConstraintStatus::OverConstrained => CONSTRAINT_OVER,
        };
        name.0.into_owned()
    }
}
