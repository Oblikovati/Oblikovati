// SPDX-License-Identifier: GPL-2.0-only
//! Atomic document load, save, identity stamping, and drawing-view persistence helpers.

use crate::{
    session::{DocumentSession, OpenDocument, PresentationDocument},
    types::CameraState,
    workspace::WorkspaceError,
    workspace_camera::{extract_opened_camera, kind_persists_camera, to_saved_camera},
};
use oblikovati_api::types::{NewFileMetadata, ProjectionTypeEnum};
use oblikovati_assembly::AssemblyCodec;
use oblikovati_drawing::{DrawingCodec, SavedDrawingViews};
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, FileIdentity, FileIdentityRecord, GuidSource, RecipeDigest,
};
use oblikovati_part::{PartCodec, PartDocument};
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
    let session = build_open_session(id, kind, (bytes, &pkg), path, version, guids, undo_depth)?;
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

fn build_open_session(
    id: DocumentId,
    kind: DocumentKind,
    (bytes, pkg): (&[u8], &RawDocumentPackage),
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
    let mut doc = decode_part_bytes(bytes, pkg)?;
    let id = restore_identity(pkg, version, guids)?;
    prepare_opened_part(&mut doc, document, pkg, &id);
    let session = DocumentSession::new(doc, Some(path), id, undo, true);
    Ok(OpenDocument::Part(Box::new(session)))
}

fn decode_part_bytes(
    bytes: &[u8],
    pkg: &RawDocumentPackage,
) -> Result<PartDocument, WorkspaceError> {
    if oblikovati_storage::is_ole_compound_file(bytes) {
        PartCodec::load_opd(bytes)
    } else {
        PartDocument::decode_package(pkg)
    }
    .map_err(codec_err)
}

fn prepare_opened_part(
    doc: &mut PartDocument,
    document: DocumentId,
    pkg: &RawDocumentPackage,
    id: &FileIdentity,
) {
    // The codec gives each part the same identifier; the workspace keeps this one under `document`.
    doc.base_mut().set_id(document);
    if pkg.section(PartCodec::NAMING_GUID).is_none() {
        doc.base_mut().set_guid(id.internal_name);
    }
    let _ = doc.on_parameters_changed(&[]);
    doc.base_mut().mark_clean();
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
    let mut doc = PresentationDocument::from_package(id, pkg.clone());
    restore_presentation_metadata(&mut doc, pkg)?;
    let identity = restore_identity(pkg, version, guids)?;
    let session = DocumentSession::new(doc, Some(path), identity, undo, true);
    Ok(OpenDocument::Presentation(Box::new(session)))
}

fn restore_presentation_metadata(
    doc: &mut PresentationDocument,
    pkg: &RawDocumentPackage,
) -> Result<(), WorkspaceError> {
    let meta = doc.base_mut().metadata_mut();
    meta.properties = oblikovati_storage::read_document_properties(pkg).map_err(codec_err)?;
    meta.attributes = pkg.read_document_attributes().map_err(codec_err)?;
    meta.named_views = pkg.read_named_views().map_err(codec_err)?;
    doc.base_mut().mark_clean();
    Ok(())
}

/// Encode `doc` into a stamped [`RawDocumentPackage`], returning the next [`FileIdentity`] and bytes.
pub(crate) struct SaveEncodeContext<'a> {
    pub(crate) display_name_override: Option<&'a str>,
    /// The bytes are for a new file beside the open document, with these changes.
    pub(crate) copy: Option<&'a NewFileMetadata>,
    pub(crate) version: &'a str,
    pub(crate) guids: &'a mut dyn GuidSource,
    pub(crate) views: Option<&'a SavedDrawingViews>,
    pub(crate) camera: (&'a CameraState, ProjectionTypeEnum),
    /// `None` keeps the picture of the file, `Some(None)` removes it.
    pub(crate) picture: Option<&'a Option<SavedPicture>>,
}

pub(crate) fn encode_for_save(
    doc: &OpenDocument,
    ctx: SaveEncodeContext<'_>,
) -> Result<(FileIdentity, Vec<u8>), WorkspaceError> {
    let mut pkg = encode_domain_package(doc, ctx.views)?;
    apply_display_name(&mut pkg, doc, ctx.display_name_override);
    pkg = apply_saved_camera(pkg, doc.kind(), ctx.camera)?;
    if let Some(copy) = ctx.copy {
        apply_sub_type(&mut pkg, &copy.sub_type);
    }
    let next = prepare_save_identity(
        doc.identity(),
        &pkg,
        ctx.copy.is_some(),
        ctx.version,
        ctx.guids,
    )?;
    stamp_saved_package(&mut pkg, doc, &next, ctx.picture)?;
    Ok((next, pkg.encode().map_err(codec_err)?))
}

fn stamp_saved_package(
    pkg: &mut RawDocumentPackage,
    doc: &OpenDocument,
    next: &FileIdentity,
    picture: Option<&Option<SavedPicture>>,
) -> Result<(), WorkspaceError> {
    stamp_identity(pkg, next)?;
    stamp_naming_guid(pkg, doc, next);
    apply_picture(pkg, picture);
    Ok(())
}

fn prepare_save_identity(
    identity: &FileIdentity,
    pkg: &RawDocumentPackage,
    is_copy: bool,
    version: &str,
    guids: &mut dyn GuidSource,
) -> Result<FileIdentity, WorkspaceError> {
    let digest = Some(recipe_digest(pkg)?);
    if is_copy {
        identity.prepare_copy_for_recipe(digest, version, guids)
    } else {
        identity.prepare_save(digest, version, guids)
    }
    .map_err(id_err)
}

fn apply_saved_camera(
    pkg: RawDocumentPackage,
    kind: DocumentKind,
    camera: (&CameraState, ProjectionTypeEnum),
) -> Result<RawDocumentPackage, WorkspaceError> {
    if kind_persists_camera(kind)
        && let Some(saved) = to_saved_camera(camera.0, camera.1)
    {
        let pkg = pkg.with_saved_camera(Some(&saved)).map_err(codec_err)?;
        return pkg.with_view_optics(&camera.0.optics).map_err(codec_err);
    }
    Ok(pkg)
}

/// `views` holds the curves of a drawing for its file.
pub(crate) fn encode_domain_package(
    doc: &OpenDocument,
    views: Option<&SavedDrawingViews>,
) -> Result<RawDocumentPackage, WorkspaceError> {
    Ok(match doc {
        OpenDocument::Part(s) => s.document().encode_package().map_err(codec_err)?,
        OpenDocument::Assembly(s) => AssemblyCodec::encode(s.document()).map_err(codec_err)?,
        OpenDocument::Drawing(s) => DrawingCodec::encode(s.document(), views).map_err(codec_err)?,
        OpenDocument::Presentation(s) => encode_presentation_pkg(s)?,
    })
}

fn encode_presentation_pkg(
    s: &DocumentSession<PresentationDocument>,
) -> Result<RawDocumentPackage, WorkspaceError> {
    let mut pkg = s
        .document()
        .preserved_package()
        .cloned()
        .unwrap_or_else(|| RawDocumentPackage::empty(DocumentKind::Presentation, s.display_name()));
    let meta = s.document().base().metadata();
    oblikovati_storage::write_document_properties(pkg.root_mut(), &meta.properties)
        .map_err(codec_err)?;
    pkg.write_document_attributes(&meta.attributes)
        .map_err(codec_err)?;
    pkg.write_named_views(&meta.named_views)
        .map_err(codec_err)?;
    Ok(pkg)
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
