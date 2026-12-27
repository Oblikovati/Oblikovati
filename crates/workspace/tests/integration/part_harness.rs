// SPDX-License-Identifier: GPL-2.0-only
//! One millimetre part on the live `WorkspaceHost` for end-to-end feature tests.

use crate::seq_guids::SeqGuids;
use oblikovati_api::{client::Client, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

pub(crate) struct TestPart {
    pub(crate) workspace: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
}

/// A new part document that uses millimetres.
pub(crate) fn part_mm() -> TestPart {
    part_over(MemoryDocumentFiles::default())
}

/// A new part of a workspace that has one file.
pub(crate) fn part_beside_file(path: &std::path::Path, bytes: Vec<u8>) -> TestPart {
    let mut files = MemoryDocumentFiles::default();
    files.insert(path, bytes).unwrap();
    part_over(files)
}

fn part_over(files: MemoryDocumentFiles) -> TestPart {
    let mut part = TestPart {
        workspace: Workspace::new(files),
        guids: SeqGuids::default(),
    };
    let document = json!({"type": "part", "name": "Part1"});
    crate::host_caller::call(&part.host(), METHOD_DOCUMENTS_CREATE, document);
    part
}

impl TestPart {
    pub(crate) fn host(&mut self) -> WorkspaceHost<'_, MemoryDocumentFiles> {
        WorkspaceHost::new(&mut self.workspace, &mut self.guids, "test")
    }

    pub(crate) fn client(&mut self) -> Client<WorkspaceHost<'_, MemoryDocumentFiles>> {
        Client::new(self.host())
    }

    pub(crate) fn document(&self) -> DocumentId {
        self.workspace.active_document_id().expect("active part")
    }

    pub(crate) fn body_count(&mut self) -> usize {
        let document = self.document();
        let part = self.workspace.evaluate_part(document).expect("evaluate");
        part.body_count()
    }

    /// Exact volume and centroid of each body, in the order of the body list.
    pub(crate) fn body_properties(&mut self) -> Vec<MassPropertiesResult> {
        let count = self.body_count();
        let client = self.client();
        let read = |index: usize| {
            let args = BodyPhysicalPropertiesArgs {
                body_index: i64::try_from(index).unwrap(),
                ..Default::default()
            };
            let properties = client.body().physical_properties(&args);
            properties.expect("body.physicalProperties")
        };
        (0..count).map(read).collect()
    }

    pub(crate) fn body_volumes_mm3(&mut self) -> Vec<f64> {
        let properties = self.body_properties();
        properties.iter().map(|body| body.volume_mm3).collect()
    }

    /// Volume and centroid of the only body, in centimetres.
    pub(crate) fn single_body_cm(&mut self) -> (f64, [f64; 3]) {
        let bodies = self.body_properties();
        assert_eq!(bodies.len(), 1, "expected 1 solid body");
        let body = &bodies[0];
        let centroid = [body.centroid_x_mm, body.centroid_y_mm, body.centroid_z_mm];
        (body.volume_mm3 / 1000.0, centroid.map(|mm| mm / 10.0))
    }
}
