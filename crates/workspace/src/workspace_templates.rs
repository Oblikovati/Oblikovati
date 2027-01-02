// SPDX-License-Identifier: GPL-2.0-only
//! The template files of the active project, and new documents from them (#4439).

use crate::{
    derived_sources::attach_derived_sources,
    session::{DocumentSession, OpenDocument, PresentationDocument},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_io::{
        codec_err, encode_domain_package, placeholder_identity, reject_legacy_unported_features,
    },
    workspace_state::{new_session, wrap_new},
};
use oblikovati_api::types::{
    ASSEMBLY_FILE_EXTENSION, DRAWING_FILE_EXTENSION, PART_FILE_EXTENSION,
    PRESENTATION_FILE_EXTENSION, SUB_TYPE_SHEET_METAL_PART,
};
use oblikovati_assembly::AssemblyCodec;
use oblikovati_assets::DocumentAssets;
use oblikovati_drawing::{DrawingCodec, DrawingRecipe};
use oblikovati_foundation::{
    Dimension, Document, DocumentId, DocumentKind, FileIdentity, GuidSource,
};
use oblikovati_parameters::ParameterCodec;
use oblikovati_part::{PartCodec, PartDocument};
use oblikovati_storage::{
    DocumentFiles, DocumentPackageCodec, RawDocumentPackage, files_in_folder,
};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

const FOLDERS: [(TemplateFolder, &str); 3] = [
    (TemplateFolder::Root, ""),
    (TemplateFolder::Metric, "Metric"),
    (TemplateFolder::English, "English"),
];

/// The folder of a template, which can be different from the units in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateFolder {
    Root,
    Metric,
    English,
}

/// The material that a new part gets from its template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateMaterial {
    Unassigned,
    Assigned {
        id: String,
        name: String,
    },
    /// The template names a material that no library has.
    Unresolved {
        id: String,
    },
}

/// What the New window shows of one template file.
#[derive(Clone, Debug, PartialEq)]
pub struct TemplateFile {
    pub path: PathBuf,
    pub title: String,
    pub folder: TemplateFolder,
    pub kind: DocumentKind,
    pub sheet_metal: bool,
    pub length_unit: &'static str,
    /// The size of the file in bytes.
    pub size: u64,
    /// Only a part has a material.
    pub material: Option<TemplateMaterial>,
    /// Only a drawing has sheets.
    pub drawing: Option<DrawingRecipe>,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Read the templates of the active project. The second list has the files and folders that
    /// cannot be read, with the cause.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.project_templates(), (vec![], vec![]));
    /// ```
    pub fn project_templates(&mut self) -> (Vec<TemplateFile>, Vec<String>) {
        let roots = self.state.project.template_paths().to_vec();
        let (mut templates, mut issues) = (Vec::new(), Vec::new());
        for (root, target) in roots.iter().flat_map(|r| FOLDERS.map(|at| (r, at))) {
            self.collect_folder_templates(root, target, &mut templates, &mut issues);
        }
        (templates, issues)
    }

    fn collect_folder_templates(
        &mut self,
        root: &Path,
        (folder, name): (TemplateFolder, &str),
        templates: &mut Vec<TemplateFile>,
        issues: &mut Vec<String>,
    ) {
        let Some(files) = list_template_folder(root, name, issues) else {
            return;
        };
        for path in files.iter().filter(|path| file_kind(path).is_some()) {
            match self.read_template(path, folder) {
                Ok(template) => templates.push(template),
                Err(cause) => issues.push(format!("Template {}: {cause}", path.display())),
            }
        }
    }

    fn read_template(
        &mut self,
        path: &Path,
        folder: TemplateFolder,
    ) -> Result<TemplateFile, WorkspaceError> {
        let (path, bytes) = self.read_canonical(path)?;
        let package = template_package(&path, &bytes)?;
        let document = decode_new_document(DocumentId::MAX, &package, placeholder_identity(""), 1)?;
        let units = ParameterCodec::document_units(&package).map_err(codec_err)?;
        let length_unit = units.preferred_name(Dimension::Length);
        let sheet_metal = package.manifest().sub_type == SUB_TYPE_SHEET_METAL_PART.0;
        Ok(self.build_template_file(
            (path, folder, bytes.len() as u64),
            &document,
            sheet_metal,
            length_unit,
        ))
    }

    fn build_template_file(
        &self,
        (path, folder, size): (PathBuf, TemplateFolder, u64),
        document: &OpenDocument,
        sheet_metal: bool,
        length_unit: &'static str,
    ) -> TemplateFile {
        let title = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let material = document
            .as_part()
            .map(|p| self.template_material(p.document().assets()));
        let drawing = document.as_drawing().map(|d| d.document().recipe().clone());
        let meta = (document.kind(), sheet_metal, length_unit);
        assemble_template_file((path, title, folder, size), meta, (material, drawing))
    }

