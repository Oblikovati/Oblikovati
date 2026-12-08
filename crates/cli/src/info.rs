// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_storage::{PackageFileReader, RawDocumentPackage};
use std::path::Path;

pub(super) fn inspect(
    arguments: &[OsString],
    reader: &mut dyn PackageFileReader,
    output: &mut dyn Write,
) -> Result<(), String> {
    let (path, json) = info_arguments(arguments)?;
    let bytes = reader
        .read(path)
        .map_err(|error| format!("info: read {path:?}: {error}"))?;
    let package = RawDocumentPackage::decode(&bytes).map_err(|error| format!("info: {error}"))?;
    write_line(output, &format_manifest(package.manifest(), json))
}

fn format_manifest(manifest: &oblikovati_storage::PackageManifest, json: bool) -> String {
    let kind = manifest.type_name();
    if json {
        return serde_json::json!({
            "schemaVersion": manifest.schema_version,
            "type": kind,
            "name": manifest.display_name,
        })
        .to_string();
    }
    format!(
        "schema version: {}\ntype: {kind}\nname: {}",
        manifest.schema_version, manifest.display_name
    )
}

fn info_arguments(arguments: &[OsString]) -> Result<(&Path, bool), String> {
    let mut path = None;
    let mut json = false;
    for arg in arguments {
        parse_info_arg(arg, arguments, &mut path, &mut json)?;
    }
    path.map(|p| (p, json))
        .ok_or_else(|| format!("info: expected <path>, got {arguments:?}"))
}

fn parse_info_arg<'a>(
    arg: &'a OsString,
    all: &[OsString],
    path: &mut Option<&'a Path>,
    json: &mut bool,
) -> Result<(), String> {
    match arg.to_str() {
        Some("--json" | "-json" | "--json=true" | "-json=true") => *json = true,
        Some("--json=false" | "-json=false") => *json = false,
        Some(v) if v.starts_with('-') => {
            return Err(format!(
                "info: flag {v:?}: expected --json or one package path"
            ));
        }
        _ if path.is_none() => *path = Some(Path::new(arg)),
        _ => return Err(format!("info: expected one package path, got {all:?}")),
    }
    Ok(())
}
