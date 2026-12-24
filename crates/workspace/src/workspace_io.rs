// SPDX-License-Identifier: GPL-2.0-only
//! Atomic document load, save, identity stamping, and drawing-view persistence helpers.

use crate::{
    derived_sources::attach_derived_sources,
    session::{DocumentSession, OpenDocument, PresentationDocument, SaveWarning},
    types::CameraState,
    workspace::WorkspaceError,
    workspace_camera::{extract_opened_camera, kind_persists_camera, to_saved_camera},
};
use oblikovati_api::types::{NewFileMetadata, ProjectionTypeEnum};
use oblikovati_assembly::AssemblyCodec;
use oblikovati_drawing::{
    DrawingCodec, DrawingDocument, DrawingProjectionService, SavedDrawingView, SavedDrawingViews,
};
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, FileIdentity, FileIdentityRecord, GuidSource, RecipeDigest,
};
use oblikovati_part::{EvaluatedPart, PartCodec, PartDocument, PartEvaluationService};
use oblikovati_storage::{
    DocumentFiles, DocumentPackageCodec, RawDocumentPackage, SavedPicture, encode_preview_section,
    replace_file,
};
use serde_yaml_ng::Value;
use std::path::{Path, PathBuf};

const PREVIEW_PICTURE: &str = "previewPicture";

/// Decode a raw package into a typed [`OpenDocument`], restoring its [`FileIdentity`] and saved camera.
pub(crate) fn decode_document(
    id: DocumentId,
    bytes: &[u8],
    path: PathBuf,
    version: &str,
    guids: &mut dyn GuidSource,
    undo_depth: usize,
) -> Result<(OpenDocument, Option<(CameraState, ProjectionTypeEnum)>), WorkspaceError> {
    let pkg = decode_raw_or_ipt(bytes)?;
    let kind = pkg.manifest().document_kind().map_err(|_| {
        WorkspaceError::Invalid(format!(
            "document type {}: expected Part (1), Assembly (2), Drawing (3), or Presentation (4)",
            pkg.manifest().document_type
        ))
    })?;
    reject_legacy_unported_features(kind, &pkg)?;
    let session = build_open_session(id, kind, bytes, &pkg, path, version, guids, undo_depth)?;
    let camera = extract_opened_camera(&pkg, &session);
    Ok((session, camera))
}

pub(crate) fn reject_legacy_unported_features(
    kind: DocumentKind,
    pkg: &RawDocumentPackage,
) -> Result<(), WorkspaceError> {
    if kind != DocumentKind::Part {
        return Ok(());
    }
    let Some(model) = pkg.root().get("model").and_then(Value::as_mapping) else {
        return Ok(());
    };
    let legacy = model
        .get("features")
        .is_some_and(|v| !v.is_null() && !v.as_sequence().is_some_and(Vec::is_empty));
    let planes = model.get("workPlanes").is_some_and(|v| !v.is_null());
    if legacy && !planes {
        let msg = "legacy feature import required before Rust work-plane restore";
        return Err(WorkspaceError::Codec(msg.into()));
    }
    Ok(())
}

fn decode_raw_or_ipt(bytes: &[u8]) -> Result<RawDocumentPackage, WorkspaceError> {
    if oblikovati_storage::is_ole_compound_file(bytes) {
        let part = PartCodec::load_opd(bytes).map_err(codec_err)?;
        return part.encode_package().map_err(codec_err);
    }
    RawDocumentPackage::decode(bytes).map_err(codec_err)
}

#[allow(clippy::too_many_arguments)]
fn build_open_session(
    id: DocumentId,
    kind: DocumentKind,
    bytes: &[u8],
    pkg: &RawDocumentPackage,
    path: PathBuf,
    version: &str,
    guids: &mut dyn GuidSource,
    undo_depth: usize,
) -> Result<OpenDocument, WorkspaceError> {
    match kind {
        DocumentKind::Part => open_part(id, bytes, pkg, path, version, guids, undo_depth),
        DocumentKind::Assembly => open_assembly(id, pkg, path, version, guids, undo_depth),
        DocumentKind::Drawing => open_drawing(id, pkg, path, version, guids, undo_depth),
        DocumentKind::Presentation => open_presentation(id, pkg, path, version, guids, undo_depth),
    }
}

