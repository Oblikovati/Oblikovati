// SPDX-License-Identifier: GPL-2.0-only
//! The picture that a saved file keeps for file managers and for the Open dialog (#4308).

use crate::seq_guids::SeqGuids;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::{MemoryDocumentFiles, SavedPicture, extract_preview_picture_reader};
use oblikovati_workspace::Workspace;
use std::path::Path;

const VERSION: &str = "0.171.0";
const SAVED: &str = "/parts/picture.opd";

/// One open document with the source of its file identities.
struct Bench {
    ws: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
    id: DocumentId,
}

fn saved_picture(bench: &mut Bench) -> Option<SavedPicture> {
    let path = Path::new(SAVED);
    let saved = bench
        .ws
        .save_document_as(bench.id, path, VERSION, &mut bench.guids);
    saved.expect("save the document");
    let bytes = bench.ws.files().get(path).expect("the saved file");
    extract_preview_picture_reader(bytes.as_slice()).expect("a readable picture section")
}

fn bench(kind: DocumentKind) -> Bench {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let made = ws.create_document(kind, "Picture", VERSION, &mut guids);
    let id = made.expect("a new document");
    Bench { ws, guids, id }
}

fn picture(extent: [u32; 2]) -> ([u32; 2], Vec<[u8; 3]>) {
    let pixels = extent[0] * extent[1];
    let rgb = (0..pixels).map(|pixel| [(pixel % 251) as u8, 7, 9]);
    (extent, rgb.collect())
}

#[test]
fn a_save_writes_the_kept_picture_for_each_document_kind() {
    for kind in [
        DocumentKind::Part,
        DocumentKind::Assembly,
        DocumentKind::Drawing,
        DocumentKind::Presentation,
    ] {
        let mut bench = bench(kind);
        let (extent, rgb) = picture([256, 144]);
        bench
            .ws
            .keep_document_picture(bench.id, Some((extent, rgb.clone())))
            .unwrap();
        let saved = saved_picture(&mut bench);
        assert_eq!(saved, Some(SavedPicture { extent, rgb }), "{kind:?}");
        bench.ws.close_document(bench.id, true).unwrap();
        let path = Path::new(SAVED);
        let opened = bench.ws.open_document(path, VERSION, &mut bench.guids);
        bench.id = opened.unwrap_or_else(|cause| panic!("open {kind:?}: {cause}"));
        // A save without a new picture keeps the picture of the file.
        assert_eq!(saved_picture(&mut bench), saved, "{kind:?}");
    }
}

#[test]
fn a_save_without_a_picture_removes_the_picture_of_the_file() {
    let mut bench = bench(DocumentKind::Part);
    bench
        .ws
        .keep_document_picture(bench.id, Some(picture([4, 2])))
        .unwrap();
    assert!(saved_picture(&mut bench).is_some());
    bench.ws.keep_document_picture(bench.id, None).unwrap();
    assert_eq!(saved_picture(&mut bench), None);
}

#[test]
fn a_document_that_is_not_open_keeps_no_picture() {
    let mut bench = bench(DocumentKind::Part);
    let unknown = DocumentId::new(99).unwrap();
    let refused = bench.ws.keep_document_picture(unknown, None).unwrap_err();
    assert!(refused.to_string().contains("99"), "{refused}");
}
