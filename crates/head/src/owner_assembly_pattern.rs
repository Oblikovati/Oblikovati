// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, browser integration, and commit execution for Assembly Component Pattern.
#[path = "owner_assembly_pattern_helpers.rs"]
mod helpers;

use super::*;
use helpers::{pattern_instance_transforms, recipe_from_request};
use oblikovati_gui::{
    GuiAssemblyPatternAction, GuiAssemblyPatternOriginPick, GuiAssemblyPatternPick,
    GuiAssemblyPatternPreview, GuiAssemblyPatternRequest, GuiBrowserComponentPattern,
    GuiBrowserComponentPatternElement, GuiModelBrowser,
};
use oblikovati_model::assembly_mirror::next_occurrence_name;
use oblikovati_model::assembly_pattern::{
    AssemblyPatternElement, AssemblyPatternRecipe, next_pattern_name,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(in crate::owner) struct AssemblyPatternOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiAssemblyPatternPick>,
    pub(in crate::owner) origin_pick_seq: u64,
    pub(in crate::owner) origin_pick: Option<(u64, GuiAssemblyPatternOriginPick)>,
    pub(in crate::owner) preview: Option<GuiAssemblyPatternPreview>,
    pub(in crate::owner) patterns: BTreeMap<u64, Vec<AssemblyPatternRecipe>>,
    pub(in crate::owner) next_pattern_id: u64,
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
    pub(in crate::owner) fn gui_assembly_pattern_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiAssemblyPatternPick> {
        self.create_features
            .assembly_pattern
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_assembly_pattern_preview(
        &self,
    ) -> Option<GuiAssemblyPatternPreview> {
        self.create_features.assembly_pattern.preview.clone()
    }

    pub(in crate::owner) fn gui_browser_snapshot_with_patterns(
        &self,
        document: u64,
    ) -> Result<GuiModelBrowser, String> {
        let mut browser = self.gui_browser_snapshot(document)?;
        let Some(patterns) = self
            .create_features
            .assembly_pattern
            .patterns
            .get(&document)
        else {
            return Ok(browser);
        };
        if patterns.is_empty() {
            return Ok(browser);
        }
        let occ_by_name: BTreeMap<_, _> = browser
            .occurrences
            .iter()
            .map(|row| (row.name.clone(), row.clone()))
            .collect();
        let mut hidden = BTreeSet::new();
        let mut browser_patterns = Vec::with_capacity(patterns.len());
        for pattern in patterns {
            let elements = pattern
                .elements
                .iter()
                .map(|el| {
                    let occurrence = (!el.independent)
                        .then(|| {
                            hidden.insert(el.occurrence_name.clone());
                            occ_by_name.get(&el.occurrence_name).cloned()
                        })
                        .flatten();
                    GuiBrowserComponentPatternElement {
                        index: el.index,
                        name: format!("Element:{}", el.index),
                        occurrence,
                        suppressed: el.suppressed,
                        independent: el.independent,
                    }
                })
                .collect();
            browser_patterns.push(GuiBrowserComponentPattern {
                id: pattern.id,
                name: pattern.name.clone(),
                mode: pattern.mode,
                seed_occurrence: pattern.seed_occurrence.clone(),
                component: pattern.component.clone(),
                column_axis: pattern.column_axis,
                column_count: pattern.column_count,
                column_spacing_mm: pattern.column_spacing_mm,
                column_reversed: pattern.column_reversed,
                row_axis: pattern.row_axis,
                row_count: pattern.row_count,
                row_spacing_mm: pattern.row_spacing_mm,
                row_reversed: pattern.row_reversed,
                circular_axis: pattern.circular_axis,
                circular_count: pattern.circular_count,
                circular_angle_deg: pattern.circular_angle_deg,
                circular_reversed: pattern.circular_reversed,
                circular_positioning: pattern.circular_positioning,
                circular_orientation: pattern.circular_orientation,
                circular_radius_point: pattern.circular_radius_point.clone(),
                elements,
            });
        }
        browser
            .occurrences
            .retain(|row| !hidden.contains(&row.name));
        browser.component_patterns = browser_patterns;
        Ok(browser)
    }

    pub(in crate::owner) fn handle_assembly_pattern_browser_occurrence(
        &mut self,
        document: u64,
        path: &[(u64, u64, usize)],
    ) -> Result<bool, String> {
        if !self.create_features.assembly_pattern.active {
            return Ok(false);
        }
        let Some(&(_, _, index)) = path.first() else {
            return Ok(false);
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let generation = session.generation();
        let Some(row) = session
            .snapshot()
            .assembly
            .as_ref()
            .and_then(|rows| rows.get(index))
        else {
            return Ok(false);
        };
        let state = &mut self.create_features.assembly_pattern;
        state.pick_seq = state.pick_seq.saturating_add(1);
        state.pick = Some(GuiAssemblyPatternPick {
            document,
            generation,
            seq: state.pick_seq,
            occurrence_path: path.to_vec(),
            occurrence_name: row.name.clone(),
            component: row.component.clone(),
        });
        Ok(true)
    }

    pub(in crate::owner) fn assembly_pattern_command(
        &mut self,
        action: GuiAssemblyPatternAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyPatternAction::Open | GuiAssemblyPatternAction::OpenEdit(_) => {
                self.create_features.assembly_pattern.active = true;
                Ok(false)
            }
            GuiAssemblyPatternAction::Clear => {
                self.create_features.assembly_pattern.active = false;
                self.create_features.assembly_pattern.preview = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(false)
            }
            GuiAssemblyPatternAction::PickOriginAxis(axis) => {
                self.record_pattern_origin_pick(GuiAssemblyPatternOriginPick::Axis(axis))
            }
            GuiAssemblyPatternAction::PickOriginCenter => {
                self.record_pattern_origin_pick(GuiAssemblyPatternOriginPick::CenterPoint)
            }
            GuiAssemblyPatternAction::UpdatePreview(preview) => {
                self.create_features.assembly_pattern.preview = preview;
                Ok(false)
            }
            GuiAssemblyPatternAction::Commit(request) => self.commit_assembly_pattern(&request),
            GuiAssemblyPatternAction::SetElementSuppressed {
                pattern_id,
                element_index,
                suppressed,
            } => self.set_pattern_element_suppressed(pattern_id, element_index, suppressed),
            GuiAssemblyPatternAction::SetElementIndependent {
                pattern_id,
                element_index,
            } => self.set_pattern_element_independent(pattern_id, element_index),
        }
    }

    fn commit_assembly_pattern(
        &mut self,
        request: &GuiAssemblyPatternRequest,
    ) -> Result<bool, String> {
        if self.files.workspace().active_document() != Some(request.document) {
            return Err(format!(
                "assembly {}: expected the active assembly for Pattern Component",
                request.document
            ));
        }
        let source_rows = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .assembly
            .clone()
            .ok_or_else(|| format!("document {}: expected an assembly", request.document))?;
        let seed = source_rows
            .iter()
            .find(|row| row.name == request.seed_occurrence)
            .ok_or_else(|| {
                format!(
                    "occurrence {:?}: expected an existing seed occurrence in assembly {}",
                    request.seed_occurrence, request.document
                )
            })?
            .clone();
        let seed_placement = seed.placement()?;
        let comp_id = self
            .files
            .document_reference(request.document, &seed.component)
            .ok_or_else(|| {
                format!(
                    "occurrence {:?} component {:?}: expected a resolved file-backed component",
                    seed.name, seed.component
                )
            })?;
        let comp_path = self
            .files
            .path(comp_id)
            .map_err(|cause| cause.to_string())?
            .to_path_buf();

        let transforms = pattern_instance_transforms(request, &seed_placement)?;
        let total = transforms.len();
        let mut existing_names: Vec<String> =
            source_rows.iter().map(|row| row.name.clone()).collect();

        if let Some(edit_id) = request.edit_pattern_id {
            let existing_len = self
                .create_features
                .assembly_pattern
                .patterns
                .get(&request.document)
                .and_then(|list| list.iter().find(|p| p.id == edit_id))
                .map(|p| p.elements.len())
                .ok_or_else(|| format!("pattern {edit_id}: expected an existing pattern"))?;
            let mut new_elements = Vec::new();
            for (idx, transform) in transforms.iter().enumerate().skip(existing_len) {
                let name = self.place_pattern_instance(
                    &comp_path,
                    &seed.name,
                    *transform,
                    &mut existing_names,
                )?;
                new_elements.push(AssemblyPatternElement {
                    index: idx + 1,
                    occurrence_name: name,
                    suppressed: false,
                    independent: false,
                });
            }
            if let Some(pattern) = self
                .create_features
                .assembly_pattern
                .patterns
                .get_mut(&request.document)
                .and_then(|list| list.iter_mut().find(|p| p.id == edit_id))
            {
                let mut elements = std::mem::take(&mut pattern.elements);
                elements.extend(new_elements);
                elements.truncate(total);
                *pattern = recipe_from_request(
                    pattern.id,
                    std::mem::take(&mut pattern.name),
                    std::mem::take(&mut pattern.seed_occurrence),
                    std::mem::take(&mut pattern.component),
                    elements,
                    request,
                );
            }
        } else {
            let mut elements = Vec::with_capacity(total);
            elements.push(AssemblyPatternElement {
                index: 1,
                occurrence_name: seed.name.clone(),
                suppressed: false,
                independent: false,
            });
            for (idx, transform) in transforms.iter().enumerate().skip(1) {
                let name = self.place_pattern_instance(
                    &comp_path,
                    &seed.name,
                    *transform,
                    &mut existing_names,
                )?;
                elements.push(AssemblyPatternElement {
                    index: idx + 1,
                    occurrence_name: name,
                    suppressed: false,
                    independent: false,
                });
            }
            let state = &mut self.create_features.assembly_pattern;
            state.next_pattern_id = state.next_pattern_id.saturating_add(1);
            let id = state.next_pattern_id;
            let list = state.patterns.entry(request.document).or_default();
            let existing_pattern_names: Vec<&str> = list.iter().map(|p| p.name.as_str()).collect();
            let name = next_pattern_name(&existing_pattern_names);
            list.push(recipe_from_request(
                id,
                name,
                seed.name,
                seed.component,
                elements,
                request,
            ));
        }

        self.create_features.assembly_pattern.active = false;
        self.create_features.assembly_pattern.preview = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn set_pattern_element_suppressed(
        &mut self,
        pattern_id: u64,
        element_index: usize,
        suppressed: bool,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let occ_name = {
            let Some(el) = self
                .create_features
                .assembly_pattern
                .patterns
                .get_mut(&document)
                .and_then(|list| list.iter_mut().find(|p| p.id == pattern_id))
                .and_then(|p| p.elements.iter_mut().find(|e| e.index == element_index))
            else {
                return Ok(false);
            };
            if el.independent {
                return Ok(false);
            }
            el.suppressed = suppressed;
            el.occurrence_name.clone()
        };
        if let Some(path) = self.find_root_occurrence_path(document, &occ_name) {
            self.document_host()
                .set_occurrence_suppressed(document, &path, suppressed)
                .map_err(|cause| cause.to_string())?;
        }
        Ok(true)
    }

    fn set_pattern_element_independent(
        &mut self,
        pattern_id: u64,
        element_index: usize,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let Some(el) = self
            .create_features
            .assembly_pattern
            .patterns
            .get_mut(&document)
            .and_then(|list| list.iter_mut().find(|p| p.id == pattern_id))
            .and_then(|p| p.elements.iter_mut().find(|e| e.index == element_index))
        else {
            return Ok(false);
        };
        if el.suppressed || el.independent {
            return Ok(false);
        }
        el.independent = true;
        Ok(true)
    }

    fn place_pattern_instance(
        &mut self,
        comp_path: &std::path::Path,
        seed_name: &str,
        transform: oblikovati_api::types::Matrix,
        existing_names: &mut Vec<String>,
    ) -> Result<String, String> {
        let refs: Vec<&str> = existing_names.iter().map(String::as_str).collect();
        let new_name = next_occurrence_name(&refs, seed_name);
        self.document_host()
            .place_component_file(comp_path, &new_name, transform)
            .map_err(|cause| cause.to_string())?;
        existing_names.push(new_name.clone());
        Ok(new_name)
    }

    fn record_pattern_origin_pick(
        &mut self,
        pick: GuiAssemblyPatternOriginPick,
    ) -> Result<bool, String> {
        let state = &mut self.create_features.assembly_pattern;
        state.origin_pick_seq = state.origin_pick_seq.saturating_add(1);
        state.origin_pick = Some((state.origin_pick_seq, pick));
        Ok(false)
    }

    fn find_root_occurrence_path(
        &self,
        document: u64,
        occurrence_name: &str,
    ) -> Option<Vec<(u64, u64, usize)>> {
        let session = self.files.workspace().session(document).ok()?;
        let generation = session.generation();
        let rows = session.snapshot().assembly.as_ref()?;
        let ordinal = rows.iter().position(|row| row.name == occurrence_name)?;
        Some(vec![(document, generation, ordinal)])
    }
}