fn open_part(
    document: DocumentId,
    bytes: &[u8],
    pkg: &RawDocumentPackage,
    path: PathBuf,
    version: &str,
    guids: &mut dyn GuidSource,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let is_inventor_part = oblikovati_storage::is_ole_compound_file(bytes);
    let doc = if is_inventor_part {
        PartCodec::load_opd(bytes)
    } else {
        PartDocument::decode_package(pkg)
    };
    let mut doc = doc.map_err(codec_err)?;
    let id = restore_identity(pkg, version, guids)?;
    // The codec gives each part the same identifier; the workspace keeps this one under `document`.
    doc.base_mut().set_id(document);
    if pkg.section(PartCodec::NAMING_GUID).is_none() {
        doc.base_mut().set_guid(id.internal_name);
    }
    let _ = doc.on_parameters_changed(&[]);
    doc.base_mut().mark_clean();
    Ok(OpenDocument::Part(Box::new(DocumentSession::new(
        doc,
        Some(path),
        id,
        undo,
        true,
    ))))
}

fn open_assembly(
    id: DocumentId,
    pkg: &RawDocumentPackage,
    path: PathBuf,
    version: &str,
    guids: &mut dyn GuidSource,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let doc = AssemblyCodec::decode(id, pkg).map_err(codec_err)?;
    let identity = restore_identity(pkg, version, guids)?;
    Ok(OpenDocument::Assembly(Box::new(DocumentSession::new(
        doc,
        Some(path),
        identity,
        undo,
        true,
    ))))
}

fn open_drawing(
    id: DocumentId,
    pkg: &RawDocumentPackage,
    path: PathBuf,
    version: &str,
    guids: &mut dyn GuidSource,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let doc = DrawingCodec::decode(id, pkg).map_err(codec_err)?;
    let identity = restore_identity(pkg, version, guids)?;
    Ok(OpenDocument::Drawing(Box::new(DocumentSession::new(
        doc,
        Some(path),
        identity,
        undo,
        true,
    ))))
}

fn open_presentation(
    id: DocumentId,
    pkg: &RawDocumentPackage,
    path: PathBuf,
    version: &str,
    guids: &mut dyn GuidSource,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let doc = PresentationDocument::from_package(id, pkg.clone());
    let identity = restore_identity(pkg, version, guids)?;
    Ok(OpenDocument::Presentation(Box::new(DocumentSession::new(
        doc,
        Some(path),
        identity,
        undo,
        true,
    ))))
}

/// Encode `doc` into a stamped [`RawDocumentPackage`], returning the next [`FileIdentity`] and bytes.
pub(crate) struct SaveEncodeContext<'a, F: DocumentFiles> {
    pub(crate) destination: &'a Path,
    pub(crate) display_name_override: Option<&'a str>,
    /// The bytes are for a new file beside the open document, with these changes.
    pub(crate) copy: Option<&'a NewFileMetadata>,
    pub(crate) version: &'a str,
    pub(crate) guids: &'a mut dyn GuidSource,
    pub(crate) files: &'a mut F,
    pub(crate) cached_part: Option<&'a EvaluatedPart>,
    pub(crate) camera: (&'a CameraState, ProjectionTypeEnum),
    /// `None` keeps the picture of the file, `Some(None)` removes it.
    pub(crate) picture: Option<&'a Option<SavedPicture>>,
}

pub(crate) fn encode_for_save<F: DocumentFiles>(
    doc: &OpenDocument,
    ctx: SaveEncodeContext<'_, F>,
) -> Result<(FileIdentity, Vec<u8>, Vec<SaveWarning>), WorkspaceError> {
    let (mut pkg, warnings) =
        encode_domain_package(doc, ctx.destination, ctx.files, ctx.cached_part)?;
    apply_display_name(&mut pkg, doc, ctx.display_name_override);
    if kind_persists_camera(doc.kind())
        && let Some(saved) = to_saved_camera(ctx.camera.0, ctx.camera.1)
    {
        pkg = pkg.with_saved_camera(Some(&saved)).map_err(codec_err)?;
    }
    if let Some(copy) = ctx.copy {
        apply_sub_type(&mut pkg, &copy.sub_type);
    }
    let digest = Some(recipe_digest(&pkg)?);
    let identity = doc.identity();
    let next = match ctx.copy {
        Some(_) => identity.prepare_copy_for_recipe(digest, ctx.version, ctx.guids),
        None => identity.prepare_save(digest, ctx.version, ctx.guids),
    };
    let next = next.map_err(id_err)?;
    stamp_identity(&mut pkg, &next)?;
    stamp_naming_guid(&mut pkg, doc, &next);
    apply_picture(&mut pkg, ctx.picture);
    Ok((next, pkg.encode().map_err(codec_err)?, warnings))
}

