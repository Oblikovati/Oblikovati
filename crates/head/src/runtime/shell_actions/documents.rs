// SPDX-License-Identifier: GPL-2.0-only
//! New documents, windows, history, and the command bar.

use super::{WireRequest, is_gui_only, unavailable};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::SUB_TYPE_SHEET_METAL_PART,
    wire::{
        ActivateDocumentArgs, CloseDocumentArgs, CreateDocumentArgs, METHOD_DOCUMENTS_CREATE,
        METHOD_DOCUMENTS_SET_UNITS, SetDocumentUnitsArgs,
    },
};
use oblikovati_gui::{
    GuiCommandBarAction, GuiDocumentTemplate, GuiShellAction, GuiTemplateKind, GuiTemplateUnits,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn run_file_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        match action {
            GuiShellAction::NewPart => self.create_from_template(&metric_part()),
            GuiShellAction::CreateDocument(template) => self.create_from_template(template),
            GuiShellAction::Undo => self.start_command("Edit.Undo"),
            GuiShellAction::Redo => self.start_command("Edit.Redo"),
            GuiShellAction::ActivateWindow(id) => {
                let request = ActivateDocumentArgs { id: *id };
                self.handle_shell_action(&GuiShellAction::ActivateDocument(request));
                Ok(())
            }
            GuiShellAction::CloseDocumentWindow(id) => {
                let request = CloseDocumentArgs {
                    id: *id,
                    ..Default::default()
                };
                self.handle_shell_action(&GuiShellAction::CloseDocument(request));
                Ok(())
            }
            GuiShellAction::CommandBar(action) => self.run_command_bar(action),
            other if is_gui_only(other) => Ok(()),
            other => Err(unavailable(other)),
        }
    }

    fn create_from_template(&mut self, template: &GuiDocumentTemplate) -> Result<(), String> {
        let (type_, prefix) = document_kind(template.kind);
        let sheet_metal = template.kind == GuiTemplateKind::SheetMetal;
        let args = CreateDocumentArgs {
            type_: type_.into(),
            name: self.unused_name(prefix),
            sub_type: if sheet_metal {
                SUB_TYPE_SHEET_METAL_PART.0.to_string()
            } else {
                String::new()
            },
        };
        self.run_request(&WireRequest::new(METHOD_DOCUMENTS_CREATE, &args)?)?;
        if template.units == GuiTemplateUnits::Inch {
            let units = SetDocumentUnitsArgs {
                length_unit: Some(Box::new("in".into())),
                ..Default::default()
            };
            self.run_request(&WireRequest::new(METHOD_DOCUMENTS_SET_UNITS, &units)?)?;
        }
        self.status_message = format!("Created {}", args.name);
        if type_ == "part" {
            return self.open_startup_sketch();
        }
        Ok(())
    }

    /// `Part1`, or the next number that no open document uses.
    fn unused_name(&self, prefix: &str) -> String {
        let open = self.workspace.documents();
        (1_u32..)
            .map(|number| format!("{prefix}{number}"))
            .find(|name| open.values().all(|doc| doc.display_name() != name))
            .unwrap_or_else(|| prefix.to_owned())
    }

    fn run_command_bar(&mut self, action: &GuiCommandBarAction) -> Result<(), String> {
        match action {
            GuiCommandBarAction::Submit(line) => self.start_command(line),
            GuiCommandBarAction::SelectOption(option) => self.start_command(option),
            GuiCommandBarAction::Cancel => self.start_command("Tool.Cancel"),
            other => Err(unavailable(other)),
        }
    }
}

fn metric_part() -> GuiDocumentTemplate {
    GuiDocumentTemplate {
        kind: GuiTemplateKind::Part,
        units: GuiTemplateUnits::Metric,
    }
}

fn document_kind(kind: GuiTemplateKind) -> (&'static str, &'static str) {
    match kind {
        GuiTemplateKind::Part | GuiTemplateKind::SheetMetal => ("part", "Part"),
        GuiTemplateKind::Assembly => ("assembly", "Assembly"),
        GuiTemplateKind::Drawing => ("drawing", "Drawing"),
        GuiTemplateKind::Presentation => ("presentation", "Presentation"),
    }
}
