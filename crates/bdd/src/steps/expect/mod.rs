// SPDX-License-Identifier: GPL-2.0-only
//! Checks that a `#[then]` step makes from the words of its own text (#4401).
//!
//! A general check, such as "the ribbon has a tab", is true for almost any state. Use one of
//! these checks with the names, the values, and the counts of the step. If no check is
//! possible, the step must call [`not_implemented`]: it must not pass.

mod model;
mod sketch;
mod text;
#[cfg(test)]
mod text_tests;
mod ui;

pub(crate) use model::{active_document, solid_count, solid_visible, standard_view};
pub(crate) use sketch::{constraint_glyphs, dimensions_needed, selected, sketch_has};
pub(crate) use ui::{
    browser_rows, dialog_absent, dialog_open, field_enabled, field_value, label_shown, menu_open,
    no_dialog_except, normal_text, number_in_field, panel_open, radio_chosen, red_text, status,
    text_absent, text_shown, widget_checked, widget_enabled,
};

use std::time::Duration;

/// Time that the application has to show the result of an action.
const SETTLE_TIME: Duration = Duration::from_millis(3000);

/// Fail a step whose text has no check. `archguard` counts these calls, and the count can only
/// decrease.
///
/// # Example
/// `expect::not_implemented("the compass disappears")`
pub(crate) fn not_implemented(step: &str) {
    panic!("step check not implemented: {step:?}; expected a check that compares the live state");
}
