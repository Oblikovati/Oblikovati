// SPDX-License-Identifier: GPL-2.0-only
//! The number of spans along a fillet (#4405).

use super::super::{
    fit_axis::FitAxis,
    section_along_rail::{RailSurface, SectionPoles, section_along_rail},
};
use serde::{Deserialize, Serialize};

const DEGREE: usize = 3;

/// The rule for the number of spans along a fillet. The fillet has the same accuracy with each one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "rule", content = "count")]
pub enum FilletSpans {
    /// As many as the accuracy needs.
    #[default]
    Automatic,
    /// As few as possible, and not more than this number.
    Maximum(usize),
    /// Always this number.
    Exact(usize),
}

impl FilletSpans {
    /// The surface through the sections. `rail` is the start of a fit without a rule.
    pub(super) fn surface(
        self,
        rail: FitAxis,
        section: &FitAxis,
        limit: f64,
        section_at: &dyn Fn(f64) -> Result<SectionPoles, String>,
    ) -> Result<RailSurface, String> {
        let fit = |rail| section_along_rail(rail, section, limit, section_at);
        let equal = |most| fit(FitAxis::uniform(DEGREE, most).with_most_spans(most));
        match self {
            Self::Automatic => fit(rail),
            Self::Exact(count) => equal(count),
            // A division in halves can need more spans than equal ones.
            Self::Maximum(most) => {
                fit(FitAxis::uniform(DEGREE, 1).with_most_spans(most)).or_else(|_| equal(most))
            }
        }
    }
}

#[cfg(test)]
#[path = "fillet_spans_tests.rs"]
mod tests;
