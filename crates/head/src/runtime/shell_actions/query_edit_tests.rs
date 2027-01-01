// SPDX-License-Identifier: GPL-2.0-only
//! Query Edit on the live runtime (#4405).
use super::{COMMAND, NO_HISTORY, PROMPT};
use crate::runtime::{
    DesktopRuntime,
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_rectangle},
    },
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn running(has_history: bool) -> Runtime {
    let mut rt = runtime_over_rectangle();
    let row = |y: f64| [0.0, 1.0, 2.0].map(|x| [x, y, 0.0]);
    let args = json!({ "uCurves": [row(0.0), row(1.0), row(2.0)] });
    call_wire(
        &mut rt,
        "features.add",
        json!({ "kind": "networkSurface", "args": args }),
    );
    frame(&mut rt);
    if !has_history {
        let key = rt.listed_bodies().unwrap().last().unwrap().key.clone();
        let args = json!({ "bodyKey": key });
        call_wire(
            &mut rt,
            "features.add",
            json!({ "kind": "convertToBaseFeature", "args": args }),
        );
        let source = rt.listed_bodies().unwrap();
        let source = source.iter().find(|body| body.key == key).unwrap();
        // The source has the same place, and a click must not find it.
        let args = json!({ "id": source.feature_id });
        call_wire(&mut rt, "features.delete", args);
        frame(&mut rt);
    }
    rt.start_command(COMMAND).unwrap();
    assert_eq!(rt.status_message(), PROMPT);
    rt
}

fn middle(rt: &Runtime) -> [i32; 2] {
    rt.badge_pixel([1.3, 1.2, 0.0])
        .expect("a place in the view")
}

fn panel(rt: &Runtime) -> Option<String> {
    let spec = rt.shell.property_panel().active_spec();
    spec.map(|spec| spec.title.clone())
}

#[test]
fn the_left_button_opens_the_feature_of_a_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(true);
    let at = middle(&rt);
    assert!(rt.try_route_evaluation_click(at, false));
    assert!(
        rt.workspace().repl().active_tool().is_some(),
        "{:?}",
        rt.status_message()
    );
    assert!(!rt.query_takes_clicks(), "the panel has the clicks");
    rt.cancel_part_panel();
    assert!(rt.query_takes_clicks(), "the tool continues");
}

#[test]
fn the_view_shows_the_input_curves_of_the_opened_feature() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(true);
    let bodies = rt.listed_bodies().unwrap();
    let keys = bodies.iter().filter_map(|body| body.edge_keys.as_ref());
    let edge = keys.flatten().next().expect("an edge").clone();
    assert!(rt.end_query_edit());
    rt.note_query_inputs([&edge].into_iter());
    assert!(rt.frame.query_inputs.is_empty(), "the tool does not run");
    rt.start_command(COMMAND).unwrap();
    rt.note_query_inputs([&edge, &"sketch:1".to_owned()].into_iter());
    assert_eq!(rt.frame.query_inputs.len(), 1);
    let mut commands = oblikovati_gui::GuiCommandState::default();
    rt.draw_query_inputs(&mut commands);
    assert_eq!(commands.gizmo_lines.len(), 1);
}

#[test]
fn an_object_without_history_can_be_queried_but_not_edited() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(false);
    let at = middle(&rt);
    assert!(rt.try_route_evaluation_click(at, false));
    assert_eq!((rt.status_message(), panel(&rt)), (NO_HISTORY, None));
    assert!(rt.query_object_at(at));
    assert_eq!(panel(&rt).as_deref(), Some("Information"));
}

#[test]
fn the_report_closes_with_ok_and_escape_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(true);
    let at = middle(&rt);
    assert!(rt.query_object_at(at));
    assert!(rt.commit_query_panel());
    assert!(
        rt.query_takes_clicks(),
        "the tool stays for the next object"
    );
    assert!(rt.end_query_edit());
    assert!(!rt.query_object_at(at));
}
