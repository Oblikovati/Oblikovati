// SPDX-License-Identifier: GPL-2.0-only
//! New documents, windows, history, and the command bar.

use super::{WireRequest, is_gui_only, unavailable};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::SUB_TYPE_SHEET_METAL_PART,
    wire::{
        CreateDocumentArgs, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_SET_UNITS,
        SetDocumentUnitsArgs,
    },
};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiDocumentTemplate, GuiInspectedFile, GuiPreviewImage, GuiShellAction, GuiTemplateKind,
    GuiTemplateUnits,
};
use oblikovati_workspace::DocumentFiles;
use std::{path::Path, sync::Arc};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn run_file_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        match action {
            GuiShellAction::NewPart => self.create_from_template(&metric_part()),
            GuiShellAction::CreateDocument(template) => self.create_from_template(template),
            GuiShellAction::Undo => self.start_command("Edit.Undo"),
            GuiShellAction::Redo => self.start_command("Edit.Redo"),
            GuiShellAction::OpenDeferredDrawing(path) => self.open_deferred_drawing(path),
            GuiShellAction::NewDocumentWindow => self.open_document_window(),
            GuiShellAction::ActivateWindow(id) => self.activate_document_window(*id),
            GuiShellAction::CloseDocumentWindow(id) => self.close_document_window(*id),
            _ => self.run_template_action(action),
        }
    }

    fn run_template_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        match action {
            GuiShellAction::CreateProjectTemplate(template) => {
                self.create_from_project_template(template)
            }
            GuiShellAction::ChooseLayoutComponent(template) => {
                self.ask_layout_component(template);
                Ok(())
            }
            GuiShellAction::LayoutComponent(answer) => self.answer_layout_component(*answer),
            GuiShellAction::ReadProjectTemplates => {
                self.read_template_catalog();
                Ok(())
            }
            _ => self.run_workspace_file_action(action),
        }
    }

    fn run_workspace_file_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        match action {
            GuiShellAction::DrawingSheet(action) => self.run_sheet_action(action),
            GuiShellAction::Recent(action) => self.change_recent_files(action),
            GuiShellAction::InspectFile(path) => {
                self.inspect_file(path);
                Ok(())
            }
            GuiShellAction::KeepDocumentPicture { document, picture } => {
                self.keep_document_picture(*document, picture.as_ref())
            }
            GuiShellAction::OpenTeamWebInBrowser(address) => self.frame.opener.open(address),
            GuiShellAction::OpenDocumentFolder(id) => self.open_document_folder(*id),
            other if is_gui_only(other) => Ok(()),
            other => Err(unavailable(other)),
        }
    }

    /// The next save writes the picture; without one, the saved file has no picture.
    fn keep_document_picture(
        &mut self,
        document: u64,
        picture: Option<&GuiPreviewImage>,
    ) -> Result<(), String> {
        let id = DocumentId::new(document).map_err(|cause| cause.to_string())?;
        let picture = picture.map(|image| (image.extent, image.rgb.as_ref().clone()));
        let kept = self.workspace.keep_document_picture(id, picture);
        kept.map_err(|cause| cause.to_string())
    }

    /// The Open dialog shows the picture; the other facts of a file need an open document.
    fn inspect_file(&mut self, path: &str) {
        let picture = self.workspace.closed_file_picture(Path::new(path));
        let picture = picture.map(|(extent, rgb)| GuiPreviewImage {
            extent,
            rgb: Arc::new(rgb),
        });
        self.frame.inspected_file = Some(GuiInspectedFile {
            path: path.to_owned(),
            picture,
            ..GuiInspectedFile::default()
        });
    }

    pub(super) fn open_document_folder(&self, id: u64) -> Result<(), String> {
        let documents = self.workspace.documents();
        let document = documents.iter().find(|(known, _)| known.raw() == id);
        let file = document.and_then(|(_, document)| document.path());
        let folder = file.and_then(Path::parent);
        let folder = folder.ok_or_else(|| {
            format!("document {id}: expected a document that is saved in a folder")
        })?;
        self.frame.opener.open(&folder.to_string_lossy())
    }

    fn create_from_template(&mut self, template: &GuiDocumentTemplate) -> Result<(), String> {
        let (type_, prefix) = new_document_names(template.kind);
        let args = self.create_document_args(type_, prefix, template.kind);
        self.run_request(&WireRequest::new(METHOD_DOCUMENTS_CREATE, &args)?)?;
        self.note_used_name(prefix, &args.name);
        if template.units == GuiTemplateUnits::Inch {
            self.set_document_inch_units()?;
        }
        self.status_message = format!("Created {}", args.name);
        if type_ == "part" {
            return self.open_startup_sketch();
        }
        Ok(())
    }

    fn create_document_args(
        &self,
        type_: &str,
        prefix: &str,
        kind: GuiTemplateKind,
    ) -> CreateDocumentArgs {
        let sub_type = if kind == GuiTemplateKind::SheetMetal {
            SUB_TYPE_SHEET_METAL_PART.0.to_string()
        } else {
            String::new()
        };
        CreateDocumentArgs {
            type_: type_.into(),
            name: self.unused_name(prefix),
            sub_type,
        }
    }

    fn set_document_inch_units(&mut self) -> Result<(), String> {
        let units = SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        };
        self.run_request(&WireRequest::new(METHOD_DOCUMENTS_SET_UNITS, &units)?)
    }

    /// A name stays used after its document closes, thus two parts of one session never have the
    /// same name (new-sketch-09).
    pub(in crate::runtime) fn note_used_name(&mut self, prefix: &'static str, name: &str) {
        let number = name.strip_prefix(prefix).and_then(|it| it.parse().ok());
        if let Some(number) = number {
            self.frame.used_name_numbers.insert(prefix, number);
        }
    }

    /// `Part1`, or the next number that no document of this session uses.
    pub(in crate::runtime) fn unused_name(&self, prefix: &str) -> String {
        let open = self.workspace.documents();
        let used = self.frame.used_name_numbers.get(prefix).copied();
        (used.unwrap_or_default() + 1..)
            .map(|number| format!("{prefix}{number}"))
            .find(|name| open.values().all(|doc| doc.display_name() != name))
            .unwrap_or_else(|| prefix.to_owned())
    }
}

fn metric_part() -> GuiDocumentTemplate {
    GuiDocumentTemplate {
        kind: GuiTemplateKind::Part,
        units: GuiTemplateUnits::Metric,
    }
}

/// The API type and the first part of the name of a new document: `("part", "Part")`.
pub(in crate::runtime) fn new_document_names(
    kind: GuiTemplateKind,
) -> (&'static str, &'static str) {
    match kind {
        GuiTemplateKind::Part | GuiTemplateKind::SheetMetal => ("part", "Part"),
        GuiTemplateKind::Assembly => ("assembly", "Assembly"),
        GuiTemplateKind::Drawing => ("drawing", "Drawing"),
        GuiTemplateKind::Presentation => ("presentation", "Presentation"),
    }
}
