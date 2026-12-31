// SPDX-License-Identifier: GPL-2.0-only
//! Each change of the history replies with the type that the contract gives it (#4405). The
//! methods replied `{"ok":true}`, and a client then read that nothing can be undone or redone.

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn with_part(check: impl FnOnce(&dyn Caller, u64)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
    let part = create_document(&host, "part", "Doc");
    check(&host, part);
}

/// The reply as the type of the contract. The type accepts an absent field, thus the fields are
/// also read from the text.
fn undo_state(host: &dyn Caller, method: &str) -> UndoState {
    let reply = call(host, method, json!({}));
    assert!(
        reply["canUndo"].is_boolean() && reply["canRedo"].is_boolean(),
        "{method}: expected an UndoState, got {reply}"
    );
    serde_json::from_value(reply).unwrap()
}

fn can(host: &dyn Caller, method: &str) -> [bool; 2] {
    let state = undo_state(host, method);
    let current: UndoState =
        serde_json::from_value(call(host, METHOD_TRANSACTION_STATE, json!({}))).unwrap();
    assert_eq!(state, current, "{method}");
    [state.can_undo, state.can_redo]
}

fn begin(host: &dyn Caller) {
    call(host, METHOD_TRANSACTION_BEGIN, json!({"label": "Width"}));
}

fn add_width(host: &dyn Caller) {
    let args = json!({"name": "width", "expression": "20 mm"});
    call(host, METHOD_PARAMETERS_ADD, args);
}

fn jump(host: &dyn Caller, position: i64) -> TransactionHistory {
    let reply: Value = call(
        host,
        METHOD_TRANSACTION_JUMP_TO,
        json!({"position": position}),
    );
    serde_json::from_value(reply).unwrap()
}

#[test]
fn each_history_step_tells_what_can_be_undone_and_redone() {
    with_part(|host, _| {
        begin(host);
        add_width(host);
        assert_eq!(can(host, METHOD_TRANSACTION_END), [true, false]);
        assert_eq!(can(host, METHOD_TRANSACTION_UNDO), [false, true]);
        assert_eq!(can(host, METHOD_TRANSACTION_REDO), [true, false]);
        begin(host);
        assert_eq!(can(host, METHOD_TRANSACTION_ABORT), [true, false]);
        let state = undo_state(host, METHOD_TRANSACTION_UNDO);
        assert_eq!(state.next_redo, "Width");
    });
}

#[test]
fn an_empty_history_has_the_same_types_of_reply() {
    with_part(|host, part| {
        begin(host);
        assert_eq!(can(host, METHOD_TRANSACTION_ABORT), [false, false]);
        let history = jump(host, 0);
        assert_eq!((history.document, history.position), (part, 0));
        assert_eq!(history.entries.map(|entries| entries.len()), Some(0));
        for method in [METHOD_TRANSACTION_UNDO, METHOD_TRANSACTION_REDO] {
            assert!(host.call(method, b"{}").is_err(), "{method}: nothing to do");
        }
    });
}

#[test]
fn a_jump_gives_the_history_at_its_new_position() {
    with_part(|host, part| {
        add_width(host);
        for position in [0, 1] {
            let history = jump(host, position);
            assert_eq!((history.document, history.position), (part, position));
            assert_eq!(history.entries.map(|entries| entries.len()), Some(1));
        }
    });
}
