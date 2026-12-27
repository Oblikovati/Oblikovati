// SPDX-License-Identifier: GPL-2.0-only
//! The component patterns in the Model Browser, and their window (#4433).

use super::browser_rows_tests::{Probe, asks, assembly, bolt};
use crate::{
    GuiAuthoringContext, GuiBrowserChoice, GuiCommandState, GuiComponentPattern, GuiPatternAction,
    GuiPatternChoice, GuiPatternDraft, GuiPatternElement, GuiPatternMode, GuiPatternPick,
    GuiPatternWindow, GuiPointerButton, GuiShellAction,
};

fn element(index: usize) -> GuiPatternElement {
    GuiPatternElement {
        index,
        occurrences: vec![index],
        ..Default::default()
    }
}

fn patterned(second: GuiPatternElement) -> Probe {
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    let mut copy = bolt();
    copy.name = "Bolt:2".into();
    copy.path = vec![(12, 1, 1)];
    browser.occurrences.push(copy);
    browser.component_patterns = vec![GuiComponentPattern {
        id: 3,
        name: "Component Pattern 1:1".into(),
        elements: vec![element(0), second],
        lost: String::new(),
    }];
    probe.expand("Component Pattern 1:1");
    probe
}

fn choice(choice: GuiPatternChoice) -> GuiBrowserChoice {
    GuiBrowserChoice::ComponentPattern { id: 3, choice }
}

#[test]
fn the_components_of_a_pattern_are_rows_of_its_elements() {
    let _lease = crate::test_context::acquire();
    let mut probe = patterned(element(1));
    let has = |probe: &mut Probe, label: &str| {
        let widgets = probe.labels();
        widgets.iter().any(|own| own == label)
    };
    assert!(
        !has(&mut probe, "Bolt:1"),
        "no pattern shows a component twice"
    );
    probe.expand("Element:1");
    assert!(has(&mut probe, "Bolt:1"));
    assert!(!has(&mut probe, "Bolt:2"));
}

#[test]
fn an_element_shows_all_its_components() {
    let _lease = crate::test_context::acquire();
    let mut probe = patterned(GuiPatternElement {
        occurrences: vec![0, 1],
        ..element(1)
    });
    probe.expand("Element:2");
    let labels = probe.labels();
    for name in ["Bolt:1", "Bolt:2"] {
        assert!(labels.contains(&name.to_owned()), "{name}: {labels:?}");
    }
}

#[test]
fn a_pattern_without_its_part_pattern_tells_the_reason() {
    let _lease = crate::test_context::acquire();
    let mut probe = patterned(element(1));
    assert!(probe.find("Component Pattern 1:1").enabled);
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.component_patterns[0].lost = "feature 7: expected a pattern feature".into();
    assert!(
        !probe.find("Component Pattern 1:1").enabled,
        "the row is dim"
    );
}

#[test]
fn an_independent_component_is_on_the_first_level() {
    let _lease = crate::test_context::acquire();
    let mut probe = patterned(GuiPatternElement {
        independent: true,
        ..element(1)
    });
    assert!(probe.labels().contains(&"Bolt:2".to_owned()));
    let _ = probe.press("Element:2", GuiPointerButton::Right);
    assert!(!probe.find("Suppress").enabled);
    let back = choice(GuiPatternChoice::Independent(1, false));
    assert!(asks(
        &probe.press("Independent", GuiPointerButton::Left),
        &back
    ));
}

#[test]
fn a_double_click_edits_the_pattern_and_the_menu_changes_an_element() {
    let _lease = crate::test_context::acquire();
    let mut probe = patterned(element(1));
    for (label, wanted) in [
        ("Suppress", GuiPatternChoice::Suppress(1, true)),
        ("Independent", GuiPatternChoice::Independent(1, true)),
    ] {
        assert!(asks(&probe.choose("Element:2", label), &choice(wanted)));
    }
    let edit = choice(GuiPatternChoice::Edit);
    let name = "Component Pattern 1:1";
    let _ = probe.press(name, GuiPointerButton::Left);
    assert!(asks(&probe.press(name, GuiPointerButton::Left), &edit));
}

#[test]
fn a_suppressed_element_has_no_independent_command() {
    let _lease = crate::test_context::acquire();
    let mut probe = patterned(GuiPatternElement {
        suppressed: true,
        ..element(1)
    });
    assert!(!probe.find("Element:2").enabled, "the row is dim");
    let back = choice(GuiPatternChoice::Suppress(1, false));
    let _ = probe.press("Element:2", GuiPointerButton::Right);
    assert!(!probe.labels().contains(&"Independent".to_owned()));
    assert!(asks(
        &probe.press("Suppress", GuiPointerButton::Left),
        &back
    ));
}

fn open(window: GuiPatternWindow) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::OtherDocument,
        pattern_window: Some(window),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str) -> Vec<GuiPatternAction> {
    let actions = probe.press(label, GuiPointerButton::Left).into_iter();
    let actions = actions.filter_map(|action| match action {
        GuiShellAction::Pattern(action) => Some(action),
        _ => None,
    });
    actions.collect()
}

fn changed(probe: &mut Probe, label: &str) -> GuiPatternDraft {
    match &asked(probe, label)[..] {
        [GuiPatternAction::Change(draft)] => (**draft).clone(),
        other => panic!("{label}: expected one change, got {other:?}"),
    }
}

#[test]
fn a_new_window_has_the_associative_mode_and_no_ok() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(GuiPatternWindow::default());
    assert!(probe.find("Feature Pattern Select").enabled);
    assert!(!probe.find("OK").enabled);
    let draft = changed(&mut probe, "Rectangular");
    assert_eq!(draft.mode, GuiPatternMode::Rectangular);
    assert_eq!(asked(&mut probe, "Cancel"), [GuiPatternAction::Close]);
}

#[test]
fn a_side_without_a_direction_has_no_count() {
    let _lease = crate::test_context::acquire();
    let mut window = GuiPatternWindow {
        directions: ["X Axis".into(), String::new(), String::new()],
        can_accept: true,
        ..Default::default()
    };
    window.draft.mode = GuiPatternMode::Rectangular;
    let mut probe = open(window);
    let count = probe.find("Column Count");
    assert_eq!((count.enabled, count.value.as_deref()), (true, Some("2")));
    assert!(!probe.find("Row Count").enabled);
    assert!(changed(&mut probe, "Flip Column Direction").reversed[0]);
    let row = changed(&mut probe, "Row Direction").active;
    assert_eq!(row, Some(GuiPatternPick::Row));
    assert_eq!(asked(&mut probe, "OK"), [GuiPatternAction::Accept]);
}

#[test]
fn the_placement_waits_for_the_radius_point() {
    let _lease = crate::test_context::acquire();
    let mut window = GuiPatternWindow {
        is_edit: true,
        directions: [String::new(), String::new(), "Z Axis".into()],
        ..Default::default()
    };
    window.draft.mode = GuiPatternMode::Circular;
    window.draft.active = None;
    let mut probe = open(window.clone());
    assert!(!probe.find("Components").enabled, "the seed stays");
    assert!(!probe.find("Radius Point").enabled);
    assert!(changed(&mut probe, "Fitted").fitted);
    assert!(changed(&mut probe, "Fixed").keeps_orientation);
    window.draft.keeps_orientation = true;
    window.draft.active = Some(GuiPatternPick::RadiusPoint);
    probe.request.commands.pattern_window = Some(window);
    assert!(probe.find("Radius Point").enabled);
    assert!(!probe.find("Count").enabled);
}
