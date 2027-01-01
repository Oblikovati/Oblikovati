// SPDX-License-Identifier: GPL-2.0-only
//! Check Model on the live runtime (#4405).
use super::COMMAND;
use crate::runtime::{
    locators::tests::Runtime,
    tests::{
        call_wire,
        part_panel_picks_tests::{change, frame, runtime_over_rectangle},
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::GuiCommandState;
use serde_json::json;

fn title(rt: &Runtime) -> Option<String> {
    let spec = rt.shell.property_panel().active_spec();
    spec.map(|spec| spec.title.clone())
}

fn mark_texts(rt: &Runtime) -> Vec<String> {
    let mut commands = GuiCommandState::default();
    rt.draw_model_defect(&mut commands);
    commands.backed_labels.into_iter().map(|it| it.2).collect()
}

fn checked() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let curves = json!([
        [[0.0, 0.0, 0.0], [0.005, 0.0, 0.0]],
        [[0.0, 1.0, 0.0], [0.005, 1.0, 0.0]]
    ]);
    let add = json!({ "kind": "networkSurface", "args": { "uCurves": curves } });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    change(&mut rt, "check", PanelValue::Toggle(true));
    rt
}

#[test]
fn a_row_selects_its_surface_and_marks_the_place() {
    let _lease = crate::test_context::acquire();
    let mut rt = checked();
    assert_eq!(title(&rt).as_deref(), Some("Check Model Results"));
    assert!(mark_texts(&rt).is_empty());
    change(&mut rt, "0", PanelValue::Choice("Show".into()));
    assert_eq!(mark_texts(&rt), ["Short Edge 0.05 mm"]);
    let [surface] = rt.selected_model_items() else {
        panic!("expected one surface, got {:?}", rt.selected_model_items());
    };
    assert!(surface.starts_with("face:"), "{surface}");
}

#[test]
fn the_table_selects_its_objects_and_goes_to_a_file() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("checked.csv");
    let mut rt = checked();
    change(&mut rt, "selectAll", PanelValue::Toggle(true));
    assert_eq!(
        rt.selected_model_items().len(),
        1,
        "two edges of one surface"
    );
    let file = PanelValue::Text(path.to_string_lossy().into_owned());
    change(&mut rt, "file", file);
    change(&mut rt, "save", PanelValue::Toggle(true));
    let objects = std::fs::read_to_string(&path).unwrap();
    assert!(objects.starts_with("Name,Copies,"), "{objects}");
    assert!(objects.contains("0.05 mm \u{d7}2"), "{objects}");
    change(&mut rt, "details", PanelValue::Toggle(true));
    change(&mut rt, "save", PanelValue::Toggle(true));
    assert!(
        rt.status_message.contains("Replace"),
        "{}",
        rt.status_message
    );
    change(&mut rt, "save", PanelValue::Toggle(true));
    let details = std::fs::read_to_string(&path).unwrap();
    assert!(
        details.starts_with("Problem,Object,Limit,Location"),
        "{details}"
    );
}

#[test]
fn the_next_start_uses_the_options_of_the_last_check() {
    let _lease = crate::test_context::acquire();
    let mut rt = checked();
    assert!(rt.commit_cleanup_panel(false));
    rt.start_command(COMMAND).unwrap();
    assert_eq!(title(&rt).as_deref(), Some("Check Model Results"));
    change(&mut rt, "options", PanelValue::Toggle(true));
    change(&mut rt, "alwaysOpenOptions", PanelValue::Toggle(true));
    change(&mut rt, "check", PanelValue::Toggle(true));
    assert!(rt.commit_cleanup_panel(false));
    rt.start_command(COMMAND).unwrap();
    assert_eq!(title(&rt).as_deref(), Some("Check Model Options"));
}

#[test]
fn the_options_come_back_and_ok_removes_the_mark() {
    let _lease = crate::test_context::acquire();
    let mut rt = checked();
    change(&mut rt, "options", PanelValue::Toggle(true));
    assert_eq!(title(&rt).as_deref(), Some("Check Model Options"));
    change(&mut rt, "checkShortEdges", PanelValue::Toggle(false));
    change(&mut rt, "check", PanelValue::Toggle(true));
    change(&mut rt, "0", PanelValue::Choice("Show".into()));
    assert!(mark_texts(&rt).is_empty(), "no problem is left");
    assert!(rt.commit_cleanup_panel(false));
    assert_eq!(title(&rt), None);
}
