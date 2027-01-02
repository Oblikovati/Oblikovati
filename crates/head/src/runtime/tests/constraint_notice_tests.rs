// SPDX-License-Identifier: GPL-2.0-only
//! The notice that belongs to the cause of a refused relation (#4430).

use super::super::prompt_modals::constraint_dialog_kind_for_error;
use oblikovati_gui::GuiConstraintDialogKind as Kind;

/// `sketch/fix-02`: a second Fix gives a tip, and a second Vertical gives a refusal.
#[test]
fn a_second_fix_gives_a_tip() {
    let kind = |relation: &str| {
        let cause = "expected a new constraint; this one already exists";
        let message = format!("sketch constraint \"{relation}\" of [4]: {cause}");
        constraint_dialog_kind_for_error(&message)
    };
    assert_eq!(kind("ground"), Some(Kind::AlreadyFixed));
    assert_eq!(kind("vertical"), Some(Kind::AlreadyExists));
}
