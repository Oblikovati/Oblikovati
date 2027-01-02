// SPDX-License-Identifier: GPL-2.0-only
//! Cross Section Editor: groups of planes that show their sections on the bodies of the part
//! (#4405).
//!
//! The contract has no cross-section group, thus the groups are one attribute of the document.
//! Undo, save and open include them. The view cuts the bodies again after each change.

mod editor;
mod group;
mod panel;

use super::DrawnSection;
use crate::runtime::{DesktopRuntime, body_flags::BodyAttribute};
use editor::SectionEditor;
use group::{Plane, SectionGroup, read_groups, text_of_groups};
use oblikovati_api::types::VariantValue;
use oblikovati_foundation::{Dimension, DocumentId};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const GROUPS: BodyAttribute = ["oblikovati.view", "crossSections"];
/// The attribute belongs to the document and not to a body.
const DOCUMENT: &str = "";
pub(super) const COMMAND: &str = "Inspect.CrossSections";
const TITLE: &str = "Cross Section Editor";

type DocumentState = (DocumentId, u64);

#[derive(Default)]
pub(in crate::runtime) struct CrossSections {
    editor: Option<SectionEditor>,
    /// The groups of the document, and its state when they were read.
    saved: Vec<SectionGroup>,
    read_from: Option<DocumentState>,
    /// What the shown sections come from.
    key: Option<(DocumentState, Vec<SectionGroup>)>,
    shown: Vec<DrawnSection>,
}

/// What a group cuts: the keys of its bodies and its planes.
struct Cut {
    bodies: Vec<String>,
    planes: Vec<Plane>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn part_state(&self) -> Option<DocumentState> {
        let document = self.workspace.active_document()?;
        document.as_part()?;
        Some((document.id(), document.generation()))
    }

    /// Cut again after a change of the model or of a group, and not in each frame.
    pub(in crate::runtime) fn refresh_cross_sections(&mut self) {
        let state = self.part_state();
        self.read_saved_groups(state);
        let mut groups = self.groups_in_view().to_vec();
        groups.retain(|group| group.is_applied);
        let key = state.filter(|_| !groups.is_empty());
        let key = key.map(|state| (state, groups));
        if self.frame.cross_sections.key == key {
            return;
        }
        self.frame.cross_sections.key.clone_from(&key);
        let mut shown = Vec::new();
        for group in key.iter().flat_map(|(_, groups)| groups) {
            match self.sections_of(group) {
                Ok(sections) => shown.extend(sections),
                Err(cause) => self.status_message = format!("{}: {cause}", group.name),
            }
        }
        self.frame.cross_sections.shown = shown;
    }

    fn read_saved_groups(&mut self, state: Option<DocumentState>) {
        if self.frame.cross_sections.read_from == state {
            return;
        }
        self.frame.cross_sections.read_from = state;
        let saved = state.map_or_else(|| Ok(Vec::new()), |_| self.saved_groups());
        self.frame.cross_sections.saved = saved.unwrap_or_else(|cause| {
            self.status_message = cause;
            Vec::new()
        });
    }

    fn saved_groups(&mut self) -> Result<Vec<SectionGroup>, String> {
        match self.body_attributes(GROUPS)?.remove(DOCUMENT) {
            Some(VariantValue::String(text)) => read_groups(&text),
            _ => Ok(Vec::new()),
        }
    }

    fn store_groups(&mut self, groups: &[SectionGroup]) -> Result<(), String> {
        if self.saved_groups()? == groups {
            return Ok(());
        }
        let text = text_of_groups(groups)?.map(VariantValue::String);
        self.in_one_step(TITLE, |rt| rt.write_body_attribute(GROUPS, DOCUMENT, text))
    }

    /// Live Apply shows the groups of the window before the document has them.
    fn groups_in_view(&self) -> &[SectionGroup] {
        let sections = &self.frame.cross_sections;
        let editor = sections.editor.as_ref();
        let live = editor.filter(|it| it.is_live && self.section_editor_is_open());
        live.map_or(&sections.saved, |editor| &editor.groups)
    }

    /// The value of a typed text in cm or radians. A number alone has the unit of the document.
    pub(in crate::runtime) fn typed_value(
        &self,
        text: &str,
        dimension: Dimension,
    ) -> Result<f64, String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let parameters = part.ok_or("expected an open part")?.document().parameters();
        let read = parameters.evaluate_expression(text);
        let read = read.map_err(|cause| format!("{text:?}: {cause}"))?;
        match read.dimension {
            own if own == dimension => Ok(read.value),
            Dimension::Unitless => {
                let units = parameters.units();
                Ok(units.from_preferred(read.value, dimension).value)
            }
            other => Err(format!("{text:?}: expected {dimension:?}, got {other:?}")),
        }
    }

    /// Hidden bodies and curves have no sections.
    fn section_bodies(&mut self, group: &SectionGroup) -> Result<Vec<String>, String> {
        let bodies = self.shown_bodies()?.into_iter();
        let mut keys: Vec<String> = bodies
            .filter(|body| body.faces > 0)
            .map(|body| body.key)
            .collect();
        if !group.bodies.is_empty() {
            keys.retain(|key| group.bodies.contains(key));
        }
        Ok(keys)
    }

    fn cut_of(&mut self, group: &SectionGroup) -> Result<Cut, String> {
        let bodies = self.section_bodies(group)?;
        let (document, _) = self.part_state().ok_or("expected an open part")?;
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let limits = evaluated.limits_of(&bodies);
        let planes = match limits.map_err(|cause| cause.to_string())? {
            Some(limits) => group.planes(limits, &|text, kind| self.typed_value(text, kind))?,
            None => Vec::new(),
        };
        Ok(Cut { bodies, planes })
    }

    fn sections_of(&mut self, group: &SectionGroup) -> Result<Vec<DrawnSection>, String> {
        let comb = group.comb()?;
        let cut = self.cut_of(group)?;
        let (document, _) = self.part_state().ok_or("expected an open part")?;
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or("expected an open part")?.document();
        let sections = evaluated.plane_sections(part, &cut.bodies, &cut.planes, comb);
        let sections = sections.map_err(|cause| cause.to_string())?.into_iter();
        let drawn = sections.map(|it| DrawnSection::new(it.path, &it.quills, it.max_curvature));
        Ok(drawn.collect())
    }

    pub(in crate::runtime) fn apply_cross_sections(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let sections = &self.frame.cross_sections;
        if sections.key.as_ref().map(|((document, _), _)| *document) != front {
            return;
        }
        for section in &sections.shown {
            self.draw_section(section, commands);
        }
    }
}

#[cfg(test)]
mod panel_tests;
#[cfg(test)]
mod tests;
