// SPDX-License-Identifier: GPL-2.0-only
//! The rows of an open assembly: its components, relationships and patterns.

use super::{ProjectionKey, browser_rows};
use crate::runtime::{DesktopRuntime, relationships::browser_row};
use oblikovati_api::wire::{METHOD_ASSEMBLY_OCCURRENCES, OccurrencesResult};
use oblikovati_gui::{
    GuiBrowserOccurrence, GuiComponentPattern, GuiModelBrowser, GuiOccurrencePath,
    GuiPatternElement,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn read_assembly_rows(
        &mut self,
        key: &ProjectionKey,
        browser: &mut GuiModelBrowser,
        components: &mut Vec<(String, GuiOccurrencePath)>,
        issues: &mut Vec<String>,
    ) {
        let placed: Option<OccurrencesResult> = self.query(METHOD_ASSEMBLY_OCCURRENCES, issues);
        *components = browser_rows::component_items(key, placed.as_ref());
        let relationships = self.read_relationships();
        browser.component_patterns = self.read_patterns(components);
        browser.occurrences = browser_rows::occurrences(key, placed, &relationships);
        self.populate_assembly_browser_facts(browser, relationships, issues);
    }

    fn populate_assembly_browser_facts(
        &mut self,
        browser: &mut GuiModelBrowser,
        relationships: Vec<browser_rows::Relationship>,
        issues: &mut Vec<String>,
    ) {
        let structures = self.workspace.component_structures();
        let documents = self.workspace.component_documents();
        browser_rows::show_facts(&mut browser.occurrences, structures, documents);
        self.populate_occurrence_ucs(&mut browser.occurrences);
        self.show_component_problems(&mut browser.occurrences);
        browser.assembly_relationships = relationships.into_iter().map(|(row, _)| row).collect();
        browser.features = self.read_work_features(issues);
        browser.sketches = self.read_sketch_rows(&browser_rows::SketchConsumers::new(), issues);
        browser.assembly_features = self
            .assembly_feature_rows()
            .map_err(|e| issues.push(e))
            .unwrap_or_default();
    }

    /// The row keeps the problem, and the status bar tells a new one (#4428).
    fn show_component_problems(&mut self, rows: &mut [GuiBrowserOccurrence]) {
        let problems = self.workspace.component_problems();
        for (row, problem) in rows.iter_mut().zip(&problems) {
            row.error = Some(problem.clone()).filter(|text| !text.is_empty());
        }
        let first = problems.iter().position(|text| !text.is_empty());
        if let Some(index) = first
            && problems != self.frame.component_problems
        {
            self.status_message = format!("{}: {}", rows[index].name, problems[index]);
        }
        self.frame.component_problems = problems;
    }

    /// The components that have a constraint or a joint with this one.
    pub(in crate::runtime) fn related_components(&mut self, component: u64) -> Vec<u64> {
        let rows = self.read_relationships().into_iter();
        let pairs = rows.filter(|(_, sides)| sides.contains(&component));
        let mut related: Vec<u64> = pairs.flat_map(|(_, sides)| sides).collect();
        related.sort_unstable();
        related.dedup();
        related.retain(|other| *other != component);
        related
    }

    /// The constraints and the joints, each with the two components that it holds.
    fn read_relationships(&self) -> Vec<browser_rows::Relationship> {
        let records = self.workspace.relationship_records();
        records.iter().map(browser_row).collect()
    }

    /// Each component pattern with the places of its components in the list of the assembly.
    fn read_patterns(&self, comps: &[(String, GuiOccurrencePath)]) -> Vec<GuiComponentPattern> {
        self.workspace
            .pattern_records()
            .into_iter()
            .map(|r| {
                let elements = r
                    .elements
                    .iter()
                    .filter_map(|e| {
                        let meta = (e.index, e.suppressed, e.independent);
                        pattern_element(comps, &e.occurrences, meta)
                    })
                    .collect();
                gui_pattern(r.id, r.name, r.lost, elements)
            })
            .collect()
    }
}

fn gui_pattern(
    id: u64,
    name: String,
    lost: String,
    elements: Vec<GuiPatternElement>,
) -> GuiComponentPattern {
    GuiComponentPattern {
        id,
        elements,
        name,
        lost,
    }
}

fn pattern_element(
    components: &[(String, GuiOccurrencePath)],
    occurrences: &[u64],
    (index, suppressed, independent): (usize, bool, bool),
) -> Option<GuiPatternElement> {
    Some(GuiPatternElement {
        index,
        occurrences: pattern_element_places(components, occurrences)?,
        suppressed,
        independent,
    })
}

fn pattern_element_places(
    components: &[(String, GuiOccurrencePath)],
    occurrences: &[u64],
) -> Option<Vec<usize>> {
    occurrences
        .iter()
        .map(|id| {
            let item = format!("occurrence/{id}");
            components.iter().position(|(own, _)| *own == item)
        })
        .collect()
}
