// SPDX-License-Identifier: GPL-2.0-only
//! Assembly occurrence viewport selection, browser focus retention, and Select Other cycling.

use super::*;
use oblikovati_gui::{GuiAssemblySelectOther, GuiBrowserChoice, GuiOccurrencePath};
use std::collections::BTreeMap;

/// Teal-green highlight color for viewport-picked assembly occurrences.
pub(super) const VIEWPORT_OCCURRENCE_HIGHLIGHT_COLOR: [f32; 4] = [0.12, 0.78, 0.68, 1.0];

#[derive(Clone, Debug, Default)]
pub(in crate::owner) struct AssemblySelectionState {
    pub(in crate::owner) focused_occurrence: Option<(u64, GuiOccurrencePath)>,
    pub(in crate::owner) viewport_picked: bool,
    pub(in crate::owner) select_other: Option<AssemblySelectOtherSession>,
}

#[derive(Clone, Debug)]
pub(in crate::owner) struct AssemblySelectOtherSession {
    pub(in crate::owner) document: u64,
    pub(in crate::owner) candidates: Vec<(String, GuiOccurrencePath)>,
    pub(in crate::owner) active_index: usize,
    pub(in crate::owner) control_open: bool,
    pub(in crate::owner) list_open: bool,
}

fn find_occurrence_name(
    rows: &[oblikovati_gui::GuiBrowserOccurrence],
    target: &GuiOccurrencePath,
) -> Option<String> {
    for row in rows {
        if &row.path == target {
            return Some(row.name.clone());
        }
        if let Some(found) = find_occurrence_name(&row.children, target) {
            return Some(found);
        }
    }
    None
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
    pub(in crate::owner) fn populate_assembly_selection_browser(
        &self,
        document: u64,
        browser: &mut oblikovati_gui::GuiModelBrowser,
    ) {
        browser.selected_occurrence =
            self.selected_occurrence.as_ref().and_then(|(owner, path)| {
                (*owner == document
                    && super::model_browser::occurrences::contains_occurrence(
                        &browser.occurrences,
                        path,
                    ))
                .then(|| path.clone())
            });
        browser.focused_occurrence = self
            .create_features
            .assembly_selection
            .focused_occurrence
            .as_ref()
            .and_then(|(owner, path)| {
                (*owner == document
                    && super::model_browser::occurrences::contains_occurrence(
                        &browser.occurrences,
                        path,
                    ))
                .then(|| path.clone())
            });
        browser.assembly_select_other = self
            .create_features
            .assembly_selection
            .select_other
            .as_ref()
            .filter(|session| session.document == document && !session.candidates.is_empty())
            .map(|session| GuiAssemblySelectOther {
                candidates: session.candidates.clone(),
                active_index: session
                    .active_index
                    .min(session.candidates.len().saturating_sub(1)),
                control_open: session.control_open,
                list_open: session.list_open,
            });
    }

    pub(in crate::owner) fn active_occurrence_highlights(
        &self,
        current: Option<(u64, u64)>,
    ) -> BTreeMap<GuiOccurrencePath, [f32; 4]> {
        let Some((doc, _)) = current else {
            return BTreeMap::new();
        };
        let mut highlights = self.copy_components_occurrence_highlights(doc);
        if self.create_features.assembly_selection.viewport_picked
            && let Some((owner, path)) = &self.selected_occurrence
            && *owner == doc
        {
            highlights
                .entry(path.clone())
                .or_insert(VIEWPORT_OCCURRENCE_HIGHLIGHT_COLOR);
        }
        highlights
    }

    pub(in crate::owner) fn clear_assembly_selection_focus(&mut self) {
        self.create_features.assembly_selection.focused_occurrence = None;
        self.create_features.assembly_selection.viewport_picked = false;
        self.create_features.assembly_selection.select_other = None;
    }

    pub(in crate::owner) fn handle_assembly_viewport_click(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        let candidates = match self
            .part_scenes
            .occurrences_on_line(&mut self.files, document, line)
        {
            Ok(list) => list,
            Err(cause) => {
                self.command_notice = Some(crate::DesktopCommandNotice::SelectionFailed { cause });
                return Ok(true);
            }
        };
        if candidates.is_empty() {
            self.create_features.assembly_selection.viewport_picked = false;
            self.create_features.assembly_selection.select_other = None;
            return self.browser_choice(document, &GuiBrowserChoice::Nothing);
        }
        let named = self.resolve_candidate_names(document, &candidates)?;
        let first = candidates[0].clone();
        let changed = self.browser_choice(document, &GuiBrowserChoice::Occurrence(first))?;
        self.create_features.assembly_selection.viewport_picked = true;
        self.create_features.assembly_selection.select_other = Some(AssemblySelectOtherSession {
            document,
            candidates: named,
            active_index: 0,
            control_open: false,
            list_open: false,
        });
        Ok(changed)
    }

    pub(in crate::owner) fn handle_assembly_viewport_context_click(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        let candidates = match self
            .part_scenes
            .occurrences_on_line(&mut self.files, document, line)
        {
            Ok(list) => list,
            Err(_) => return Ok(false),
        };
        if candidates.is_empty() {
            return Ok(false);
        }
        let named = self.resolve_candidate_names(document, &candidates)?;
        let active_index = self
            .selected_occurrence
            .as_ref()
            .filter(|(owner, _)| *owner == document)
            .and_then(|(_, current)| candidates.iter().position(|path| path == current))
            .unwrap_or(0);
        let chosen = candidates[active_index].clone();
        if self.selected_occurrence.as_ref() != Some(&(document, chosen.clone())) {
            let _ = self.browser_choice(document, &GuiBrowserChoice::Occurrence(chosen))?;
        }
        self.create_features.assembly_selection.viewport_picked = true;
        self.create_features.assembly_selection.select_other = Some(AssemblySelectOtherSession {
            document,
            candidates: named,
            active_index,
            control_open: false,
            list_open: false,
        });
        Ok(true)
    }

    pub(in crate::owner) fn handle_select_other_open(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let next = {
            let Some(session) = self
                .create_features
                .assembly_selection
                .select_other
                .as_mut()
                .filter(|s| s.document == document && !s.candidates.is_empty())
            else {
                return Ok(false);
            };
            session.active_index = (session.active_index + 1) % session.candidates.len();
            session.control_open = true;
            session.list_open = false;
            session.candidates[session.active_index].1.clone()
        };
        let changed = self.browser_choice(document, &GuiBrowserChoice::Occurrence(next))?;
        self.create_features.assembly_selection.viewport_picked = true;
        Ok(changed)
    }

    pub(in crate::owner) fn handle_select_other_toggle_list(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some(session) = self
            .create_features
            .assembly_selection
            .select_other
            .as_mut()
            .filter(|s| s.document == document && s.control_open)
        else {
            return Ok(false);
        };
        session.list_open = !session.list_open;
        Ok(true)
    }

    pub(in crate::owner) fn handle_select_other_choose(
        &mut self,
        document: u64,
        path: &GuiOccurrencePath,
    ) -> Result<bool, String> {
        {
            let Some(session) = self
                .create_features
                .assembly_selection
                .select_other
                .as_mut()
                .filter(|s| s.document == document)
            else {
                return Ok(false);
            };
            if let Some(index) = session.candidates.iter().position(|(_, p)| p == path) {
                session.active_index = index;
            }
            session.list_open = false;
        }
        let changed = self.browser_choice(document, &GuiBrowserChoice::Occurrence(path.clone()))?;
        self.create_features.assembly_selection.viewport_picked = true;
        Ok(changed)
    }

    fn resolve_candidate_names(
        &self,
        document: u64,
        candidates: &[GuiOccurrencePath],
    ) -> Result<Vec<(String, GuiOccurrencePath)>, String> {
        let browser = self.gui_browser_snapshot(document)?;
        Ok(candidates
            .iter()
            .map(|path| {
                let name = find_occurrence_name(&browser.occurrences, path)
                    .unwrap_or_else(|| "Occurrence".to_owned());
                (name, path.clone())
            })
            .collect())
    }
}
