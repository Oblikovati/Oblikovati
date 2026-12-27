// SPDX-License-Identifier: GPL-2.0-only
//! The requests that bring a file into the part: `documents.import`, `import.pdf`, and
//! `pointClouds.attach`. The bytes come from the files of the workspace, as for each other
//! document; the disk of the machine can be another place than that (#4432).

use super::{decode_wire_arguments, part_body, pdf_import, point_clouds};
use crate::workspace::Workspace;
use oblikovati_api::{Error, wire::*};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENTS_IMPORT,
    METHOD_IMPORT_PDF,
    METHOD_POINT_CLOUDS_ATTACH,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    METHODS
        .contains(&method)
        .then(|| import(ws, method, request))
}

fn import<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_DOCUMENTS_IMPORT => {
            let args: ImportRequest = decode_wire_arguments(method, request)?;
            let file = read(ws, method, &args.path)?;
            part_body::import_file(&mut ws.state, request, file)
        }
        METHOD_IMPORT_PDF => {
            let args: ImportPDFArgs = decode_wire_arguments(method, request)?;
            let file = read(ws, method, &args.path)?;
            pdf_import::import_pdf(&mut ws.state, &args, &file)
        }
        _ => {
            let args: AttachPointCloudArgs = decode_wire_arguments(method, request)?;
            let file = read(ws, method, &args.full_file_name)?;
            point_clouds::attach(&mut ws.state, &args, file)
        }
    }
}

fn read<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    path: &str,
) -> Result<Vec<u8>, Error> {
    let path = path.trim();
    let bytes = ws.files.read(Path::new(path));
    bytes.map_err(|cause| {
        Error(format!(
            "{method} {path:?}: expected an existing file: {cause}"
        ))
    })
}
