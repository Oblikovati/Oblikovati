// SPDX-License-Identifier: GPL-2.0-only
//! Relationship Conflict Analysis with a real pointer (#4433).

use super::browser_rows_tests::Probe;
use crate::{
    GuiAnalysisAction, GuiAnalysisChoices, GuiAnalysisComponent, GuiAuthoringContext,
    GuiCommandState, GuiConflictAnalysis, GuiPointerButton, GuiShellAction,
};

fn analysis(is_broken: bool) -> GuiConflictAnalysis {
    GuiConflictAnalysis {
        choices: GuiAnalysisChoices::default(),
        components: vec![GuiAnalysisComponent {
            name: "Bolt:1".into(),
            relationships: vec![("Mate:1".into(), false), ("Flush:1".into(), is_broken)],
        }],
    }
}

fn open(analysis: GuiConflictAnalysis) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::OtherDocument,
        conflict_analysis: Some(analysis),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str) -> Vec<GuiAnalysisAction> {
    let actions = probe.press(label, GuiPointerButton::Left).into_iter();
    let actions = actions.filter_map(|action| match action {
        GuiShellAction::Analysis(action) => Some(action),
        _ => None,
    });
    actions.collect()
}

#[test]
fn a_failed_solve_can_be_repaired_or_left() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(analysis(true));
    assert!(probe.labels().contains(&"Solve result: failed".to_owned()));
    assert_eq!(probe.find("Flush:1").value.as_deref(), Some("conflict"));
    let deletes = GuiAnalysisChoices {
        deletes: true,
        ..Default::default()
    };
    let change = [GuiAnalysisAction::Change(deletes)];
    assert_eq!(asked(&mut probe, "Delete broken relationships"), change);
    assert_eq!(asked(&mut probe, "OK"), [GuiAnalysisAction::Accept]);
    assert_eq!(asked(&mut probe, "Cancel"), [GuiAnalysisAction::Close]);
}

#[test]
fn the_filter_hides_the_relationships_that_hold() {
    let _lease = crate::test_context::acquire();
    let mut shown = analysis(true);
    let mut probe = open(shown.clone());
    assert!(probe.labels().contains(&"Mate:1".to_owned()));
    shown.choices.only_conflicting = true;
    probe.request.commands.conflict_analysis = Some(shown);
    let labels = probe.labels();
    assert!(!labels.contains(&"Mate:1".to_owned()));
    assert!(labels.contains(&"Flush:1".to_owned()));
}

#[test]
fn a_solved_assembly_has_nothing_to_repair() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(analysis(false));
    assert!(probe.labels().contains(&"Solve result: solved".to_owned()));
    assert!(!probe.find("OK").enabled);
}