    pub(crate) fn template_material(&self, assets: &DocumentAssets) -> TemplateMaterial {
        let Some(id) = assets.assignments.part_material_id() else {
            return TemplateMaterial::Unassigned;
        };
        let known = &self.state.preferences;
        let found = assets.resolve_material(&known.project_assets, &known.builtin_assets, id);
        let id = id.to_owned();
        match found {
            Ok(material) => TemplateMaterial::Assigned {
                id,
                name: oblikovati_api::contract::Material::display_name(material),
            },
            Err(_) => TemplateMaterial::Unresolved { id },
        }
    }

    /// The material of a new part without a template file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, TemplateMaterial, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.new_part_material(), TemplateMaterial::Unassigned);
    /// ```
    pub fn new_part_material(&self) -> TemplateMaterial {
        let part = blank_document(DocumentKind::Part);
        let assets = part.assets().map(|assets| self.template_material(assets));
        assets.unwrap_or(TemplateMaterial::Unassigned)
    }

    /// The number of bytes in the file of a new document of `kind`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.new_document_size(oblikovati_foundation::DocumentKind::Part).unwrap() > 0);
    /// ```
    pub fn new_document_size(&mut self, kind: DocumentKind) -> Result<u64, WorkspaceError> {
        let document = blank_document(kind);
        let package = encode_domain_package(&document, None)?;
        let bytes = package.encode().map_err(codec_err)?;
        Ok(bytes.len() as u64)
    }

    /// Whether a file is at `path` already.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.has_file("/work/Plate.opd".as_ref()), Ok(false));
    /// ```
    pub fn has_file(&mut self, path: &Path) -> Result<bool, WorkspaceError> {
        match self.files.canonical_path(path) {
            Ok(_) => Ok(true),
            Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(false),
            Err(cause) => Err(WorkspaceError::Io(format!("{}: {cause}", path.display()))),
        }
    }

    /// Make an unsaved document with the contents of a template file.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// # let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// # let guids = &mut oblikovati_foundation::SystemGuidSource;
    /// ws.create_from_template("/work/Templates/Plate.opd".as_ref(), "Part1", "0.171.0", guids)?;
    /// # Ok::<(), oblikovati_workspace::WorkspaceError>(())
    /// ```
    pub fn create_from_template(
        &mut self,
        template: &Path,
        name: &str,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let (path, package) = self.load_named_template(template, name)?;
        let identity = FileIdentity::new(version, guids)
            .map_err(|cause| WorkspaceError::Identity(cause.to_string()))?;
        let id = self.state.allocate_document_id()?;
        let undo = self.state.preferences.options.undo_depth;
        let mut document = decode_new_document(id, &package, identity, undo)?;
        if let Some(part) = document.as_part_mut() {
            let files = &mut self.files;
            part.sync_derived_in_place(|part| attach_derived_sources(part, &path, files));
        }
        self.register_template_document(id, document);
        Ok(id)
    }

    fn load_named_template(
        &mut self,
        template: &Path,
        name: &str,
    ) -> Result<(PathBuf, RawDocumentPackage), WorkspaceError> {
        let (path, bytes) = self.read_canonical(template)?;
        let mut package = template_package(&path, &bytes)?;
        package.manifest_mut().display_name = name.to_owned();
        package.root_mut().insert("displayName".into(), name.into());
        Ok((path, package))
    }

    fn register_template_document(&mut self, id: DocumentId, document: OpenDocument) {
        let kind = document.kind();
        self.state
            .insert_opened_with_camera(id, kind, document, None);
        self.state.auto_link_references(id);
    }
}

/// The extension of the files of a document type, with its dot. Example: `.opd`.
pub(crate) fn extension_of_kind(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Part => PART_FILE_EXTENSION,
        DocumentKind::Assembly => ASSEMBLY_FILE_EXTENSION,
        DocumentKind::Drawing => DRAWING_FILE_EXTENSION,
        DocumentKind::Presentation => PRESENTATION_FILE_EXTENSION,
    }
}

fn file_kind(path: &Path) -> Option<DocumentKind> {
    let extension = path.extension()?.to_str()?;
    let kinds = [
        DocumentKind::Part,
        DocumentKind::Assembly,
        DocumentKind::Drawing,
        DocumentKind::Presentation,
    ];
    let known = |suffix: &str| extension.eq_ignore_ascii_case(suffix.trim_start_matches('.'));
    kinds
        .into_iter()
        .find(|kind| known(extension_of_kind(*kind)))
}

