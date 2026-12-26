// SPDX-License-Identifier: GPL-2.0-only
//! The add-in panels: what the host refuses, what the window gets, and what the add-ins hear (#4411).

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::{AddInControlId, AddInModalAction, AddInPanelEvent, AddInPanelSpecs};
use oblikovati_workspace::{AddInPanelRevision, MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Files = Workspace<MemoryDocumentFiles>;

fn workspace() -> Files {
    Files::new(MemoryDocumentFiles::default())
}

fn ask(workspace: &mut Files, method: &str, args: Value) -> Value {
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(workspace, &mut guids, "test");
    call(&host, method, args)
}

fn refused(workspace: &mut Files, method: &str, args: Value) -> String {
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(workspace, &mut guids, "test");
    call_err(&host, method, args)
}

fn set_window(workspace: &mut Files, controls: Value) {
    let window = json!({"id": "win", "title": "Acme", "visible": true, "controls": controls});
    ask(
        workspace,
        METHOD_DOCKABLE_WINDOWS_SET,
        json!({"window": window}),
    );
}

fn shown(workspace: &mut Files) -> AddInPanelSpecs {
    let nothing = AddInPanelRevision::default();
    workspace.addin_panels(&nothing).unwrap_or_default().1
}

fn at(control: &str) -> AddInControlId {
    AddInControlId {
        panel: "win".into(),
        control: control.into(),
    }
}

#[test]
fn a_panel_that_the_window_cannot_draw_is_refused() {
    let mut ws = workspace();
    let series = |series: Value| json!({"id": "p", "kind": 19, "plot": {"series": [series]}});
    let canvas = |canvas: Value| json!({"id": "c", "kind": 20, "canvas": canvas});
    let wrong = [
        (
            json!({"id": "x", "kind": 99}),
            "kind 99: expected a kind from 0 to",
        ),
        (series(json!({"id": "s", "kind": "pie"})), "kind \"pie\""),
        (
            series(json!({"id": "s", "kind": "line", "x": [1, 2], "y": [1]})),
            "2 x, 1 y",
        ),
        (
            series(json!({"id": "s", "x": [1, 2], "y": [1, 2], "keys": ["a"]})),
            "got 1 keys for 2 points",
        ),
        (canvas(json!({"kind": "photo"})), "canvas kind \"photo\""),
        (
            canvas(json!({"kind": "scalarGrid", "width": 2, "height": 2, "scalars": [1]})),
            "canvas 2 × 2 with 1 scalars",
        ),
    ];
    for (control, cause) in wrong {
        let group = json!({"id": "g", "kind": 10, "children": [control]});
        let window = json!({"id": "win", "title": "Acme", "controls": [group]});
        let args = json!({"window": window});
        let error = refused(&mut ws, METHOD_DOCKABLE_WINDOWS_SET, args);
        assert!(error.contains(cause), "{error}");
    }
    assert_eq!(shown(&mut ws), AddInPanelSpecs::default());
}

#[test]
fn an_unknown_window_or_control_is_refused_by_name() {
    let mut ws = workspace();
    let args = |window: &str, control: &str| json!({"windowId": window, "controlId": control, "value": "1"});
    let method = METHOD_DOCKABLE_WINDOWS_SET_VALUE;
    assert!(refused(&mut ws, method, args("gone", "a")).contains("\"gone\""));
    set_window(&mut ws, json!([{"id": "a", "kind": 3}]));
    assert!(refused(&mut ws, method, args("win", "b")).contains("\"b\""));
}

#[test]
fn a_refused_patch_changes_nothing() {
    let mut ws = workspace();
    set_window(&mut ws, json!([{"id": "a", "kind": 3, "value": "old"}]));
    let patches = json!([{"id": "a", "value": "new"}, {"id": "gone", "value": "new"}]);
    let args = json!({"windowId": "win", "controls": patches});
    refused(&mut ws, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    let value = |ws: &mut Files| {
        shown(ws).windows[0].controls.as_ref().unwrap()[0]
            .value
            .clone()
    };
    assert_eq!(value(&mut ws), "old");
    let args = json!({"windowId": "win", "controls": [{"id": "a", "value": "new"}]});
    ask(&mut ws, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    assert_eq!(value(&mut ws), "new");
}

#[test]
fn a_partial_patch_validates_merged_plot_and_canvas_controls() {
    let mut ws = workspace();
    let plot = json!({"title": "Force", "series": [{"id": "s", "x": [1, 2], "y": [3, 4]}]});
    let canvas = json!({"kind": "scalarGrid", "width": 1, "height": 1, "scalars": [0.5]});
    set_window(
        &mut ws,
        json!([
            {"id": "plot", "kind": 19, "plot": plot},
            {"id": "grid", "kind": 20, "canvas": canvas},
        ]),
    );
    let bad_plot = json!({"title": "Force", "series": [{"id": "s", "x": [1, 2], "y": [3]}]});
    let args = json!({"windowId": "win", "controls": [{"id": "plot", "plot": bad_plot}]});
    let err = refused(&mut ws, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    assert!(err.contains("expected the same number"), "{err}");

    let bad_keys = json!({"title": "Force", "series": [{"id": "s", "x": [1, 2], "y": [3, 4], "keys": ["only-one"]}]});
    let args = json!({"windowId": "win", "controls": [{"id": "plot", "plot": bad_keys}]});
    let err = refused(&mut ws, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    assert!(err.contains("got 1 keys for 2 points"), "{err}");

    let bad_canvas = json!({"kind": "scalarGrid", "width": 2, "height": 2, "scalars": [0.5]});
    let args = json!({"windowId": "win", "controls": [{"id": "grid", "canvas": bad_canvas}]});
    let err = refused(&mut ws, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    assert!(err.contains("expected one scalar for each cell"), "{err}");

    let kept = shown(&mut ws).windows[0].controls.clone().unwrap();
    assert_eq!(
        kept[0].plot.as_deref().unwrap().series.as_ref().unwrap()[0]
            .y
            .as_ref()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        kept[1]
            .canvas
            .as_deref()
            .unwrap()
            .scalars
            .as_ref()
            .unwrap()
            .len(),
        1
    );
}

/// The window and the other controls are the same as before, also inside of a group.
#[test]
fn a_patch_changes_only_the_named_controls() {
    let mut ws = workspace();
    let rows = json!([{"key": "m1", "cells": ["Mode 1", "42"]}]);
    let plot = json!({"title": "Force", "series": [{"id": "s", "x": [1, 2], "y": [3, 4]}]});
    let inner = json!([
        {"id": "a", "kind": 3, "text": "Load", "value": "old", "tooltip": "Static", "unit": "N"},
        {"id": "b", "kind": 3, "text": "Length", "value": "5"},
    ]);
    let controls = json!([
        {"id": "g", "kind": 10, "text": "Input", "children": inner},
        {"id": "modes", "kind": 14, "tableColumns": ["Mode", "Hz"], "tableRows": rows},
        {"id": "plot", "kind": 19, "plot": plot},
    ]);
    let placement = json!({"slot": 2, "defaultWidth": 410});
    let window = json!({"id": "win", "title": "Acme", "visible": true, "dock": 2,
        "placement": placement, "controls": controls});
    let args = json!({"window": window});
    ask(&mut ws, METHOD_DOCKABLE_WINDOWS_SET, args);
    let mut expected = shown(&mut ws);

    let rows = json!([{"key": "m1", "cells": ["Mode 1", "77"]}]);
    let patches = json!([{"id": "a", "value": "new"}, {"id": "modes", "tableRows": rows}]);
    let args = json!({"windowId": "win", "controls": patches});
    ask(&mut ws, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    let controls = expected.windows[0].controls.as_mut().unwrap();
    controls[0].children.as_mut().unwrap()[0].value = "new".into();
    let cells = &mut controls[1].table_rows.as_mut().unwrap()[0].cells;
    *cells = Some(vec!["Mode 1".into(), "77".into()]);
    assert_eq!(shown(&mut ws), expected);
}

#[test]
fn the_window_reads_the_panels_only_after_a_change() {
    let mut ws = workspace();
    set_window(&mut ws, json!([]));
    let (known, _) = ws.addin_panels(&AddInPanelRevision::default()).unwrap();
    ask(&mut ws, METHOD_DOCKABLE_WINDOWS_LIST, json!({}));
    assert_eq!(ws.addin_panels(&known), None);
    set_window(&mut ws, json!([{"id": "a", "kind": 0}]));
    assert!(ws.addin_panels(&known).is_some());
}

#[test]
fn a_window_of_an_environment_is_there_only_in_this_environment() {
    let mut ws = workspace();
    let placement = json!({"environmentId": "acme.fea"});
    let window = json!({"id": "win", "title": "Acme", "visible": true, "placement": placement});
    ask(
        &mut ws,
        METHOD_DOCKABLE_WINDOWS_SET,
        json!({"window": window}),
    );
    assert!(shown(&mut ws).windows.is_empty());
}

#[test]
fn an_edit_of_a_person_changes_the_panel_and_reaches_the_addin() {
    let mut ws = workspace();
    let rows = json!([{"ref": "face/1"}, {"ref": "face/2"}]);
    set_window(
        &mut ws,
        json!([{"id": "a", "kind": 3}, {"id": "faces", "kind": 12, "rows": rows}]),
    );
    ws.take_addin_events();
    let reference = "face/1".into();
    let edits = [
        AddInPanelEvent::ValueChanged {
            at: at("a"),
            value: "7".into(),
        },
        AddInPanelEvent::ReferenceRemoved {
            at: at("faces"),
            reference,
        },
        AddInPanelEvent::WindowClosed {
            window: "win".into(),
        },
    ];
    for edit in edits {
        ws.apply_addin_panel_event(edit).unwrap();
    }
    let events = ws.take_addin_events();
    assert_eq!(events[0]["type"], EVENT_PANEL_VALUE_CHANGED);
    assert_eq!(
        (&events[0]["controlId"], &events[0]["value"]),
        (&json!("a"), &json!("7"))
    );
    assert_eq!(events[1]["type"], EVENT_PANEL_REFERENCES_CHANGED);
    assert_eq!(events[1]["refs"], json!(["face/2"]));
    assert_eq!(events[2]["type"], EVENT_DOCKABLE_WINDOW_CHANGED);
    assert_eq!(events[2]["visible"], json!(false));
    assert!(shown(&mut ws).windows.is_empty());
}

#[test]
fn a_list_takes_only_the_selected_objects_that_it_accepts() {
    let mut ws = workspace();
    ask(
        &mut ws,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Plate"}),
    );
    ask(
        &mut ws,
        METHOD_MODEL_SELECT,
        json!({"refs": ["edge/3", "face/4"]}),
    );
    set_window(
        &mut ws,
        json!([{"id": "faces", "kind": 12, "accepts": ["face"]}]),
    );
    for expected in [Ok(()), Err(())] {
        let added = AddInPanelEvent::SelectionAdded { at: at("faces") };
        // The second time the face is already in the list.
        assert_eq!(ws.apply_addin_panel_event(added).map_err(drop), expected);
        let rows = shown(&mut ws).windows[0].controls.as_ref().unwrap()[0]
            .rows
            .clone();
        let refs: Vec<_> = rows.iter().flatten().map(|row| row.ref_.as_str()).collect();
        assert_eq!(refs, ["face/4"]);
    }
}

#[test]
fn an_empty_selection_adds_nothing_and_says_so() {
    let mut ws = workspace();
    set_window(
        &mut ws,
        json!([{"id": "faces", "kind": 12, "accepts": ["face"]}]),
    );
    let added = ws.apply_addin_panel_event(AddInPanelEvent::SelectionAdded { at: at("faces") });
    let error = added.unwrap_err();
    assert!(error.contains("it accepts face"), "{error}");
}

#[test]
fn the_answers_of_a_task_panel_and_a_dialog_reach_the_addin() {
    let mut ws = workspace();
    ask(
        &mut ws,
        METHOD_TASK_PANEL_SHOW,
        json!({"panel": {"id": "task", "title": "Bolt"}}),
    );
    let pages = json!([{"id": "one", "title": "1"}, {"id": "two", "title": "2"}]);
    let dialog = json!({"id": "dlg", "title": "Setup", "navigation": "wizard", "pages": pages});
    ask(
        &mut ws,
        METHOD_DIALOGS_SHOW_MODAL,
        json!({"dialog": dialog}),
    );
    assert_eq!(shown(&mut ws).modals[0].active_page_id, "one");
    ws.take_addin_events();
    let (panel, dialog) = (|| "task".to_owned(), || "dlg".to_owned());
    let action = AddInModalAction::PageChanged;
    let answers = [
        AddInPanelEvent::TaskPanelApplied { panel: panel() },
        AddInPanelEvent::TaskPanelClosed {
            panel: panel(),
            accepted: true,
        },
        AddInPanelEvent::ModalAction {
            dialog: dialog(),
            action,
            page: "two".into(),
        },
    ];
    for answer in answers {
        ws.apply_addin_panel_event(answer).unwrap();
    }
    assert_eq!(shown(&mut ws).modals[0].active_page_id, "two");
    let closed = AddInPanelEvent::ModalClosed {
        dialog: dialog(),
        accepted: false,
    };
    ws.apply_addin_panel_event(closed).unwrap();
    let events = ws.take_addin_events();
    let types: Vec<_> = events
        .iter()
        .map(|event| event["type"].as_str().unwrap())
        .collect();
    let expected = [
        EVENT_TASK_PANEL_APPLIED,
        EVENT_TASK_PANEL_CLOSED,
        EVENT_MODAL_DIALOG_ACTION,
        EVENT_MODAL_DIALOG_CLOSED,
    ];
    assert_eq!(types, expected);
    assert_eq!(shown(&mut ws), AddInPanelSpecs::default());
}

#[test]
fn a_help_button_asks_for_the_page_of_its_context() {
    let mut ws = workspace();
    let register = |base: &str| json!({"source": "acme", "base": base});
    let method = METHOD_HELP_REGISTER_CONTEXT;
    let error = refused(&mut ws, method, register("calc"));
    assert!(error.contains("\"calc\""), "{error}");
    ask(&mut ws, method, register("https://acme.example/help/"));
    let press = |context: &str| AddInPanelEvent::HelpRequested {
        context: context.into(),
    };
    ws.apply_addin_panel_event(press("acme/bolts")).unwrap();
    let page = "https://acme.example/help/bolts";
    assert_eq!(ws.take_help_address().as_deref(), Some(page));
    assert_eq!(
        ws.take_help_address(),
        None,
        "the window opens the page one time"
    );
    assert!(ws.apply_addin_panel_event(press("other")).is_err());
    ask(
        &mut ws,
        METHOD_HELP_DISPLAY,
        json!({"source": "acme", "topic": "bolts"}),
    );
    assert_eq!(ws.take_help_address().as_deref(), Some(page));
}
