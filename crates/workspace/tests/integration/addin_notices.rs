// SPDX-License-Identifier: GPL-2.0-only
//! Mini-toolbars, panes, prompts, tips, progress bars, and file dialogs of the add-ins: the window
//! gets them, and the answer of the person goes back to the add-in (#4423).

use crate::seq_guids::SeqGuids;
use oblikovati_api::wire::*;
use oblikovati_command_core::{AddInPanelEvent as Did, AddInPanelSpecs, ToolLaunchMode};
use oblikovati_workspace::{
    AddInLeavings, AddInNotice, AddInPanelRevision, MemoryDocumentFiles, Workspace, WorkspaceHost,
};
use serde_json::{Value, json};

struct Session {
    workspace: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
}

impl Session {
    fn new() -> Self {
        Self {
            workspace: Workspace::new(MemoryDocumentFiles::default()),
            guids: SeqGuids::default(),
        }
    }

    fn try_call(&mut self, method: &str, request: Value) -> Result<Value, String> {
        use oblikovati_api::client::Caller;
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, "test");
        let reply = host.call(method, request.to_string().as_bytes());
        let reply = reply.map_err(|cause| cause.0)?;
        Ok(serde_json::from_slice(&reply).unwrap())
    }

    fn call(&mut self, method: &str, request: Value) -> Value {
        self.try_call(method, request).unwrap()
    }

    fn refusal(&mut self, method: &str, request: Value) -> String {
        self.try_call(method, request).unwrap_err()
    }

    fn shown(&mut self) -> AddInPanelSpecs {
        let known = AddInPanelRevision::default();
        let shown = self.workspace.addin_panels(&known);
        shown.map(|(_, specs)| specs).unwrap_or_default()
    }

    /// Apply the action of the person and return the last event that the add-ins get.
    fn act(&mut self, event: Did) -> Value {
        self.workspace.apply_addin_panel_event(event).unwrap();
        let mut events = self.workspace.take_addin_events();
        events.pop().expect("an event")
    }
}

#[test]
fn a_mini_toolbar_tells_its_values_and_its_end() {
    let mut session = Session::new();
    let controls = json!([
        {"id": "on", "kind": oblikovati_api::types::MINI_TOOLBAR_CHECKBOX},
        {"id": "size", "kind": oblikovati_api::types::MINI_TOOLBAR_SLIDER, "min": 0, "max": 9},
        {"id": "way", "kind": oblikovati_api::types::MINI_TOOLBAR_COMBO, "options": ["In", "Out"]}
    ]);
    let toolbar = json!({"id": "mt", "visible": true, "controls": controls});
    session.call(METHOD_MINI_TOOLBAR_SET, json!({"toolbar": toolbar}));
    assert_eq!(session.shown().mini_toolbars.len(), 1);
    let change = |control: &str, value: &str| Did::MiniToolbarChanged {
        toolbar: "mt".into(),
        control: control.into(),
        value: value.into(),
    };
    assert_eq!(session.act(change("on", "true"))["checked"], true);
    assert_eq!(session.act(change("size", "4.5"))["number"], 4.5);
    assert_eq!(session.act(change("way", "Out"))["selected"], 1);
    let bad = session
        .workspace
        .apply_addin_panel_event(change("way", "Up"));
    assert!(bad.unwrap_err().contains("\"Up\""));
    let ended = session.act(Did::MiniToolbarCommitted {
        toolbar: "mt".into(),
        gesture: "ok",
    });
    assert_eq!(ended["type"], EVENT_MINI_TOOLBAR_COMMITTED);
    assert!(session.shown().mini_toolbars.is_empty());
}

#[test]
fn a_toolbar_of_a_command_goes_away_with_the_tool() {
    let mut session = Session::new();
    let part = json!({"type": "part", "name": "P"});
    session.call(METHOD_DOCUMENTS_CREATE, part);
    let tool = ToolLaunchMode::Create;
    let started = session
        .workspace
        .start_command_in_repl("Create.Extrude", tool);
    started.unwrap();
    assert!(session.workspace.repl().active_tool().is_some());
    session.shown();
    for (id, command) in [("tied", "Acme.Move"), ("free", "")] {
        let toolbar = json!({"id": id, "command": command, "visible": true});
        session.call(METHOD_MINI_TOOLBAR_SET, json!({"toolbar": toolbar}));
    }
    assert_eq!(session.shown().mini_toolbars.len(), 2);
    session.workspace.escape_command_line();
    session.workspace.escape_command_line();
    let left = session.shown().mini_toolbars;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, "free");
}

