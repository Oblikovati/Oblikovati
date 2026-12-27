// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use oblikovati_workspace::Workspace;
use std::path::Path;

pub(super) fn execute<F: DocumentFiles>(
    command: &str,
    args: &[OsString],
    files: F,
    source: &mut dyn GuidSource,
    output: &mut dyn Write,
) -> Result<(), String> {
    check_operand_count(command, args)?;
    let ver = BuildIdentity::parse(BUILD_MANIFEST)?.version;
    let mut ws = Workspace::new(files);
    let doc = open_source_document(&mut ws, command, &args[0], &ver, source)?;
    if command == "save-as" {
        return save_as(&mut ws, doc, &args[1], &ver, source, output);
    }
    report_open(&ws, doc, &args[0], output)
}

fn check_operand_count(command: &str, args: &[OsString]) -> Result<(), String> {
    let required = if command == "open" { 1 } else { 2 };
    if args.len() != required {
        return Err(format!(
            "{command}: expected {required} path operand(s), got {args:?}"
        ));
    }
    Ok(())
}

fn open_source_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    command: &str,
    arg: &OsString,
    ver: &str,
    source: &mut dyn GuidSource,
) -> Result<DocumentId, String> {
    let src = Path::new(arg);
    ws.open_document(src, ver, source)
        .map_err(|e| format!("{command}: open {src:?}: {e}"))
}

fn report_open<F: DocumentFiles>(
    workspace: &Workspace<F>,
    document: DocumentId,
    requested: &OsString,
    output: &mut dyn Write,
) -> Result<(), String> {
    let doc = workspace
        .document(document)
        .ok_or_else(|| "open: document not found".to_owned())?;
    write_line(
        output,
        &format!(
            "opened {} {:?} from {}",
            kind_name(doc.kind()),
            doc.display_name(),
            Path::new(requested).display()
        ),
    )
}

fn save_as<F: DocumentFiles>(
    workspace: &mut Workspace<F>,
    document: DocumentId,
    target: &OsString,
    version: &str,
    source: &mut dyn GuidSource,
    output: &mut dyn Write,
) -> Result<(), String> {
    let doc = workspace
        .document(document)
        .ok_or_else(|| "save-as: document not found".to_owned())?;
    let destination = paths::with_extension(target, paths::kind_extension(doc.kind().to_wire())?);
    let warnings = workspace
        .save_document_as(document, &destination, version, source)
        .map_err(|error| format!("save-as: {error}"))?;
    for warning in warnings {
        write_line(output, &format!("Save warning: {}", warning.detail))?;
    }
    report_saved(workspace, document, &destination, output)
}

fn report_saved<F: DocumentFiles>(
    workspace: &Workspace<F>,
    document: DocumentId,
    destination: &Path,
    output: &mut dyn Write,
) -> Result<(), String> {
    let name = workspace
        .document(document)
        .ok_or_else(|| "save-as: document not found".to_owned())?
        .display_name();
    write_line(
        output,
        &format!("saved {:?} as {}", name, destination.display()),
    )
}

fn kind_name(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Part => "part",
        DocumentKind::Assembly => "assembly",
        DocumentKind::Drawing => "drawing",
        DocumentKind::Presentation => "presentation",
    }
}
