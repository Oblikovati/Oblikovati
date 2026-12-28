// SPDX-License-Identifier: GPL-2.0-only
//! Relationship Conflict Analysis: the relationships of each component, and one step that
//! suppresses or deletes the broken ones (#4433).

use super::key_of;
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiAnalysisAction, GuiAnalysisChoices, GuiAnalysisComponent, GuiBrowserOccurrence,
    GuiCommandState, GuiConflictAnalysis,
};
use oblikovati_workspace::{DocumentFiles, RelationshipChange, RelationshipKey};

/// The open window belongs to one assembly.
#[derive(Clone, Copy, Debug)]
pub(in crate::runtime) struct ConflictAnalysis {
    assembly: Option<DocumentId>,
    choices: GuiAnalysisChoices,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The user accepts the relationship first, because the analysis shows it with the others.
    pub(super) fn diagnose_conflict(&mut self) -> Result<(), String> {
        if let Some(window) = &mut self.frame.relationship {
            window.keeps_open = false;
        }
        self.store_relationships()?;
        self.open_conflict_analysis();
        Ok(())
    }

    pub(super) fn open_conflict_analysis(&mut self) {
        self.frame.analysis = Some(ConflictAnalysis {
            assembly: self.workspace.active_document_id(),
            choices: GuiAnalysisChoices::default(),
        });
    }

    pub(in crate::runtime) fn analysis_action(&mut self, action: GuiAnalysisAction) {
        let done = match action {
            GuiAnalysisAction::Change(choices) => {
                if let Some(analysis) = &mut self.frame.analysis {
                    analysis.choices = choices;
                }
                Ok(())
            }
            GuiAnalysisAction::Accept => self.accept_analysis(),
            GuiAnalysisAction::Close => {
                let _ = self.close_analysis();
                Ok(())
            }
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    /// Escape and Cancel close the window and change nothing; false when no window is open.
    pub(in crate::runtime) fn close_analysis(&mut self) -> bool {
        let was_open = self.frame.analysis.take().is_some();
        if was_open {
            self.status_message = "Ready".into();
        }
        was_open
    }

    fn accept_analysis(&mut self) -> Result<(), String> {
        let deletes = self.frame.analysis.is_some_and(|it| it.choices.deletes);
        let broken = self.broken_relationships();
        let label = match deletes {
            true => "Delete broken relationships",
            false => "Suppress broken relationships",
        };
        self.in_one_step(label, |rt| {
            broken.into_iter().try_for_each(|key| {
                let change = match deletes {
                    true => RelationshipChange::Delete(key),
                    false => RelationshipChange::Suppress(key, true),
                };
                rt.change_relationship(label, &change)
            })
        })?;
        let _ = self.close_analysis();
        Ok(())
    }

    fn broken_relationships(&self) -> Vec<RelationshipKey> {
        let records = self.workspace.relationship_records();
        let rows = records.iter().map(|record| super::browser_row(record).0);
        let broken = rows.filter(|row| !row.healthy);
        broken.map(|row| key_of(row.id)).collect()
    }

    pub(in crate::runtime) fn apply_analysis(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let analysis = self.frame.analysis.filter(|it| it.assembly == front);
        let (Some(analysis), Some(browser)) = (analysis, &commands.browser) else {
            return;
        };
        let related = browser.occurrences.iter();
        let related = related.filter(|row| !row.relationships.is_empty());
        commands.conflict_analysis = Some(GuiConflictAnalysis {
            choices: analysis.choices,
            components: related.map(component).collect(),
        });
    }
}

fn component(row: &GuiBrowserOccurrence) -> GuiAnalysisComponent {
    let own = row.relationships.iter();
    GuiAnalysisComponent {
        name: row.name.clone(),
        relationships: own.map(|own| (own.name.clone(), !own.healthy)).collect(),
    }
}
