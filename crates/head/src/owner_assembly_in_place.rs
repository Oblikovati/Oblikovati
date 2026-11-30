// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner orchestration for Assembly Create In-Place Component, virtual occurrences,
//! occurrence BOM structure overrides, Occurrence Properties, and in-place editing / Return.
use super::*;
use oblikovati_api::types::{Matrix, NewFileMetadata, SUB_TYPE_SHEET_METAL_PART};
use oblikovati_gui::{
    GuiAssemblyInPlaceAction, GuiAssemblyInPlaceState, GuiInPlaceEditState, GuiOccurrencePath,
    GuiOccurrencePropertiesSnapshot,
};
use oblikovati_model::assembly::{
    AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
};
use oblikovati_model::assembly_in_place::{
    BomStructure, InPlaceComponentKind, SELECT_BASE_PLANE_PROMPT, build_virtual_occurrence,
    next_occurrence_name, occurrence_bom_display, validate_component_name,
};
use std::path::PathBuf;

#[derive(Clone, Debug)]
struct PendingFileBacked {
    assembly: u64,
    name: String,
    template_path: String,
    template_kind: InPlaceComponentKind,
    location: String,
    default_bom: String,
    constrain_to_plane: bool,
}

#[derive(Default)]
pub(in crate::owner) struct AssemblyInPlaceOwnerState {
    pending: Option<PendingFileBacked>,
    editing: Option<(u64, GuiInPlaceEditState)>,
    expanded_occurrences: Vec<(u64, String)>,
    properties_target: Option<(u64, GuiOccurrencePath)>,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_assembly_in_place_state(
        &self,
        doc: u64,
    ) -> Option<GuiAssemblyInPlaceState> {
        let state = &self.create_features.assembly_in_place;
        let picking_base_plane = state.pending.as_ref().is_some_and(|p| p.assembly == doc);
        let editing_occurrence = state
            .editing
            .as_ref()
            .filter(|(owner, _)| *owner == doc)
            .map(|(_, edit)| edit.clone());
        let expanded_occurrences: Vec<String> = state
            .expanded_occurrences
            .iter()
            .filter(|(owner, _)| *owner == doc)
            .map(|(_, name)| name.clone())
            .collect();
        let occurrence_properties = state
            .properties_target
            .as_ref()
            .filter(|(owner, _)| *owner == doc)
            .and_then(|(_, path)| self.build_occurrence_properties_snapshot(doc, path));
        if !picking_base_plane
            && editing_occurrence.is_none()
            && expanded_occurrences.is_empty()
            && occurrence_properties.is_none()
        {
            return None;
        }
        Some(GuiAssemblyInPlaceState {
            picking_base_plane,
            editing_occurrence,
            expanded_occurrences,
            occurrence_properties,
        })
    }

