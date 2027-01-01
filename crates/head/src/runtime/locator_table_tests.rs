// SPDX-License-Identifier: GPL-2.0-only
//! Deviation Table on the live runtime (#4405).
use crate::runtime::{
    locators::{
        deviations::tests::with_deviation,
        tests::{Runtime, step},
    },
    tests::part_panel_picks_tests::change,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};

const TABLE: &str = "Inspect.DeviationTable";

fn controls(rt: &Runtime) -> Vec<PanelControlSpec> {
    let spec = rt.shell.property_panel().active_spec().expect("a panel");
    let sections = spec.sections.iter();
    sections.flat_map(|it| it.controls.clone()).collect()
}

/// The last cell of each row.
fn statuses(rt: &Runtime) -> Vec<String> {
    let Some(PanelControlSpec::Table { rows, .. }) = controls(rt).into_iter().next() else {
        panic!("expected a table, got {:?}", controls(rt));
    };
    let last = rows.iter().filter_map(|(_, cells)| cells.last());
    let text = last.map(|cell| match cell {
        PanelControlSpec::Note { text, .. } => text.clone(),
        other => panic!("{other:?}"),
    });
    text.collect()
}

fn choose(rt: &mut Runtime, field: &str, option: &str) {
    change(rt, field, PanelValue::Choice(option.into()));
}

fn save(rt: &mut Runtime) {
    change(rt, "save", PanelValue::Toggle(true));
}

#[test]
fn the_open_table_follows_the_model_and_a_row_selects_its_locator() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_deviation();
    rt.start_command(TABLE).unwrap();
    assert_eq!(statuses(&rt), ["G0 fail"]);
    let id = rt.frame.locators.drawn[0].row.id;
    choose(&mut rt, &id.to_string(), "Select");
    assert_eq!(rt.picked_locators(), [id]);
    step(&mut rt, false);
    assert!(rt.frame.locators.drawn.is_empty(), "undo of the locator");
    assert!(matches!(
        &controls(&rt)[..],
        [PanelControlSpec::Note { .. }]
    ));
    step(&mut rt, true);
    assert_eq!(statuses(&rt), ["G0 fail"]);
}

#[test]
fn a_row_of_a_sample_selects_its_locator_and_the_view_stays() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_deviation();
    rt.start_command(TABLE).unwrap();
    choose(&mut rt, "show", "Samples");
    let count = statuses(&rt).len();
    assert!(count > 30, "{count}");
    let id = rt.frame.locators.drawn[0].row.id;
    choose(&mut rt, &format!("{id}/3"), "Select");
    assert_eq!(rt.picked_locators(), [id]);
    assert_eq!(statuses(&rt).len(), count);
}

#[test]
fn an_existing_file_needs_a_second_click() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("gaps.csv");
    let mut rt = with_deviation();
    rt.start_command(TABLE).unwrap();
    let text = PanelValue::Text(path.to_string_lossy().into_owned());
    change(&mut rt, "file", text);
    save(&mut rt);
    let first = std::fs::read_to_string(&path).unwrap();
    assert!(first.starts_with("Name,Type,Min,Max,Mean,Units,Status\r\nCurveDeviation1,"));
    choose(&mut rt, "show", "Samples");
    save(&mut rt);
    assert!(rt.status_message().contains("already exists"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
    let has_replace = |rt: &Runtime| {
        let mut all = controls(rt).into_iter();
        all.any(|it| matches!(it, PanelControlSpec::Button { label, .. } if label == "Replace"))
    };
    assert!(has_replace(&rt));
    save(&mut rt);
    let second = std::fs::read_to_string(&path).unwrap();
    assert!(second.starts_with("Name,X1 (mm),"), "{second}");
    assert!(!has_replace(&rt), "the next Save asks again");
}

#[test]
fn a_folder_is_no_file() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let mut rt = with_deviation();
    rt.start_command(TABLE).unwrap();
    let text = PanelValue::Text(folder.path().to_string_lossy().into_owned());
    change(&mut rt, "file", text);
    save(&mut rt);
    save(&mut rt);
    assert!(
        rt.status_message().contains("write"),
        "{}",
        rt.status_message()
    );
}