#[test]
fn a_node_of_a_pane_tells_its_gesture_and_lights_its_objects() {
    let mut session = Session::new();
    let node = json!({"id": "op", "label": "Pocket", "highlightRefs": ["face/1"]});
    let root = json!({"id": "root", "label": "Setup", "children": [node]});
    let pane = json!({"pane": {"id": "cam", "title": "CAM", "nodes": [root]}});
    session.call(METHOD_BROWSER_SET_PANE, pane);
    let chosen = session.act(Did::BrowserNodeUsed {
        pane: "cam".into(),
        node: "op".into(),
        gesture: "select",
        menu_item: String::new(),
    });
    assert_eq!(
        (&chosen["pane"], &chosen["node"]),
        (&json!("cam"), &json!("op"))
    );
    assert_eq!(session.workspace.highlighted_items()[0].1, ["face/1"]);
    session.call(METHOD_BROWSER_DELETE_PANE, json!({"id": "cam"}));
    assert!(session.workspace.highlighted_items().is_empty());
    let twice = json!([{"id": "a", "label": "A"}, {"id": "a", "label": "B"}]);
    let pane = json!({"pane": {"id": "cam", "title": "CAM", "nodes": twice}});
    let refused = session.refusal(METHOD_BROWSER_SET_PANE, pane);
    assert!(refused.contains("\"a\""), "{refused}");
}

#[test]
fn a_remembered_answer_answers_the_next_prompt() {
    let mut session = Session::new();
    let remember = oblikovati_api::types::PROMPT_ALLOW_REMEMBER;
    let ask = json!({"id": "q", "message": "Overwrite?", "buttons": ["Yes", "No"],
        "restriction": remember});
    assert_eq!(
        session.call(METHOD_PROMPTS_SHOW, ask.clone())["resolved"],
        false
    );
    let answered = session.act(Did::PromptAnswered {
        prompt: "q".into(),
        answer: "No".into(),
        remembered: true,
    });
    assert_eq!(
        (&answered["answer"], &answered["remembered"]),
        (&json!("No"), &json!(true))
    );
    assert!(session.shown().prompts.is_empty());
    let again = session.call(METHOD_PROMPTS_SHOW, ask);
    assert_eq!(
        (&again["resolved"], &again["answer"]),
        (&json!(true), &json!("No"))
    );
}

#[test]
fn a_hidden_tip_does_not_show_again() {
    let mut session = Session::new();
    let tip = json!({"id": "t", "title": "Saved", "text": "Done"});
    session.call(METHOD_BALLOON_TIP_REGISTER, tip);
    let show = json!({"id": "t"});
    assert_eq!(
        session.call(METHOD_BALLOON_TIP_SHOW, show.clone())["shown"],
        true
    );
    let clicked = session.act(Did::BalloonTipClicked { tip: "t".into() });
    assert_eq!(clicked["type"], EVENT_BALLOON_TIP_CLICKED);
    session.call(METHOD_BALLOON_TIP_SHOW, show.clone());
    let hide = Did::BalloonTipClosed {
        tip: "t".into(),
        suppressed: true,
    };
    session.workspace.apply_addin_panel_event(hide).unwrap();
    assert_eq!(session.call(METHOD_BALLOON_TIP_SHOW, show)["shown"], false);
    assert!(session.shown().balloon_tips.is_empty());
}

#[test]
fn the_person_can_cancel_a_progress_bar() {
    let mut session = Session::new();
    let bar = session.call(
        METHOD_PROGRESS_BEGIN,
        json!({"steps": 10, "message": "Mesh"}),
    );
    let step = json!({"id": bar["id"], "step": 12});
    session.call(METHOD_PROGRESS_UPDATE, step.clone());
    let shown = session.shown().progress;
    assert_eq!((shown[0].1.step, shown[0].1.message.as_str()), (10, "Mesh"));
    let bar = bar["id"].as_i64().unwrap();
    assert_eq!(session.act(Did::ProgressCancelled { bar })["id"], bar);
    let updated = session.call(METHOD_PROGRESS_UPDATE, step);
    assert_eq!(updated["cancelled"], true);
    session.call(METHOD_PROGRESS_END, json!({"id": bar}));
    assert!(session.shown().progress.is_empty());
}

