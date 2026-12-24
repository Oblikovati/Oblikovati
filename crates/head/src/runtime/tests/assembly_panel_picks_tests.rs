// SPDX-License-Identifier: GPL-2.0-only
//! A click in the viewport selects components, faces, and edges for an Assembly panel (#4308).

use super::{
    author_extruded_part, call_wire,
    part_panel_picks_tests::{click_at, frame},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiBrowserChoice, GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Look down on two boxes of 2 by 1 by 0.5 cm: one from (0, 0), and one that is moved and
/// turned by 90 degrees about Z, thus it covers x 2.5..3.5 and y 0..2.
pub(super) fn runtime_over_two_boxes() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Box", "5 mm");
    let part = rt.workspace().active_document_id().unwrap().raw();
    let args = json!({"type": "assembly", "name": "Pair"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, args);
    let flat = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let turned = [
        0., -1., 0., 3.5, 1., 0., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    for (name, cells) in [("Box:1", flat), ("Box:2", turned)] {
        let args = json!({"document": part, "name": name, "transform": cells});
        call_wire(&mut rt, METHOD_ASSEMBLY_PLACE, args);
    }
    frame(&mut rt);
    let view = json!({
        "eye": [1, 0.5, 20], "target": [1, 0.5, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

pub(super) const FIRST: [f64; 2] = [1.0, 0.5];
pub(super) const SECOND: [f64; 2] = [3.0, 1.5];

fn open(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

fn items(rt: &Runtime, field: &str) -> Vec<String> {
    rt.assembly_viewport.items(field).to_vec()
}

pub(super) fn placed(rt: &mut Runtime) -> Vec<Value> {
    let reply = call_wire(rt, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    reply["occurrences"].as_array().unwrap().clone()
}

pub(super) fn position(row: &Value) -> [f64; 3] {
    [3, 7, 11].map(|cell| row["transform"][cell].as_f64().unwrap())
}

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
}

#[test]
fn a_copy_takes_each_component_that_the_user_clicks() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    open(&mut rt, "Assembly.Copy");
    click_at(&mut rt, [1.0, 3.0]);
    assert!(items(&rt, "components").is_empty());
    let status = rt.status_message();
    assert!(status.contains("no component"), "{status}");
    click_at(&mut rt, FIRST);
    click_at(&mut rt, SECOND);
    assert_eq!(items(&rt, "components"), ["occurrence/1", "occurrence/2"]);
    let lines = rt.take_work_overlay().expect("an outline").lines;
    assert_eq!(lines.len(), 24, "each box has 12 edges");
    click_at(&mut rt, FIRST);
    assert_eq!(
        items(&rt, "components"),
        ["occurrence/2"],
        "a second click removes"
    );
    click_at(&mut rt, FIRST);
    change(&mut rt, "suffix", PanelValue::Text("_LEFT".into()));
    rt.commit_assembly_panel(false).expect("copied");
    let names = placed(&mut rt).split_off(2);
    let names: Vec<&Value> = names.iter().map(|row| &row["name"]).collect();
    assert_eq!(names, ["Box_LEFT:1", "Box_LEFT:2"]);
}

#[test]
fn a_mirror_uses_the_plane_of_the_clicked_face() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    open(&mut rt, "Assembly.Mirror");
    click_at(&mut rt, SECOND);
    // The first field has its component; the user goes to the plane.
    let field_id = "mirror_plane".to_owned();
    let kind = oblikovati_command_core::SelectorKind::WorkPlane;
    rt.handle_property_panel_event(&PropertyPanelEvent::SelectorActivated { field_id, kind });
    click_at(&mut rt, FIRST);
    rt.commit_assembly_panel(false).expect("mirrored");
    let rows = placed(&mut rt);
    // The top face is at z = 0.5, thus the origin of the copy goes from 0 to 1.
    assert_eq!(position(&rows[2]), [3.5, 0.0, 1.0]);
}

#[test]
fn a_tool_with_a_component_field_takes_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    open(&mut rt, "Assembly.Remove");
    click_at(&mut rt, FIRST);
    let tool = rt.workspace().repl().active_tool().expect("tool");
    let chosen = PanelValue::Selection(vec!["occurrence/1".into()]);
    assert_eq!(tool.commit_values().get("occurrence"), Some(&chosen));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let rows = placed(&mut rt);
    assert_eq!((rows.len(), &rows[0]["name"]), (1, &json!("Box:2")));
}

#[test]
fn control_click_selects_components_for_the_next_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let document = rt.workspace().active_document_id().unwrap().raw();
    for (at, toggle) in [(FIRST, false), (SECOND, true)] {
        let pixel = super::part_panel_picks_tests::pixel_at(&rt, at);
        let extrude_profile = None;
        rt.handle_shell_action(&GuiShellAction::ClickModel {
            document,
            pixel,
            toggle,
            extrude_profile,
        });
    }
    assert_eq!(rt.status_message(), "2 items selected");
    let lines = rt.take_work_overlay().expect("an outline").lines;
    assert_eq!(lines.len(), 24, "each box has 12 edges");
    let far = lines
        .iter()
        .flat_map(|line| line.endpoints)
        .map(|at| at[0])
        .fold(0.0, f64::max);
    assert_eq!(far, 3.5, "the outline is at the placed component");
    open(&mut rt, "Assembly.Copy");
    assert_eq!(items(&rt, "components").len(), 2);
}

#[test]
fn a_browser_row_and_a_click_select_the_same_component() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let document = rt.workspace().active_document_id().unwrap().raw();
    let browser = rt.build_frame_commands().browser.expect("browser");
    let path = browser.occurrences[1].path.clone();
    let choice = GuiBrowserChoice::Occurrence(path.clone());
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    assert_eq!(rt.selected_model_items(), ["occurrence/2"]);
    let browser = rt.build_frame_commands().browser.expect("browser");
    assert_eq!(browser.selected_occurrence, Some(path));
}

#[test]
fn a_hidden_component_is_not_drawn_and_not_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let hide = json!({"id": 1, "visible": false});
    call_wire(&mut rt, METHOD_ASSEMBLY_SET_VISIBLE, hide);
    frame(&mut rt);
    open(&mut rt, "Assembly.Copy");
    click_at(&mut rt, FIRST);
    assert!(items(&rt, "components").is_empty());
    click_at(&mut rt, SECOND);
    assert_eq!(items(&rt, "components"), ["occurrence/2"]);
}
