// SPDX-License-Identifier: GPL-2.0-only
//! STEP export in a process whose first file transfer was an import (#4461). The kernel keeps its
//! preparation for the process, thus this test has a process of its own.
#![allow(unused_crate_dependencies)]

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// A block of 2 x 2 x 2 cm, exported by this application.
const BLOCK: &[u8] = include_bytes!("fixtures/block.step");

struct Guids(u8);

impl GuidSource for Guids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(DocumentGuid::from_bytes([self.0; 16]))
    }
}

fn call(host: &dyn Caller, method: &str, arguments: Value) -> Value {
    let reply = host.call(method, &serde_json::to_vec(&arguments).unwrap());
    serde_json::from_slice(&reply.unwrap_or_else(|cause| panic!("{method}: {cause}"))).unwrap()
}

#[test]
fn a_step_file_can_be_exported_after_an_import() {
    let mut files = MemoryDocumentFiles::default();
    files.insert("block.step", BLOCK.to_vec()).unwrap();
    let mut workspace = Workspace::new(files);
    let mut guids = Guids(0);
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Part"}),
    );
    for (path, method) in [
        ("block.step", METHOD_DOCUMENTS_IMPORT),
        ("copy.step", METHOD_DOCUMENTS_EXPORT),
        ("copy.step", METHOD_DOCUMENTS_IMPORT),
    ] {
        call(&host, method, json!({"path": path, "format": "step"}));
    }
    // The part has the two blocks of 8 cm³ from the two imports.
    let density = json!({"densityGCm3": 1.0});
    let mass = call(&host, METHOD_ANALYSIS_MASS_PROPERTIES, density);
    assert!(
        (mass["massG"].as_f64().unwrap() - 16.0).abs() < 1e-6,
        "{mass}"
    );
}