#[test]
fn a_file_dialog_gives_the_paths_to_the_addin() {
    let mut session = Session::new();
    let filter = "Meshes (*.stl *.obj)|*.stl;*.obj";
    let open = json!({"id": "mesh", "filter": filter});
    session.call(METHOD_DIALOGS_SHOW_FILE_DIALOG, open);
    assert_eq!(session.shown().file_dialogs.len(), 1);
    let chosen = session.act(Did::FilesChosen {
        dialog: "mesh".into(),
        paths: vec!["/work/a.stl".into()],
    });
    assert_eq!(chosen["paths"], json!(["/work/a.stl"]));
    for (args, name) in [
        (json!({"id": "x", "filter": "Meshes"}), "\"Meshes\""),
        (json!({"id": "x", "filter": "All|mesh_*.stl"}), "mesh_*.stl"),
        (json!({"id": "x", "filterIndex": 3}), "filterIndex 3"),
        (json!({"id": "x", "initialDir": "parts"}), "\"parts\""),
    ] {
        let refused = session.refusal(METHOD_DIALOGS_SHOW_FILE_DIALOG, args);
        assert!(refused.contains(name), "{refused}");
    }
}

#[test]
fn a_layout_reaches_the_window_and_must_name_known_panels() {
    let mut session = Session::new();
    let layout = |id: &str| json!({"layout": {"rightWindowIds": [id], "rightWidthPx": 300}});
    let refused = session.refusal(METHOD_UI_SET_WORKSPACE_LAYOUT, layout("absent"));
    assert!(refused.contains("\"absent\""), "{refused}");
    let window = json!({"window": {"id": "w", "title": "W", "visible": true}});
    session.call(METHOD_DOCKABLE_WINDOWS_SET, window);
    session.call(METHOD_UI_SET_WORKSPACE_LAYOUT, layout("w"));
    assert_eq!(session.shown().layout.right_width_px, 300);
}

#[test]
fn the_message_center_is_open_until_the_person_closes_it() {
    let mut session = Session::new();
    let severity = oblikovati_api::types::SEVERITY_ERROR;
    let message = json!({"text": "No tool", "severity": severity});
    session.call(METHOD_ERRORS_ADD_MESSAGE, message);
    assert!(session.shown().messages.is_none());
    session.call(METHOD_ERRORS_SHOW, json!({}));
    let shown = session.shown().messages.unwrap();
    assert_eq!(shown.last_message, "No tool");
    let close = Did::MessagesClosed;
    session.workspace.apply_addin_panel_event(close).unwrap();
    assert!(session.shown().messages.is_none());
}

/// Nobody waits for the answer of an add-in that stopped (#4411).
#[test]
fn the_notices_of_a_stopped_addin_close_and_the_others_stay() {
    let mut session = Session::new();
    for id in ["gone", "here"] {
        let prompt = json!({"id": id, "message": "Save?", "buttons": ["Yes"]});
        session.call(METHOD_PROMPTS_SHOW, prompt);
        session.call(METHOD_DIALOGS_SHOW_FILE_DIALOG, json!({"id": id}));
        let tip = json!({"id": id, "title": "Tip", "text": "A tip"});
        session.call(METHOD_BALLOON_TIP_REGISTER, tip);
        session.call(METHOD_BALLOON_TIP_SHOW, json!({"id": id}));
    }
    let gone = || "gone".to_owned();
    let left = AddInLeavings {
        notices: vec![
            AddInNotice::Prompt(gone()),
            AddInNotice::FileDialog(gone()),
            AddInNotice::BalloonTip(gone()),
        ],
        ..AddInLeavings::default()
    };
    session.workspace.forget_addin_leavings(&left);
    let shown = session.shown();
    assert_eq!(shown.prompts.len(), 1);
    assert_eq!(shown.prompts[0].id, "here");
    assert_eq!(shown.file_dialogs.len(), 1);
    assert_eq!(shown.file_dialogs[0].id, "here");
    assert_eq!(shown.balloon_tips.len(), 1);
    assert_eq!(shown.balloon_tips[0].id, "here");
    let unknown = session.refusal(METHOD_BALLOON_TIP_SHOW, json!({"id": "gone"}));
    assert!(unknown.contains("\"gone\""), "{unknown}");
}