fn template_package(path: &Path, bytes: &[u8]) -> Result<RawDocumentPackage, WorkspaceError> {
    let mut package = RawDocumentPackage::decode(bytes).map_err(codec_err)?;
    let found = package.manifest().document_kind();
    let found = found.map_err(|cause| WorkspaceError::Domain(cause.to_string()))?;
    if Some(found) != file_kind(path) {
        return Err(WorkspaceError::Invalid(format!(
            "{}: the file contains a document of type {found:?}, which has another extension",
            path.display()
        )));
    }
    if found == DocumentKind::Part {
        keep_names(&mut package);
    }
    // The identity is that of the template; each new document has its own.
    package.root_mut().remove("identity");
    Ok(package)
}

/// The features find faces and edges by names that contain the GUID of the template. The new
/// document keeps this GUID for the names, as a saved copy does.
fn keep_names(package: &mut RawDocumentPackage) {
    if package.section(PartCodec::NAMING_GUID).is_some() {
        return;
    }
    let identity = package.section("identity");
    let guid = identity.and_then(|identity| identity.get("internalName"));
    if let Some(guid) = guid.cloned() {
        let section = PartCodec::NAMING_GUID.into();
        package.root_mut().insert(section, guid);
    }
}

pub(crate) fn decode_new_document(
    id: DocumentId,
    package: &RawDocumentPackage,
    identity: FileIdentity,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let kind = package
        .manifest()
        .document_kind()
        .map_err(|cause| WorkspaceError::Domain(cause.to_string()))?;
    reject_legacy_unported_features(kind, package)?;
    decode_document_by_kind(id, kind, package, identity, undo)
}

fn list_template_folder(root: &Path, name: &str, issues: &mut Vec<String>) -> Option<Vec<PathBuf>> {
    match files_in_folder(&root.join(name)) {
        Ok(files) => Some(files),
        Err(cause) if cause.kind() == ErrorKind::NotFound && !name.is_empty() => None,
        Err(cause) => {
            issues.push(format!("Template folder {}: {cause}", root.display()));
            None
        }
    }
}

fn assemble_template_file(
    (path, title, folder, size): (PathBuf, String, TemplateFolder, u64),
    (kind, sheet_metal, length_unit): (DocumentKind, bool, &'static str),
    (material, drawing): (
        Option<TemplateMaterial>,
        Option<oblikovati_drawing::DrawingRecipe>,
    ),
) -> TemplateFile {
    TemplateFile {
        path,
        title,
        folder,
        kind,
        sheet_metal,
        length_unit,
        size,
        material,
        drawing,
    }
}

fn decode_document_by_kind(
    id: DocumentId,
    kind: DocumentKind,
    package: &RawDocumentPackage,
    identity: FileIdentity,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    match kind {
        DocumentKind::Part => decode_new_part_session(id, package, identity, undo),
        DocumentKind::Assembly => decode_new_assembly_session(id, package, identity, undo),
        DocumentKind::Drawing => decode_new_drawing_session(id, package, identity, undo),
        DocumentKind::Presentation => Ok(OpenDocument::Presentation(wrap_new(
            PresentationDocument::from_package(id, package.clone()),
            identity,
            undo,
        ))),
    }
}

fn decode_new_assembly_session(
    id: DocumentId,
    package: &RawDocumentPackage,
    identity: FileIdentity,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let doc = AssemblyCodec::decode(id, package).map_err(codec_err)?;
    Ok(OpenDocument::Assembly(wrap_new(doc, identity, undo)))
}

fn decode_new_drawing_session(
    id: DocumentId,
    package: &RawDocumentPackage,
    identity: FileIdentity,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let doc = DrawingCodec::decode(id, package).map_err(codec_err)?;
    Ok(OpenDocument::Drawing(wrap_new(doc, identity, undo)))
}

fn decode_new_part_session(
    id: DocumentId,
    package: &RawDocumentPackage,
    identity: FileIdentity,
    undo: usize,
) -> Result<OpenDocument, WorkspaceError> {
    let part = decode_new_part(id, package, &identity)?;
    Ok(OpenDocument::Part(Box::new(DocumentSession::new(
        part, None, identity, undo, false,
    ))))
}

/// A template without a naming identity gets the one of the new document.
fn decode_new_part(
    id: DocumentId,
    package: &RawDocumentPackage,
    identity: &FileIdentity,
) -> Result<PartDocument, WorkspaceError> {
    let mut part = PartDocument::decode_package(package).map_err(codec_err)?;
    part.base_mut().set_id(id);
    if package.section(PartCodec::NAMING_GUID).is_none() {
        part.base_mut().set_guid(identity.internal_name);
    }
    let _ = part.on_parameters_changed(&[]);
    Ok(part)
}

/// A document that is only read, and that the workspace never keeps.
fn blank_document(kind: DocumentKind) -> OpenDocument {
    new_session(
        DocumentId::MAX,
        kind,
        String::new(),
        placeholder_identity(""),
        1,
    )
}
