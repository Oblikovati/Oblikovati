// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::*;
use oblikovati_foundation::{DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use oblikovati_workspace::Workspace;
use std::path::PathBuf;
mod arguments;

struct CreationRequest {
    kind: DocumentType,
    kind_name: &'static str,
    path: PathBuf,
    name: String,
    seed: bool,
}

pub(super) fn execute<F: DocumentFiles>(
    args: &[OsString],
    files: F,
    source: &mut dyn GuidSource,
    output: &mut dyn Write,
) -> Result<(), String> {
    let req = arguments::parse(args)?;
    if req.seed {
        write_line(output, "note: --seed applies only to parts; ignored")?;
    }
    let version = BuildIdentity::parse(BUILD_MANIFEST)?.version;
    save_document(&req, files, source, &version)?;
    let msg = format!(
        "created {} {:?} at {}",
        req.kind_name,
        req.name,
        req.path.display()
    );
    write_line(output, &msg)
}

fn save_document<F: DocumentFiles>(
    request: &CreationRequest,
    files: F,
    source: &mut dyn GuidSource,
    version: &str,
) -> Result<(), String> {
    let kind = DocumentKind::from_wire(request.kind).map_err(|e| format!("new: {e}"))?;
    let mut workspace = Workspace::new(files);
    let id = workspace
        .create_document(kind, &request.name, version, source)
        .map_err(|error| format!("new: {error}"))?;
    workspace
        .save_document_as(id, &request.path, version, source)
        .map(|_| ())
        .map_err(|error| format!("new: save {:?}: {error}", request.path))
}
