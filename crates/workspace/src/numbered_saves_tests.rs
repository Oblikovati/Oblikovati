// SPDX-License-Identifier: GPL-2.0-only
use super::next_version_name;
use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_foundation::{DocumentKind, SystemGuidSource};
use std::path::Path;

const VERSION: &str = "0.171.0";

#[test]
fn the_last_group_of_digits_becomes_one_larger() {
    let cases = [
        ("hood_v01", "hood_v02"),
        ("hood_v9", "hood_v10"),
        ("hood_v099", "hood_v100"),
        ("r2_hood_7b", "r2_hood_8b"),
        ("hood", "hood_001"),
        ("höhe3", "höhe4"),
        ("99999999999999999999999", "100000000000000000000000"),
    ];
    for (name, next) in cases {
        assert_eq!(next_version_name(name), next, "{name}");
    }
}

#[test]
fn the_next_free_version_is_written_and_the_document_stays_on_its_file() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let guids = &mut SystemGuidSource;
    let id = ws
        .create_document(DocumentKind::Part, "Hood", VERSION, guids)
        .unwrap();
    let first = Path::new("/work/hood_v01.opd");
    ws.save_document_as(id, first, VERSION, guids).unwrap();
    let before = ws.files_mut().get(first).unwrap();
    ws.files_mut()
        .insert("/work/hood_v02.opd", b"taken".to_vec())
        .unwrap();
    let written = ws.save_next_version(id, VERSION, guids).unwrap();
    assert!(written.ends_with("hood_v03.opd"), "{written:?}");
    assert!(ws.files_mut().contains(&written));
    assert_eq!(ws.files_mut().get(first).unwrap(), before);
    let path = ws.documents()[&id].path().unwrap();
    assert!(path.ends_with("hood_v01.opd"), "{path:?}");
}

#[test]
fn an_unsaved_document_has_no_next_version() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let guids = &mut SystemGuidSource;
    let id = ws
        .create_document(DocumentKind::Part, "Hood", VERSION, guids)
        .unwrap();
    let refusal = ws.save_next_version(id, VERSION, guids).unwrap_err();
    assert!(refusal.to_string().contains("no path"), "{refusal}");
}