pub(crate) fn encode_domain_package<F: DocumentFiles>(
    doc: &OpenDocument,
    destination: &Path,
    files: &mut F,
    cached_part: Option<&EvaluatedPart>,
) -> Result<(RawDocumentPackage, Vec<SaveWarning>), WorkspaceError> {
    let pkg = match doc {
        OpenDocument::Part(s) => s.document().encode_package().map_err(codec_err)?,
        OpenDocument::Assembly(s) => AssemblyCodec::encode(s.document()).map_err(codec_err)?,
        OpenDocument::Drawing(s) => encode_drawing_pkg(s, destination, files, cached_part)?,
        OpenDocument::Presentation(s) => encode_presentation_pkg(s),
    };
    Ok((pkg, Vec::new()))
}

fn encode_drawing_pkg<F: DocumentFiles>(
    s: &DocumentSession<DrawingDocument>,
    destination: &Path,
    files: &mut F,
    cached_part: Option<&EvaluatedPart>,
) -> Result<RawDocumentPackage, WorkspaceError> {
    let views = capture_drawing_views(s.document(), s.path(), destination, files, cached_part)?;
    DrawingCodec::encode(s.document(), views.as_ref()).map_err(codec_err)
}

fn encode_presentation_pkg(s: &DocumentSession<PresentationDocument>) -> RawDocumentPackage {
    s.document()
        .preserved_package()
        .cloned()
        .unwrap_or_else(|| RawDocumentPackage::empty(DocumentKind::Presentation, s.display_name()))
}

fn capture_drawing_views<F: DocumentFiles>(
    drawing: &DrawingDocument,
    source_path: Option<&Path>,
    destination: &Path,
    files: &mut F,
    cached_part: Option<&EvaluatedPart>,
) -> Result<Option<SavedDrawingViews>, WorkspaceError> {
    let model_ref = drawing.model_reference().trim();
    if model_ref.is_empty() {
        return Ok(None);
    }
    let evaluated = resolve_drawing_part(model_ref, source_path, destination, files, cached_part)?;
    let views = project_all_sheets(drawing, &evaluated)?;
    Ok(Some(SavedDrawingViews {
        version: SavedDrawingViews::VERSION,
        drawing_recipe: drawing.recipe().clone(),
        views,
    }))
}

fn resolve_drawing_part<F: DocumentFiles>(
    model_ref: &str,
    source_path: Option<&Path>,
    destination: &Path,
    files: &mut F,
    cached_part: Option<&EvaluatedPart>,
) -> Result<EvaluatedPart, WorkspaceError> {
    if let Some(part) = cached_part {
        return Ok(part.clone());
    }
    let ref_path = resolve_referenced_model_path(model_ref, source_path, destination);
    let bytes = files
        .read(&ref_path)
        .map_err(|e| WorkspaceError::Io(format!("referenced model {model_ref:?}: {e}")))?;
    let mut part = PartCodec::load_opd(&bytes).map_err(codec_err)?;
    attach_derived_sources(&mut part, &ref_path, files);
    let mut svc = PartEvaluationService::new();
    svc.evaluate(&mut part)
        .map_err(|e| WorkspaceError::Domain(e.to_string()))
}

pub(crate) fn resolve_referenced_model_path(
    model_ref: &str,
    source_path: Option<&Path>,
    destination: &Path,
) -> PathBuf {
    let raw = Path::new(model_ref);
    if raw.is_absolute() {
        return raw.to_path_buf();
    }
    source_path
        .and_then(Path::parent)
        .or_else(|| destination.parent())
        .map_or_else(|| raw.to_path_buf(), |dir| dir.join(raw))
}

fn project_all_sheets(
    drawing: &DrawingDocument,
    part: &EvaluatedPart,
) -> Result<Vec<SavedDrawingView>, WorkspaceError> {
    let mut saved = Vec::new();
    for sheet in drawing.sheets() {
        for view in &sheet.views {
            let projected =
                DrawingProjectionService::project_part_on_sheet(&sheet.views, view, part)
                    .map_err(|e| WorkspaceError::Domain(e.to_string()))?;
            saved.push(SavedDrawingView {
                sheet: sheet.name.clone(),
                view: view.name.clone(),
                lines: projected.lines,
            });
        }
    }
    Ok(saved)
}

