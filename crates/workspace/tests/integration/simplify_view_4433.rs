// SPDX-License-Identifier: GPL-2.0-only
//! Simplify leaves parts out of the view without a change of the assembly (#4433).

use crate::{
    host_caller::kept_path,
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use std::path::Path;

fn faces(ws: &mut Workspace<MemoryDocumentFiles>) -> usize {
    ws.active_display_snapshot().unwrap().unwrap().faces.len()
}

#[test]
fn a_veiled_part_is_not_in_the_view_and_the_assembly_does_not_change() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    let first = place(&host, part, "Block:1", IDENTITY);
    let _ = place(&host, part, "Block:2", at_x(4.0));
    let assembly = ws.active_document_id().unwrap();
    assert_eq!(faces(&mut ws), 2);
    assert!(ws.veil_components(assembly, [vec![first]].into()));
    assert_eq!(faces(&mut ws), 1);
    let around = ws.envelope_around(assembly, &[&[first], &[first + 1]], "orthogonalBox");
    let (sizes, volume, lines) = around.unwrap();
    assert!((sizes[0] - 6.0).abs() < 1e-6, "{sizes:?}");
    assert!((sizes.iter().product::<f64>() - volume).abs() < 1e-6 && lines.len() == 12);
    let evaluated = ws.evaluate_assembly(assembly).unwrap();
    assert!(evaluated.occurrences().iter().all(|it| !it.hidden));
    assert!(ws.veil_components(assembly, Default::default()));
    assert_eq!(faces(&mut ws), 2);
}

#[test]
fn a_component_has_the_file_of_its_part() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    let first = place(&host, part, "Block:1", IDENTITY);
    let assembly = ws.active_document_id().unwrap();
    assert_eq!(ws.component_file(assembly, &[first]), None);
    let file = kept_path("/work/Block.opd");
    let (file, part) = (Path::new(&file), DocumentId::new(part).unwrap());
    ws.save_document_as(part, file, "test", &mut guids).unwrap();
    let found = ws.component_file(assembly, &[first]);
    assert_eq!(found.as_deref(), Some(file));
    assert_eq!(ws.component_file(assembly, &[first + 1]), None);
}
