// SPDX-License-Identifier: GPL-2.0-only
//! The view locations of the active drawing count through all sheets in order.

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::{types::DRAWING_VIEW_BASE, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

#[test]
fn view_locations_count_through_all_sheets() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    assert!(ws.active_drawing_views().is_none());
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_document(&host, "drawing", "Sheets");
    call(
        &host,
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        json!({"fullDocumentName": "part.opd"}),
    );
    for name in ["Front", "Top"] {
        call(
            &host,
            METHOD_DRAWING_VIEWS_ADD_BASE,
            json!({"name": name, "scale": 1.0}),
        );
    }
    call(
        &host,
        METHOD_DRAWING_ADD_SHEET,
        json!({"name": "Second", "size": "a3"}),
    );
    call(
        &host,
        METHOD_DRAWING_VIEWS_ADD_BASE,
        json!({"name": "Detail", "scale": 1.0}),
    );
    drop(host);
    let views = ws.active_drawing_views().unwrap();
    let places: Vec<_> = views
        .iter()
        .map(|view| {
            (
                view.name.as_str(),
                view.sheet_index,
                view.view_index,
                view.ordinal,
            )
        })
        .collect();
    assert_eq!(
        places,
        [("Front", 0, 0, 1), ("Top", 0, 1, 2), ("Detail", 1, 0, 3)]
    );
    assert!(views.iter().all(|view| view.kind == DRAWING_VIEW_BASE));
}
