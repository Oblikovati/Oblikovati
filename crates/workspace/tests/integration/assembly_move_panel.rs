// SPDX-License-Identifier: GPL-2.0-only
//! The Move Component panel moves an occurrence from its position (#4308).
use super::seq_guids::SeqGuids;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentKind;
use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
use std::collections::BTreeMap;

/// A quarter turn about Z at (2, 3, 4), row by row.
const TURNED: [f64; 16] = [
    0.0, -1.0, 0.0, 2.0, 1.0, 0.0, 0.0, 3.0, 0.0, 0.0, 1.0, 4.0, 0.0, 0.0, 0.0, 1.0,
];

/// Row 2, column 2 of the row-major matrix.
const Z_SCALE_CELL: usize = 10;

#[test]
fn a_placement_without_volume_is_refused() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    for (kind, name) in [(DocumentKind::Part, "P"), (DocumentKind::Assembly, "A")] {
        ws.create_document(kind, name, "0.171.0", &mut guids)
            .unwrap();
    }
    let mut flat = TURNED;
    flat[Z_SCALE_CELL] = 0.0;
    let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let client = oblikovati_api::client::Client::new(&host);
    let refused = client
        .assembly()
        .place(&oblikovati_api::wire::PlaceOccurrenceArgs {
            name: "P:1".into(),
            document: 1,
            transform: oblikovati_api::types::Matrix { cells: flat },
        });
    let refused = refused.unwrap_err().to_string();
    assert!(refused.contains("has an inverse"), "{refused}");
    let listed = client.assembly().occurrences(&Default::default()).unwrap();
    assert!(listed.occurrences.unwrap_or_default().is_empty());
}

#[test]
fn a_move_adds_the_offset_and_keeps_the_rotation() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let part = ws
        .create_document(DocumentKind::Part, "P", "0.171.0", &mut guids)
        .unwrap();
    let assembly = ws
        .create_document(DocumentKind::Assembly, "A", "0.171.0", &mut guids)
        .unwrap();
    let host = oblikovati_workspace::WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let client = oblikovati_api::client::Client::new(&host);
    let placed = client
        .assembly()
        .place(&oblikovati_api::wire::PlaceOccurrenceArgs {
            name: "P:1".into(),
            document: part.raw(),
            transform: oblikovati_api::types::Matrix { cells: TURNED },
        })
        .unwrap();
    let occurrence = PanelValue::Selection(vec![placed.occurrence.id.to_string()]);
    let values = BTreeMap::from([
        ("occurrence".to_owned(), occurrence),
        ("offset".to_owned(), PanelValue::Expression("15 mm".into())),
    ]);
    ws.commit_assembly_panel_values("Assembly.Transform", &values)
        .unwrap();
    let document = ws.document(assembly).unwrap().as_assembly().unwrap();
    let moved = &document.document().occurrences()[0].transform;
    let mut expected = TURNED;
    expected[3] = 3.5;
    assert_eq!(moved.as_slice(), expected);
}
