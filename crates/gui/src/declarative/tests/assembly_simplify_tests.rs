// SPDX-License-Identifier: GPL-2.0-only
//! The Simplify window of an assembly (#4433).

use super::browser_rows_tests::Probe;
use crate::{
    GuiAuthoringContext, GuiCommandState, GuiDetailRule, GuiEnvelopeScope, GuiPointerButton,
    GuiShellAction, GuiSimplifyAction, GuiSimplifyDraft, GuiSimplifyPreset, GuiSimplifyWindow,
};

fn window(edit: impl FnOnce(&mut GuiSimplifyDraft)) -> GuiSimplifyWindow {
    let mut draft = GuiSimplifyDraft::new("Pair_Simplified", "/work");
    edit(&mut draft);
    GuiSimplifyWindow {
        draft,
        input: ["[Primary]", "Default", "Master"].map(String::from),
        excluded: 0,
        total: 2,
        envelope_sizes: Vec::new(),
        refusal: String::new(),
        can_accept: true,
    }
}

fn open(window: GuiSimplifyWindow) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::OtherDocument,
        simplify_window: Some(window),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str) -> Vec<GuiSimplifyAction> {
    let actions = probe.press(label, GuiPointerButton::Left).into_iter();
    let actions = actions.filter_map(|action| match action {
        GuiShellAction::SimplifyAssembly(action) => Some(action),
        _ => None,
    });
    actions.collect()
}

fn changed(probe: &mut Probe, label: &str) -> GuiSimplifyDraft {
    match &asked(probe, label)[..] {
        [GuiSimplifyAction::Change(draft)] => (**draft).clone(),
        other => panic!("{label}: expected one change, got {other:?}"),
    }
}

#[test]
fn a_preset_sets_the_filters() {
    let mut draft = GuiSimplifyDraft::new("A", "/work");
    draft.apply(GuiSimplifyPreset::Least);
    let rules: Vec<_> = draft.details.iter().map(|it| it.rule).collect();
    assert_eq!(rules[..5], [GuiDetailRule::Range; 5]);
    assert_eq!(rules[5], GuiDetailRule::All, "a tunnel has no size");
    draft.apply(GuiSimplifyPreset::Most);
    assert_eq!(
        (draft.by_size, draft.max_diagonal.as_str()),
        (true, "400 mm")
    );
    assert_eq!(draft.envelope, GuiEnvelopeScope::Parts);
    draft.apply(GuiSimplifyPreset::NoSimplification);
    assert!(
        draft
            .details
            .iter()
            .all(|it| it.rule == GuiDetailRule::None)
    );
    assert!(!draft.by_size);
}

#[test]
fn a_section_opens_with_its_title() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(|_| {}));
    assert!(changed(&mut probe, "Exclude Components").sections[2]);
    assert!(!changed(&mut probe, "Output").sections[4]);
    drop(probe);
    let mut probe = open(window(|draft| {
        draft.sections = [false, false, true, false, false, false]
    }));
    assert!(changed(&mut probe, "Exclude parts by size").by_size);
    assert!(changed(&mut probe, "Exclude Parts").picks_parts);
}

#[test]
fn the_crossed_circle_removes_no_features() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(|draft| {
        draft.sections = [false, true, false, false, false, false];
        draft.envelope = GuiEnvelopeScope::All;
    }));
    let draft = changed(&mut probe, "None");
    assert_eq!(draft.envelope, GuiEnvelopeScope::None);
    assert!(
        draft
            .details
            .iter()
            .all(|it| it.rule == GuiDetailRule::None)
    );
}

#[test]
fn a_control_without_a_function_is_not_available() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(|draft| {
        draft.sections = [false, false, false, false, false, true]
    }));
    for label in ["Break link", "Make independent bodies on failed Boolean"] {
        let found = probe.find(label);
        assert_eq!(
            (found.enabled, found.checked),
            (false, Some(false)),
            "{label}"
        );
    }
    assert_eq!(probe.find("Fill internal voids").checked, Some(true));
}

#[test]
fn ok_and_cancel_ask_the_host() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(window(|_| {}));
    assert_eq!(asked(&mut probe, "OK"), [GuiSimplifyAction::Accept]);
    assert_eq!(asked(&mut probe, "Cancel"), [GuiSimplifyAction::Close]);
    drop(probe);
    let mut refused = window(|_| {});
    refused.can_accept = false;
    assert!(!open(refused).find("OK").enabled);
}
