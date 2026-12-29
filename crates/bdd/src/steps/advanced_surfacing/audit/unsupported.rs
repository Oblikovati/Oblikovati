// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document steps for which the application has no operation or no stored value (#4405).

use crate::steps::expect;

/// An open dialog or a finite body does not prove one of these steps.
const UNSUPPORTED: [&str; 7] = [
    "the script of the result is the same script",
    "the picked input is the same curve",
    "the output is the same offset curve",
    "the slider shows 35 with a range from 0 to 100 and a step of 5",
    "Flow Control shows Extend at the start, Default in the interior and Edge align at the end",
    "Edit Feature shows the same two input curves in the same order",
    "it shows the same direction for each curve",
];

/// Fail when `step` needs a function that the application does not have.
pub(super) fn refuse_unsupported(step: &str) {
    if UNSUPPORTED.contains(&step) {
        expect::not_implemented(step);
    }
}

#[cfg(test)]
mod tests {
    use super::refuse_unsupported;

    #[test]
    fn a_supported_step_continues_to_its_check() {
        refuse_unsupported("the surface is a member of \"roof\"");
    }

    #[test]
    #[should_panic(expected = "the picked input is the same curve")]
    fn an_unsupported_step_fails_with_its_text() {
        refuse_unsupported("the picked input is the same curve");
    }
}
