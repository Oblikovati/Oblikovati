// SPDX-License-Identifier: GPL-2.0-only
//! Create In Place: a new part in the open assembly, and the edit of it there (#4438).

use super::{
    DesktopRuntime,
    assembly_panels_helpers::{identity_matrix, spec_choice, spec_text, spec_toggle},
};
use oblikovati_api::{
    types::{BOM_NORMAL, BOMStructure},
    wire::*,
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};

const PART: &str = "part";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_panel_in_place(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let name = spec_text(spec, "component_name").trim().to_owned();
        if name.is_empty() {
            return Err("In-Place Edit: non-empty component_name required, got \"\"".into());
        }
        let bom = spec_choice(spec, "bom_structure", &BOM_NORMAL.0).to_ascii_lowercase();
        if spec_toggle(spec, "virtual_component", false) {
            return self.create_virtual_component(name, bom);
        }
        let placed = self.create_part_in_assembly(&name, BOMStructure(bom.into()))?;
        self.edit_component(&[placed])?;
        Ok(format!("Created {name} in place"))
    }

    fn create_virtual_component(&mut self, name: String, bom: String) -> Result<String, String> {
        let message = format!("Created virtual component {name}");
        let args = AddVirtualArgs {
            part_number: name.clone(),
            name,
            structure: bom,
            transform: identity_matrix(),
        };
        let _ = self.call_assembly_wire(METHOD_ASSEMBLY_ADD_VIRTUAL, &args)?;
        Ok(message)
    }

    /// A refusal leaves no loose document. Gives the identity of the placed component.
    fn create_part_in_assembly(&mut self, name: &str, bom: BOMStructure) -> Result<u64, String> {
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or("Create In Place: expected an open assembly, got none")?;
        let args = CreateDocumentArgs {
            type_: PART.into(),
            name: name.into(),
            ..Default::default()
        };
        let part: DocumentInfo = self.assembly_reply(METHOD_DOCUMENTS_CREATE, &args)?;
        let placed = self.place_new_part(assembly, &part, bom);
        if placed.is_err() {
            let part = DocumentId::new(part.id).map_err(|cause| cause.to_string())?;
            let closed = self.workspace.close_document(part, true);
            closed.map_err(|cause| cause.to_string())?;
        }
        placed
    }

    /// The new component and its structure in the bill of materials are one undo step.
    fn place_new_part(
        &mut self,
        assembly: DocumentId,
        part: &DocumentInfo,
        bom: BOMStructure,
    ) -> Result<u64, String> {
        let shown = self.workspace.set_active_document(assembly);
        shown.map_err(|cause| cause.to_string())?;
        let label = TransactionBeginArgs {
            label: format!("Create {}", part.name),
        };
        let _ = self.call_assembly_wire(METHOD_TRANSACTION_BEGIN, &label)?;
        let placed = self.place_with_structure(part, bom);
        let close = match placed {
            Ok(_) => METHOD_TRANSACTION_END,
            Err(_) => METHOD_TRANSACTION_ABORT,
        };
        let closed = self.call_assembly_wire(close, &serde_json::json!({}));
        placed.and_then(|id| closed.map(|_| id))
    }

    fn place_with_structure(
        &mut self,
        part: &DocumentInfo,
        structure: BOMStructure,
    ) -> Result<u64, String> {
        let args = PlaceOccurrenceArgs {
            document: part.id,
            name: format!("{}:1", part.name),
            transform: identity_matrix(),
        };
        let placed: OccurrenceResult = self.assembly_reply(METHOD_ASSEMBLY_PLACE, &args)?;
        let occurrence = placed.occurrence.id;
        if structure != BOM_NORMAL {
            let args = SetBOMStructureArgs {
                occurrence,
                structure,
            };
            let _ = self.call_assembly_wire(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, &args)?;
        }
        Ok(occurrence)
    }

    fn assembly_reply<T: DeserializeOwned>(
        &mut self,
        method: &str,
        args: &impl Serialize,
    ) -> Result<T, String> {
        let reply = self.call_assembly_wire(method, args)?;
        serde_json::from_slice(&reply).map_err(|cause| format!("{method} reply: {cause}"))
    }
}