    pub(crate) fn assembly_in_place_command(
        &mut self,
        action: GuiAssemblyInPlaceAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyInPlaceAction::Open => Ok(false),
            GuiAssemblyInPlaceAction::CreateVirtual { name, default_bom } => {
                self.create_virtual_component(&name, &default_bom)?;
                Ok(true)
            }
            GuiAssemblyInPlaceAction::StartFileBacked {
                name,
                template_path,
                template_kind,
                location,
                default_bom,
                constrain_to_plane,
            } => {
                let assembly = self.active_assembly_document()?;
                validate_component_name(&name).map_err(str::to_owned)?;
                self.create_features.assembly_in_place.pending = Some(PendingFileBacked {
                    assembly,
                    name,
                    template_path,
                    template_kind,
                    location,
                    default_bom,
                    constrain_to_plane,
                });
                self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
                    message: SELECT_BASE_PLANE_PROMPT.to_owned(),
                });
                Ok(true)
            }
            GuiAssemblyInPlaceAction::PickBasePlane { plane_label } => {
                self.complete_file_backed_creation(&plane_label)
            }
            GuiAssemblyInPlaceAction::CancelBasePlane => {
                self.create_features.assembly_in_place.pending = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiAssemblyInPlaceAction::EnterInPlaceEdit { path } => self.enter_in_place_edit(&path),
            GuiAssemblyInPlaceAction::ReturnToParent => {
                self.create_features.assembly_in_place.editing = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiAssemblyInPlaceAction::SetOccurrenceBomStructure { path, structure } => {
                self.set_occurrence_bom_structure(&path, &structure)
            }
            GuiAssemblyInPlaceAction::OpenOccurrenceProperties { path } => {
                let assembly = self.active_assembly_document()?;
                self.create_features.assembly_in_place.properties_target = Some((assembly, path));
                Ok(true)
            }
            GuiAssemblyInPlaceAction::CloseOccurrenceProperties => {
                self.create_features.assembly_in_place.properties_target = None;
                Ok(true)
            }
        }
    }

    fn active_assembly_document(&self) -> Result<u64, String> {
        let doc = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "in-place component: expected an active assembly".to_owned())?;
        let session = self
            .files
            .workspace()
            .session(doc)
            .map_err(|cause| cause.to_string())?;
        if session.snapshot().assembly.is_none() {
            return Err(format!("document {doc}: expected an assembly"));
        }
        Ok(doc)
    }

    fn create_virtual_component(&mut self, name: &str, default_bom: &str) -> Result<(), String> {
        let assembly = self.active_assembly_document()?;
        let bom = BomStructure::from_label(default_bom).unwrap_or(BomStructure::Normal);
        let name_owned = name.to_owned();
        self.files
            .commands(assembly)
            .map_err(|cause| cause.to_string())?
            .run_projected(
                "Create Virtual Component",
                |snapshot, ids| {
                    let records = snapshot
                        .assembly
                        .as_mut()
                        .ok_or_else(|| format!("document {assembly}: expected an assembly"))?;
                    let existing: Vec<&str> = records.iter().map(|r| r.name.as_str()).collect();
                    let session_id = ids
                        .allocate_occurrence()
                        .map_err(|cause| cause.to_string())?;
                    let recipe = build_virtual_occurrence(&name_owned, bom, &existing, session_id)
                        .map_err(str::to_owned)?;
                    records.push(recipe);
                    Ok(())
                },
                |_, ()| Ok::<_, String>(()),
            )
            .map_err(|cause| cause.to_string())?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(())
    }

    fn complete_file_backed_creation(&mut self, plane_label: &str) -> Result<bool, String> {
        let Some(pending) = self.create_features.assembly_in_place.pending.take() else {
            return Ok(false);
        };
        let assembly = pending.assembly;
        if self.files.workspace().active_document() != Some(assembly) {
            return Ok(false);
        }
        let dest = destination_path(&pending);
        let dest_str = dest.to_string_lossy().into_owned();
        let metadata = NewFileMetadata {
            template_file: pending.template_path.clone(),
            file_name: dest_str.clone(),
            display_name: pending.name.clone(),
            ..Default::default()
        };
        let observer = self.factory.create()?;
        let created = self
            .files
            .create_from_template(&metadata, observer, &self.version, &mut self.guids)
            .map_err(|cause| cause.to_string())?;
        self.files
            .save(created.session_id, &self.version, &mut self.guids)
            .map_err(|cause| cause.to_string())?;
        // Keep the parent assembly document active.
        let _ = oblikovati_api::client::Client::new(self.document_host())
            .documents()
            .activate(&oblikovati_api::wire::ActivateDocumentArgs { id: assembly });

        let existing = self.occurrence_names(assembly)?;
        let existing_refs: Vec<&str> = existing.iter().map(String::as_str).collect();
        let occ_name = next_occurrence_name(&pending.name, &existing_refs);
        let identity = Matrix {
            cells: [
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
            ],
        };
        let occ_index = self.files.place_occurrence(
            assembly,
            created.session_id,
            &occ_name,
            identity,
            |_| Ok(()),
            |snapshot, _| {
                Ok(snapshot
                    .assembly
                    .as_ref()
                    .map(|list| list.len().saturating_sub(1))
                    .unwrap_or(0))
            },
        )?;

        let attach_flush =
            pending.constrain_to_plane && pending.template_kind.supports_plane_constraint();
        let bom_override = if pending.default_bom.eq_ignore_ascii_case("Normal")
            || pending.default_bom.trim().is_empty()
        {
            String::new()
        } else {
            pending.default_bom.clone()
        };
        if attach_flush || !bom_override.is_empty() {
            let plane = plane_label.to_owned();
            self.files
                .commands(assembly)
                .map_err(|cause| cause.to_string())?
                .run_projected(
                    "Configure In-Place Component",
                    |snapshot, _| {
                        let records = snapshot
                            .assembly
                            .as_mut()
                            .ok_or_else(|| format!("document {assembly}: expected an assembly"))?;
                        let rec = records
                            .get_mut(occ_index)
                            .ok_or_else(|| format!("occurrence {occ_index}: out of range"))?;
                        if !bom_override.is_empty() {
                            rec.bom_structure = bom_override.clone();
                        }
                        if attach_flush {
                            rec.relationships.push(AssemblyRelationshipRecipe {
                                id: 1,
                                name: "Flush:1".to_owned(),
                                kind: AssemblyRelationshipKind::Flush,
                                plane: plane.clone(),
                                offset: 0.0,
                                ..Default::default()
                            });
                        }
                        Ok(())
                    },
                    |_, ()| Ok::<_, String>(()),
                )
                .map_err(|cause| cause.to_string())?;
        }

        let generation = self
            .files
            .workspace()
            .session(assembly)
            .map(|s| s.generation())
            .unwrap_or(0);
        let path = vec![(assembly, generation, occ_index)];
        let state = &mut self.create_features.assembly_in_place;
        if !state
            .expanded_occurrences
            .iter()
            .any(|(owner, n)| *owner == assembly && n == &occ_name)
        {
            state
                .expanded_occurrences
                .push((assembly, occ_name.clone()));
        }
        state.editing = Some((
            assembly,
            GuiInPlaceEditState {
                path,
                occurrence_name: occ_name,
                kind: pending.template_kind,
            },
        ));
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn enter_in_place_edit(&mut self, path: &GuiOccurrencePath) -> Result<bool, String> {
        let assembly = self.active_assembly_document()?;
        let Some(&(_, _, index)) = path.first() else {
            return Ok(false);
        };
        let (occ_name, kind) = {
            let session = self
                .files
                .workspace()
                .session(assembly)
                .map_err(|cause| cause.to_string())?;
            let records = session
                .snapshot()
                .assembly
                .as_ref()
                .ok_or_else(|| format!("document {assembly}: expected an assembly"))?;
            let Some(rec) = records.get(index) else {
                return Ok(false);
            };
            if rec.virtual_ {
                return Ok(false);
            }
            let kind = resolve_occurrence_kind(&self.files, assembly, rec);
            (rec.name.clone(), kind)
        };
        self.create_features.assembly_in_place.editing = Some((
            assembly,
            GuiInPlaceEditState {
                path: path.clone(),
                occurrence_name: occ_name,
                kind,
            },
        ));
        Ok(true)
    }

    fn set_occurrence_bom_structure(
        &mut self,
        path: &GuiOccurrencePath,
        structure: &str,
    ) -> Result<bool, String> {
        let assembly = self.active_assembly_document()?;
        let Some(&(_, _, index)) = path.first() else {
            return Ok(false);
        };
        let next_value = structure.trim().to_owned();
        self.files
            .commands(assembly)
            .map_err(|cause| cause.to_string())?
            .run_projected(
                "Set Occurrence BOM Structure",
                |snapshot, _| {
                    let records = snapshot
                        .assembly
                        .as_mut()
                        .ok_or_else(|| format!("document {assembly}: expected an assembly"))?;
                    let rec = records
                        .get_mut(index)
                        .ok_or_else(|| format!("occurrence {index}: out of range"))?;
                    rec.bom_structure = next_value.clone();
                    Ok(())
                },
                |_, ()| Ok::<_, String>(()),
            )
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn occurrence_names(&self, assembly: u64) -> Result<Vec<String>, String> {
        let session = self
            .files
            .workspace()
            .session(assembly)
            .map_err(|cause| cause.to_string())?;
        Ok(session
            .snapshot()
            .assembly
            .as_ref()
            .map(|list| list.iter().map(|r| r.name.clone()).collect())
            .unwrap_or_default())
    }

    fn build_occurrence_properties_snapshot(
        &self,
        assembly: u64,
        path: &GuiOccurrencePath,
    ) -> Option<GuiOccurrencePropertiesSnapshot> {
        let &(_, _, index) = path.first()?;
        let session = self.files.workspace().session(assembly).ok()?;
        let rec = session.snapshot().assembly.as_ref()?.get(index)?;
        let part_number = if rec.virtual_ {
            if rec.virtual_part_number.is_empty() {
                rec.name
                    .rsplit_once(':')
                    .map_or_else(|| rec.name.clone(), |(left, _)| left.to_owned())
            } else {
                rec.virtual_part_number.clone()
            }
        } else {
            rec.name
                .rsplit_once(':')
                .map_or_else(|| rec.name.clone(), |(left, _)| left.to_owned())
        };
        Some(GuiOccurrencePropertiesSnapshot {
            path: path.clone(),
            name: rec.name.clone(),
            part_number,
            bom_structure_display: occurrence_bom_display(rec),
            virtual_: rec.virtual_,
            suppressed: rec.suppressed,
            material: "Generic".to_owned(),
            mass: "0.000 kg".to_owned(),
            area: "0.000 mm^2".to_owned(),
            volume: "0.000 mm^3".to_owned(),
            center_of_gravity: ["N/A".to_owned(), "N/A".to_owned(), "N/A".to_owned()],
            principal_moments: ["N/A".to_owned(), "N/A".to_owned(), "N/A".to_owned()],
        })
    }
}

pub(in crate::owner) fn resolve_occurrence_kind<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    occurrence: &AssemblyOccurrenceRecipe,
) -> InPlaceComponentKind {
    if !occurrence.virtual_
        && let Some(target) = files.document_reference(owner, &occurrence.component)
        && let Ok(info) = files.document_info(target)
    {
        if files
            .workspace()
            .session(target)
            .is_ok_and(|s| s.snapshot().assembly.is_some())
        {
            return InPlaceComponentKind::Assembly;
        }
        if info.sub_type == SUB_TYPE_SHEET_METAL_PART.0 {
            return InPlaceComponentKind::SheetMetal;
        }
        return InPlaceComponentKind::Part;
    }
    if occurrence.component.to_ascii_lowercase().ends_with(".oad") {
        InPlaceComponentKind::Assembly
    } else {
        InPlaceComponentKind::Part
    }
}

fn destination_path(pending: &PendingFileBacked) -> PathBuf {
    let ext = pending.template_kind.extension();
    let filename = if pending
        .name
        .to_ascii_lowercase()
        .ends_with(&format!(".{ext}"))
    {
        pending.name.clone()
    } else {
        format!("{}.{ext}", pending.name)
    };
    if pending.location.trim().is_empty() {
        PathBuf::from(filename)
    } else {
        PathBuf::from(pending.location.trim()).join(filename)
    }
}
