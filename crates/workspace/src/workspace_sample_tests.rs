// SPDX-License-Identifier: GPL-2.0-only
//! Out-of-line unit tests for `Workspace` sample prism & parameter row helpers.

use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use std::path::Path;

struct SampleTestGuids(u64);
impl GuidSource for SampleTestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        format!("54455354-5341-4000-8000-{:012x}", self.0)
            .parse()
            .map_err(|e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            })
    }
}

#[test]
fn sample_and_empty_part_bytes_open_edit_and_evaluate_cleanly() {
    let empty = Workspace::empty_part_bytes("Part1", "0.1.0-test").unwrap();
    let sample = Workspace::sample_prism_bytes("SampleBlock", "0.1.0-test").unwrap();
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let p1 = Path::new("/test/empty.opd");
    let p2 = Path::new("/test/sample.opd");
    ws.files_mut().insert(p1, empty).unwrap();
    ws.files_mut().insert(p2, sample).unwrap();
    let mut guids = SampleTestGuids(0);
    let _ = ws.open_document(p1, "0.1.0-test", &mut guids).unwrap();
    let id = ws.open_document(p2, "0.1.0-test", &mut guids).unwrap();
    let snap = ws.active_display_snapshot().unwrap().unwrap();
    assert_eq!(snap.document_id, id);
    assert!(!snap.faces.is_empty());
    assert_eq!(snap.browser_features.len(), 1);
    assert_eq!(ws.active_parameter_rows().len(), 3);
    ws.set_active_part_parameter("depth", "5 cm").unwrap();
    assert_eq!(
        ws.active_parameter_rows()
            .iter()
            .find(|r| r.name == "depth")
            .unwrap()
            .expression,
        "5 cm"
    );
}
