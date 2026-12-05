// SPDX-License-Identifier: GPL-2.0-only
//! Document subcommands (`new`, `info`, `open`, `save-as`) backed directly by `Workspace`.

use crate::write_line;
use oblikovati_storage::{DocumentFiles, RawDocumentPackage};
use oblikovati_workspace::Workspace;
use serde_json::json;
use std::{ffi::OsString, io::Write, path::Path};

pub(crate) fn execute_new<F: DocumentFiles>(
    operands: &[OsString],
    files: &mut F,
    output: &mut dyn Write,
) -> Result<(), String> {
    let mut kind: Option<&str> = None;
    let mut path: Option<&Path> = None;
    for arg in operands {
        if arg == "--seed" {
            continue;
        }
        if kind.is_none() {
            kind = arg.to_str();
        } else if path.is_none() {
            path = Some(Path::new(arg));
        } else {
            return Err(format!("new: unexpected argument {arg:?}"));
        }
    }
    let kind = kind.ok_or("new: expected <type> <path>")?;
    let path = path.ok_or("new: expected <path>")?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled");
    let mut ws = Workspace::new();
    let id = match kind.to_ascii_lowercase().as_str() {
        "part" | "ipt" => ws.create_part(stem),
        "assembly" | "iam" => ws.create_assembly(stem),
        "drawing" | "idw" => ws.create_drawing(stem),
        other => return Err(format!("new: unsupported document type {other:?}")),
    }
    .map_err(|e| format!("new: {e}"))?;
    ws.save_package(id, files, path)
        .map_err(|e| format!("new: save {path:?}: {e}"))?;
    write_line(output, &format!("created {} at {}", kind, path.display()))
}

pub(crate) fn execute_info<F: DocumentFiles>(
    operands: &[OsString],
    files: &mut F,
    output: &mut dyn Write,
) -> Result<(), String> {
    let mut path: Option<&Path> = None;
    let mut as_json = false;
    for arg in operands {
        if arg == "--json" {
            as_json = true;
        } else if path.is_none() {
            path = Some(Path::new(arg));
        } else {
            return Err(format!("info: unexpected argument {arg:?}"));
        }
    }
    let path = path.ok_or("info: expected <path> [--json]")?;
    let bytes = files
        .read_bytes(path)
        .map_err(|e| format!("info: read {path:?}: {e}"))?;
    let pkg = RawDocumentPackage::decode(&bytes).map_err(|e| format!("info: decode: {e}"))?;
    let manifest = pkg.manifest();
    if as_json {
        let payload = json!({
            "path": path.display().to_string(),
            "schema_version": manifest.schema_version,
            "document_kind": manifest.document_type,
            "display_name": manifest.display_name,
            "sections": pkg.section_names(),
        });
        write_line(
            output,
            &serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?,
        )
    } else {
        write_line(
            output,
            &format!(
                "{} (kind={}, schema={}, sections={})",
                manifest.display_name,
                manifest.document_type,
                manifest.schema_version,
                pkg.section_names().len()
            ),
        )
    }
}

pub(crate) fn execute_open<F: DocumentFiles>(
    operands: &[OsString],
    files: &mut F,
    output: &mut dyn Write,
) -> Result<(), String> {
    let [path] = operands else {
        return Err("open: expected exactly one <path>".into());
    };
    let mut ws = Workspace::new();
    let id = ws
        .open_package(files, Path::new(path))
        .map_err(|e| format!("open: {e}"))?;
    let doc = ws
        .document(id)
        .ok_or_else(|| "open: opened document missing from workspace".to_owned())?;
    write_line(
        output,
        &format!("opened {} ({:?})", doc.display_name(), doc.kind()),
    )
}

pub(crate) fn execute_save_as<F: DocumentFiles>(
    operands: &[OsString],
    files: &mut F,
    output: &mut dyn Write,
) -> Result<(), String> {
    let [src, dst] = operands else {
        return Err("save-as: expected <src> <dst>".into());
    };
    let mut ws = Workspace::new();
    let id = ws
        .open_package(files, Path::new(src))
        .map_err(|e| format!("save-as: open: {e}"))?;
    ws.save_package(id, files, Path::new(dst))
        .map_err(|e| format!("save-as: save: {e}"))?;
    write_line(output, &format!("saved {}", Path::new(dst).display()))
}
