// SPDX-License-Identifier: GPL-2.0-only
//! The document of a component that is created in its assembly, and its place there (#4433).

use super::{
    DesktopRuntime, assembly_panels_helpers::geometry_ref, component_creation::FileComponent,
    shell_actions::documents::new_document_names,
};
use oblikovati_api::{
    types::{BOM_NORMAL, Matrix, SUB_TYPE_SHEET_METAL_PART},
    wire::*,
};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::{GuiComponentTemplate, GuiTemplateKind};
use oblikovati_workspace::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

/// The plane of a component on which its first sketch is.
const COMPONENT_PLANE: &str = "XY Plane";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The path of the new file. A file that is there already is not replaced.
    pub(super) fn new_component_file(
        &mut self,
        name: &str,
        template: &GuiComponentTemplate,
        folder: &str,
    ) -> Result<Option<PathBuf>, String> {
        let folder = folder.trim();
        if folder.is_empty() {
            return Ok(None);
        }
        let file = component_file_path(folder, name, template.kind);
        if self.workspace.has_file(&file).map_err(|c| c.to_string())? {
            return Err(format!(
                "{}: expected a new file name, but this file exists",
                file.display()
            ));
        }
        Ok(Some(file))
    }

    /// Two open documents with one name are the same component for the assembly.
    pub(super) fn require_no_document(&self, name: &str) -> Result<(), String> {
        let mut open = self.workspace.documents().values();
        match open.any(|document| document.display_name().eq_ignore_ascii_case(name)) {
            true => Err(format!(
                "New Component Name {name:?}: expected a name that no open document has"
            )),
            false => Ok(()),
        }
    }

    /// A refusal leaves no loose document and no change in the assembly.
    pub(super) fn create_component_on(
        &mut self,
        component: &FileComponent,
        item: &str,
        plane: [[f64; 3]; 2],
    ) -> Result<(), String> {
        let assembly = self
            .workspace
            .active_document_id()
            .ok_or("Create In-Place: expected an open assembly, got none")?;
        let made = self.new_component_document(component);
        self.workspace
            .set_active_document(assembly)
            .map_err(|c| c.to_string())?;
        let placed = self.save_and_place_component(made?, component, item, plane)?;
        self.edit_component(&[placed])
    }

    fn save_and_place_component(
        &mut self,
        made: DocumentId,
        component: &FileComponent,
        item: &str,
        plane: [[f64; 3]; 2],
    ) -> Result<u64, String> {
        let placed = self
            .save_component(made, component)
            .and_then(|()| self.place_as_one_step(made, component, item, plane));
        if placed.is_err() {
            self.workspace
                .close_document(made, true)
                .map_err(|c| c.to_string())?;
        }
        placed
    }

    fn new_component_document(&mut self, component: &FileComponent) -> Result<DocumentId, String> {
        let FileComponent { name, template, .. } = component;
        if let Some(path) = &template.path {
            let made =
                self.workspace
                    .create_from_template(path, name, &self.version, &mut self.guids);
            return made.map_err(|cause| format!("template {:?}: {cause}", template.title));
        }
        let sheet_metal = template.kind == GuiTemplateKind::SheetMetal;
        let sub_type = sheet_metal.then(|| SUB_TYPE_SHEET_METAL_PART.0.to_string());
        let args = CreateDocumentArgs {
            type_: new_document_names(template.kind).0.into(),
            name: name.clone(),
            sub_type: sub_type.unwrap_or_default(),
        };
        let made: DocumentInfo = self.assembly_reply(METHOD_DOCUMENTS_CREATE, &args)?;
        DocumentId::new(made.id).map_err(|cause| cause.to_string())
    }

    fn save_component(
        &mut self,
        document: DocumentId,
        component: &FileComponent,
    ) -> Result<(), String> {
        let Some(file) = &component.file else {
            return Ok(());
        };
        let saved = self
            .workspace
            .save_document_as(document, file, &self.version, &mut self.guids);
        saved
            .map(drop)
            .map_err(|cause| format!("{}: {cause}", file.display()))
    }

    /// The component, its structure, and its relationship are one undo step.
    fn place_as_one_step(
        &mut self,
        document: DocumentId,
        component: &FileComponent,
        item: &str,
        plane: [[f64; 3]; 2],
    ) -> Result<u64, String> {
        self.as_one_step(&format!("Create {}", component.name), |runtime| {
            runtime.place_on_plane(document, component, item, plane)
        })
    }

    /// Keep the changes of `work` as one undo step; a failure takes all of them back.
    pub(super) fn as_one_step<T>(
        &mut self,
        label: &str,
        work: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let label = TransactionBeginArgs {
            label: label.into(),
        };
        let _ = self.call_assembly_wire(METHOD_TRANSACTION_BEGIN, &label)?;
        let done = work(self);
        let close = match done {
            Ok(_) => METHOD_TRANSACTION_END,
            Err(_) => METHOD_TRANSACTION_ABORT,
        };
        let closed = self.call_assembly_wire(close, &serde_json::json!({}));
        done.and_then(|value| closed.map(|_| value))
    }

    fn place_on_plane(
        &mut self,
        document: DocumentId,
        component: &FileComponent,
        item: &str,
        plane: [[f64; 3]; 2],
    ) -> Result<u64, String> {
        let args = PlaceOccurrenceArgs {
            document: document.raw(),
            name: format!("{}:1", component.name),
            transform: placement_on(plane),
        };
        let placed: OccurrenceResult = self.assembly_reply(METHOD_ASSEMBLY_PLACE, &args)?;
        let occurrence = placed.occurrence.id;
        self.apply_placed_component_options(occurrence, component, item)?;
        Ok(occurrence)
    }

    fn apply_placed_component_options(
        &mut self,
        occurrence: u64,
        component: &FileComponent,
        item: &str,
    ) -> Result<(), String> {
        if component.structure != BOM_NORMAL {
            let args = SetBOMStructureArgs {
                occurrence,
                structure: component.structure.clone(),
            };
            let _ = self.call_assembly_wire(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, &args)?;
        }
        if component.constrain_to_plane {
            self.keep_on_plane(occurrence, item)?;
        }
        Ok(())
    }

    /// The component follows the selected plane when that plane moves.
    fn keep_on_plane(&mut self, occurrence: u64, item: &str) -> Result<(), String> {
        let component = ConstraintGeomRef {
            occurrence,
            entity: COMPONENT_PLANE.into(),
        };
        let args = AddFlushArgs {
            a: geometry_ref(item)?,
            b: component,
            offset: 0.0,
        };
        self.call_assembly_wire(METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, &args)
            .map(drop)
    }

    pub(super) fn assembly_reply<T: DeserializeOwned>(
        &mut self,
        method: &str,
        args: &impl Serialize,
    ) -> Result<T, String> {
        let reply = self.call_assembly_wire(method, args)?;
        serde_json::from_slice(&reply).map_err(|cause| format!("{method} reply: {cause}"))
    }
}

fn component_file_path(folder: &str, name: &str, kind: GuiTemplateKind) -> PathBuf {
    let ext = match kind {
        GuiTemplateKind::Assembly => "oad",
        _ => "opd",
    };
    Path::new(folder).join(format!("{name}.{ext}"))
}

/// The XY plane of the component is on the plane, and its X axis is as near as possible to the X
/// axis of the assembly, or to the Y axis when X is the normal.
pub(super) fn placement_on([origin, normal]: [[f64; 3]; 2]) -> Matrix {
    let along = if normal[0].abs() <= normal[1].abs().max(normal[2].abs()) {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let height = Vec3::dot(along, normal);
    let flat: [f64; 3] = std::array::from_fn(|i| along[i] - height * normal[i]);
    let length = Vec3::dot(flat, flat).sqrt();
    let x = flat.map(|value| value / length);
    let y = Vec3::cross(normal, x);
    let mut cells = [0.0; 16];
    for row in 0..3 {
        cells[4 * row..4 * row + 4].copy_from_slice(&[x[row], y[row], normal[row], origin[row]]);
    }
    cells[15] = 1.0;
    Matrix { cells }
}
