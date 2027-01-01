// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Table and Deviation Panel on the live runtime (#4405).
use crate::runtime::{
    locators::tests::{Runtime, click, kept, step, steps},
    tests::{
        call_wire,
        part_panel_picks_tests::{change, frame, runtime_over_rectangle},
    },
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use serde_json::json;

const TABLE: &str = "Inspect.DeviationTable";
const DISPLAY: &str = "Inspect.DeviationPanel";

/// Two lines along X that are 1 cm apart at the start and 2 cm at the end, with a locator.
fn with_deviation() -> Runtime {
    let mut rt = runtime_over_rectangle();
    for end in [0.0, 2.0] {
        let start = if end > 0.0 { 1.0 } else { 0.0 };
        let args = json!({ "shape": "line", "points": [[0.0, start, 0.0], [1.0, end, 0.0]] });
        let add = json!({ "kind": "keypointCurve", "args": args });
        call_wire(&mut rt, "features.add", add);
    }
    frame(&mut rt);
    rt.start_command("Inspect.CurveDeviation").unwrap();
    click(&mut rt, [0.3, 0.0, 0.0]);
    click(&mut rt, [0.3, 1.3, 0.0]);
    assert!(rt.commit_locator_panel(false));
    frame(&mut rt);
    assert_eq!(kept(&rt), 1);
    rt
}

fn controls(rt: &Runtime) -> Vec<PanelControlSpec> {
    let spec = rt.shell.property_panel().active_spec().expect("a panel");
    let sections = spec.sections.iter();
    sections.flat_map(|it| it.controls.clone()).collect()
}

fn statuses(rt: &Runtime) -> Vec<String> {
    let [PanelControlSpec::Table { rows, .. }] = &controls(rt)[..] else {
        panic!("expected a table, got {:?}", controls(rt));
    };
    let last = rows.iter().filter_map(|(_, cells)| cells.last());
    let text = last.map(|cell| match cell {
        PanelControlSpec::Note { text, .. } => text.clone(),
        other => panic!("{other:?}"),
    });
    text.collect()
}

#[test]
fn the_open_table_follows_the_model_and_a_row_selects_its_locator() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_deviation();
    rt.start_command(TABLE).unwrap();
    assert_eq!(statuses(&rt), ["OK"]);
    let id = rt.frame.locators.drawn[0].row.id;
    change(
        &mut rt,
        &id.to_string(),
        PanelValue::Choice("Select".into()),
    );
    assert_eq!(rt.picked_locators(), [id]);
    step(&mut rt, false);
    assert!(rt.frame.locators.drawn.is_empty(), "undo of the locator");
    assert!(matches!(
        &controls(&rt)[..],
        [PanelControlSpec::Note { .. }]
    ));
    step(&mut rt, true);
    assert_eq!(statuses(&rt), ["OK"]);
}

#[test]
fn a_threshold_makes_needles_grey_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_deviation();
    let before = steps(&mut rt);
    rt.start_command(DISPLAY).unwrap();
    let limit = PanelValue::Expression("12 mm".into());
    change(&mut rt, "maxThreshold", limit);
    assert!(rt.frame.locators.drawn[0].grey.is_empty(), "before Apply");
    assert!(rt.commit_head_owned_contextual_panel(true));
    frame(&mut rt);
    let grey = rt.frame.locators.drawn[0].grey.len();
    assert!(grey > 0 && grey < rt.frame.locators.drawn[0].lines.len() + grey);
    assert_eq!(steps(&mut rt), before + 1);
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert_eq!(steps(&mut rt), before + 1, "no change, no step");
    assert!(rt.shell.property_panel().active_spec().is_none());
    step(&mut rt, false);
    assert!(rt.frame.locators.drawn[0].grey.is_empty());
}

#[test]
fn a_wrong_range_stays_in_the_panel_with_its_reason() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_deviation();
    rt.start_command(DISPLAY).unwrap();
    for (field, text) in [("maxThreshold", "1 mm"), ("minThreshold", "2 mm")] {
        change(&mut rt, field, PanelValue::Expression(text.into()));
    }
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert!(
        rt.status_message().contains("minimum"),
        "{}",
        rt.status_message()
    );
    assert!(rt.shell.property_panel().active_spec().is_some());
}