/// Atomically persist encoded package bytes to `destination`.
pub(crate) fn commit_bytes<F: DocumentFiles>(
    files: &mut F,
    destination: &Path,
    bytes: &[u8],
) -> Result<PathBuf, WorkspaceError> {
    let resolved = files
        .save_path(destination)
        .map_err(|e| WorkspaceError::Io(e.to_string()))?;
    replace_file(&resolved, bytes, files).map_err(|e| WorkspaceError::Io(e.to_string()))?;
    Ok(resolved)
}

fn apply_display_name(
    pkg: &mut RawDocumentPackage,
    doc: &OpenDocument,
    name_override: Option<&str>,
) {
    let name = name_override.unwrap_or_else(|| doc.display_name());
    pkg.manifest_mut().display_name = name.to_owned();
    if name.is_empty() {
        pkg.root_mut().remove("displayName");
    } else {
        pkg.root_mut().insert("displayName".into(), name.into());
    }
}

fn restore_identity(
    pkg: &RawDocumentPackage,
    version: &str,
    guids: &mut dyn GuidSource,
) -> Result<FileIdentity, WorkspaceError> {
    let Some(section) = pkg.section("identity") else {
        return FileIdentity::new(version, guids).map_err(id_err);
    };
    let record: FileIdentityRecord = serde_yaml_ng::from_value(section.clone())
        .map_err(|e| WorkspaceError::Identity(format!("identity record: {e}")))?;
    let base = if !record.internal_name.is_empty() {
        placeholder_identity(version)
    } else {
        FileIdentity::new(version, guids).map_err(id_err)?
    };
    record.restore(&base).map_err(id_err)
}

pub(crate) fn placeholder_identity(version: &str) -> FileIdentity {
    FileIdentity {
        internal_name: "00000000-0000-4000-8000-000000000000"
            .parse()
            .expect("static placeholder guid"),
        revision_id: None,
        database_revision_id: None,
        save_counter: 0,
        version_created: version.to_owned(),
        version_saved: String::new(),
        model_digest: None,
    }
}

/// The picture is a view of the document, so it changes no identity.
fn apply_picture(pkg: &mut RawDocumentPackage, picture: Option<&Option<SavedPicture>>) {
    match picture {
        None => {}
        Some(None) => drop(pkg.root_mut().remove(PREVIEW_PICTURE)),
        Some(Some(picture)) => {
            let section = encode_preview_section(picture);
            pkg.root_mut().insert(PREVIEW_PICTURE.into(), section);
        }
    }
}

fn apply_sub_type(pkg: &mut RawDocumentPackage, sub_type: &str) {
    if sub_type.is_empty() {
        return;
    }
    pkg.manifest_mut().sub_type = sub_type.to_owned();
    pkg.root_mut().insert("subType".into(), sub_type.into());
}

/// The recipe of a copy names faces and edges with the GUID of its source, thus the file keeps it.
fn stamp_naming_guid(pkg: &mut RawDocumentPackage, doc: &OpenDocument, identity: &FileIdentity) {
    let part = doc.as_part().map(|session| session.document().guid());
    let names = part.filter(|guid| *guid != identity.internal_name);
    if let Some(guid) = names {
        let section = PartCodec::NAMING_GUID.into();
        pkg.root_mut().insert(section, guid.to_string().into());
    }
}

fn stamp_identity(
    pkg: &mut RawDocumentPackage,
    identity: &FileIdentity,
) -> Result<(), WorkspaceError> {
    let record = FileIdentityRecord::from(identity);
    let value = serde_yaml_ng::to_value(&record)
        .map_err(|e| WorkspaceError::Identity(format!("serialize identity: {e}")))?;
    pkg.root_mut().insert("identity".into(), value);
    Ok(())
}

fn recipe_digest(pkg: &RawDocumentPackage) -> Result<RecipeDigest, WorkspaceError> {
    let mut normalized = pkg.clone();
    normalized.root_mut().remove("identity");
    normalized.root_mut().remove(PartCodec::NAMING_GUID);
    normalized.root_mut().remove("displayName");
    normalized.root_mut().remove("displaySettings");
    normalized.root_mut().remove(PREVIEW_PICTURE);
    let canonical = normalized.without_caches().map_err(codec_err)?.0;
    let encoded =
        serde_yaml_ng::to_string(&Value::Mapping(canonical.root().clone())).map_err(codec_err)?;
    Ok(RecipeDigest::of_recipe(encoded.as_bytes()))
}

pub(crate) fn codec_err(e: impl std::fmt::Display) -> WorkspaceError {
    WorkspaceError::Codec(e.to_string())
}

fn id_err(e: impl std::fmt::Display) -> WorkspaceError {
    WorkspaceError::Identity(e.to_string())
}
