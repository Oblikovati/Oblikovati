// SPDX-License-Identifier: GPL-2.0-only
//! Construction Vector on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{call_wire, part_panel_picks_tests::runtime_over_box};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn started() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command(COMMAND).unwrap();
    rt
}

/// The origin, the direction and the length in cm of each axis that is not one of the part.
fn vectors(rt: &mut Runtime) -> Vec<[Value; 3]> {
    let listed = call_wire(rt, "workAxes.list", json!({}));
    let axes = listed["axes"].as_array().unwrap().iter();
    let own = axes.filter(|axis| axis["isOrigin"] == json!(false));
    own.map(|axis| ["origin", "direction", "length"].map(|key| axis[key].clone()))
        .collect()
}

#[test]
fn two_typed_places_make_a_vector_and_the_tool_goes_on() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    assert_eq!(rt.submit_repl_line("10 0 0").error, "");
    assert!(rt.status_message.contains("end vector position"));
    assert!(vectors(&mut rt).is_empty());
    assert_eq!(rt.submit_repl_line("r 0 0 50").error, "");
    let wanted = [json!([1.0, 0.0, 0.0]), json!([0.0, 0.0, 1.0]), json!(5.0)];
    assert_eq!(vectors(&mut rt), [wanted]);
    assert_eq!(rt.submit_repl_line("0 0 0").error, "", "the next start");
    assert!(rt.submit_repl_line("1 2").error.contains("x, y and z"));
    rt.escape_active_interaction();
    assert!(!rt.frame.construction_vector.is_running());
    assert_eq!(vectors(&mut rt).len(), 1);
}

#[test]
fn a_vector_without_a_length_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    rt.submit_repl_line("10 10 10");
    assert_eq!(rt.submit_repl_line("10 10 10").error, NO_LENGTH);
    let one = PanelValue::Expression("1 mm".into());
    assert!(rt.edit_vector_panel(FIELDS[0], &one));
    assert!(rt.edit_vector_panel(FIELDS[3], &one));
    rt.commit_vector_panel(false);
    assert_eq!(rt.status_message, NO_LENGTH);
    assert!(vectors(&mut rt).is_empty());
    assert!(rt.vector_panel_is_open());
    assert!(rt.edit_vector_panel(FIELDS[4], &one));
    rt.commit_vector_panel(false);
    assert!(!rt.vector_panel_is_open());
    assert_eq!(vectors(&mut rt)[0][1], json!([0.0, 1.0, 0.0]));
}

#[test]
fn show_name_gives_the_vector_a_name_in_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    assert!(rt.edit_vector_panel(SHOW_NAME, &PanelValue::Toggle(true)));
    rt.submit_repl_line("0 0 0");
    assert_eq!(rt.submit_repl_line("10 0 0").error, "");
    crate::runtime::tests::part_panel_picks_tests::frame(&mut rt);
    let mut commands = oblikovati_gui::GuiCommandState::default();
    rt.draw_shown_names(&mut commands);
    let names: Vec<_> = commands.backed_labels.iter().map(|it| &it.2).collect();
    assert_eq!(names, ["vec1"]);
}

#[test]
fn reset_clears_the_fields() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    rt.edit_vector_panel(FIELDS[1], &PanelValue::Expression("7 mm".into()));
    assert!(rt.edit_vector_panel(RESET, &PanelValue::Toggle(true)));
    assert_eq!(rt.frame.construction_vector.places[1], "0 mm");
    assert!(!rt.edit_vector_panel("Length", &PanelValue::Toggle(true)));
}
