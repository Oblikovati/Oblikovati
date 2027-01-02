// SPDX-License-Identifier: GPL-2.0-only
//! Transaction lifecycle (`begin`, `end`, `abort`, `undo`, `redo`, `state`, `history`) wire handlers.

use super::{
    decode_wire_arguments,
    documents::{active_id, resolve_doc_id},
    encode_wire_reply, ok_reply,
};
use crate::{
    session::{HistoryLabel, OpenDocument},
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};

pub(super) fn try_transaction(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_TRANSACTION_BEGIN => tx_begin(ws, request),
        METHOD_TRANSACTION_END => tx_end(ws),
        METHOD_TRANSACTION_ABORT => tx_abort(ws),
        METHOD_TRANSACTION_UNDO => tx_undo(ws),
        METHOD_TRANSACTION_REDO => tx_redo(ws),
        METHOD_TRANSACTION_STATE => tx_state(ws),
        METHOD_TRANSACTION_HISTORY => tx_history(ws, request),
        METHOD_TRANSACTION_JUMP_TO => tx_jump_to(ws, request),
        _ => return None,
    })
}

fn tx_begin(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: TransactionBeginArgs = decode_wire_arguments(METHOD_TRANSACTION_BEGIN, request)?;
    let id = active_id(ws)?;
    let name = if args.label.is_empty() {
        "Transaction".into()
    } else {
        args.label
    };
    begin_open_tx(ws.document_mut(id).expect("active"), name)?;
    ok_reply()
}

fn begin_open_tx(doc: &mut OpenDocument, name: String) -> Result<(), Error> {
    match doc {
        OpenDocument::Part(s) => s.begin_transaction(name).map(|_| ()),
        OpenDocument::Assembly(s) => s.begin_transaction(name).map(|_| ()),
        OpenDocument::Drawing(s) => s.begin_transaction(name).map(|_| ()),
        OpenDocument::Presentation(s) => s.begin_transaction(name).map(|_| ()),
    }
    .map_err(|e| Error(e.to_string()))
}

fn tx_end(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    let id = active_id(ws)?;
    let (kind, generation) = {
        let doc = ws.document_mut(id).expect("active");
        let generation = doc.commit().map_err(|e| Error(e.to_string()))?;
        (doc.kind(), generation)
    };
    ws.relink_document_references(id);
    ws.after_document_mutated(id, kind, Some(generation))
        .map_err(|e| Error(e.to_string()))?;
    tx_state(ws)
}

fn tx_abort(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    let id = active_id(ws)?;
    ws.document_mut(id)
        .expect("active")
        .rollback()
        .map_err(|e| Error(e.to_string()))?;
    ws.relink_document_references(id);
    tx_state(ws)
}

fn tx_undo(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    ws.undo_step().map_err(|e| Error(e.to_string()))?;
    tx_state(ws)
}

fn tx_redo(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    ws.redo_step().map_err(|e| Error(e.to_string()))?;
    tx_state(ws)
}

fn tx_state(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let doc = ws
        .active_document()
        .ok_or_else(|| Error("transaction.state: no active document".into()))?;
    let steps = [ws.next_level_undo(), ws.next_level_redo()];
    let [undo_step, redo_step] = steps.map(|step| step.map(|step| step.label.clone()));
    let last_name = |labels: &[HistoryLabel]| labels.last().map(|label| label.name.clone());
    encode_wire_reply(&UndoState {
        can_undo: undo_step.is_some() || doc.can_undo(),
        can_redo: redo_step.is_some() || doc.can_redo(),
        next_undo: undo_step
            .or_else(|| last_name(doc.undo_labels()))
            .unwrap_or_default(),
        next_redo: redo_step
            .or_else(|| last_name(doc.redo_labels()))
            .unwrap_or_default(),
    })
}

fn tx_history(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: TransactionHistoryArgs = decode_wire_arguments(METHOD_TRANSACTION_HISTORY, request)?;
    let id = resolve_doc_id(ws, args.document)?;
    history_reply(ws, id)
}

fn history_reply(
    ws: &WorkspaceState,
    id: oblikovati_foundation::DocumentId,
) -> Result<Vec<u8>, Error> {
    let doc = ws
        .document(id)
        .ok_or_else(|| Error("transaction.history: document not open".into()))?;
    let (position, entries) = build_history_entries(doc);
    encode_wire_reply(&TransactionHistory {
        document: id.raw(),
        name: doc.display_name().to_owned(),
        position,
        entries: Some(entries),
    })
}

fn build_history_entries(doc: &OpenDocument) -> (i64, Vec<TransactionHistoryEntry>) {
    let mut entries: Vec<_> = doc.undo_labels().iter().map(history_entry).collect();
    let position = entries.len() as i64;
    entries.extend(doc.redo_labels().iter().rev().map(history_entry));
    (position, entries)
}

fn history_entry(label: &HistoryLabel) -> TransactionHistoryEntry {
    TransactionHistoryEntry {
        label: label.name.clone(),
        saved: false,
    }
}

fn tx_jump_to(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: TransactionJumpToArgs = decode_wire_arguments(METHOD_TRANSACTION_JUMP_TO, request)?;
    let id = resolve_doc_id(ws, args.document)?;
    let (current, target) = resolve_jump_bounds(ws, id, args.position)?;
    for _ in target..current {
        ws.undo(id).map_err(|e| Error(e.to_string()))?;
    }
    for _ in current..target {
        ws.redo(id).map_err(|e| Error(e.to_string()))?;
    }
    history_reply(ws, id)
}

fn resolve_jump_bounds(
    ws: &WorkspaceState,
    id: oblikovati_foundation::DocumentId,
    position: i64,
) -> Result<(usize, usize), Error> {
    let doc = ws
        .document(id)
        .ok_or_else(|| Error("transaction.jumpTo: document not open".into()))?;
    let current = doc.undo_labels().len();
    let total = current + doc.redo_labels().len();
    let err = |msg: String| Error(format!("transaction.jumpTo: {msg}"));
    let target = usize::try_from(position)
        .map_err(|_| err(format!("invalid negative position {position}")))?;
    if target > total {
        return Err(err(format!("position {target} out of range 0..={total}")));
    }
    Ok((current, target))
}
