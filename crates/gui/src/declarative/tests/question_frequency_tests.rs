// SPDX-License-Identifier: GPL-2.0-only
//! The list on a question page of the property panel (#4430).

use super::browser_rows_tests::Probe;
use crate::*;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::PromptFrequency;

fn question() -> Probe {
    let mut spec = PropertyPanelSpec::new("Sketch.Stretch", "Relax Dimensions");
    let list = PanelControlSpec::CustomView {
        id: QUESTION_FREQUENCY.into(),
        label: "Show this message".into(),
        view_id: question_frequency_view(PromptFrequency::AlwaysShow),
    };
    spec.sections.push(PanelSection {
        id: "page".into(),
        title: "Relax Dimensions".into(),
        collapsed: false,
        controls: vec![list],
    });
    let mut probe = Probe::new(GuiCommandState::default());
    probe.engine.open_property_panel(spec);
    probe.press("Always show this message", GuiPointerButton::Left);
    probe
}

/// Press a row of the open list, and give the frequency that the host gets.
fn press(probe: &mut Probe, label: &str) -> Option<PanelValue> {
    let [left, top, right, bottom] = probe.find(label).bounds;
    let at = [(left + right) / 2., (top + bottom) / 2.];
    let mut events = probe
        .frame(vec![GuiInputEvent::PointerMoved(at)])
        .declarative_events;
    for pressed in [true, false] {
        let button = GuiPointerButton::Left;
        let event = GuiInputEvent::PointerButton { button, pressed };
        events.extend(probe.frame(vec![event]).declarative_events);
    }
    events.into_iter().find_map(|event| match event {
        DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::FieldChanged { value, .. }) => {
            Some(value)
        }
        _ => None,
    })
}

#[test]
fn the_choices_for_one_operation_and_for_ever_are_gray() {
    let _lease = crate::test_context::acquire();
    let mut probe = question();
    for (label, enabled) in [
        ("Show once per operation", false),
        ("Suppress for this session", true),
        ("Suppress permanently", false),
    ] {
        assert_eq!(probe.find(label).enabled, enabled, "{label}");
    }
    assert_eq!(press(&mut probe, "Show once per operation"), None);
    probe.find("Suppress for this session");
}

#[test]
fn a_choice_goes_to_the_host() {
    let _lease = crate::test_context::acquire();
    let mut probe = question();
    let chosen = press(&mut probe, "Suppress for this session");
    let expected = PanelValue::Choice("Suppress for this session".into());
    assert_eq!(chosen, Some(expected));
}

fn tap(probe: &mut Probe, key: GuiKey) -> Vec<DeclarativeGuiEvent> {
    let mut events = Vec::new();
    for pressed in [true, false] {
        let event = GuiInputEvent::Key { key, pressed };
        events.extend(probe.frame(vec![event]).declarative_events);
    }
    events
}

/// Scenario scale-26: Return on the row with the focus chooses it, and is no answer.
#[test]
fn return_chooses_the_row_with_the_focus_and_closes_the_list() {
    let _lease = crate::test_context::acquire();
    let mut probe = question();
    tap(&mut probe, GuiKey::DownArrow);
    assert!(probe.find("Suppress for this session").focused);
    let events = tap(&mut probe, GuiKey::Enter);
    let chosen = PanelValue::Choice("Suppress for this session".into());
    let changed = PropertyPanelEvent::FieldChanged {
        field_id: QUESTION_FREQUENCY.into(),
        value: chosen,
    };
    assert_eq!(events, [DeclarativeGuiEvent::PropertyPanel(changed)]);
    probe.frame(Vec::new());
    let labels = probe.labels();
    assert!(!labels.iter().any(|it| it == "Suppress permanently"));
}
