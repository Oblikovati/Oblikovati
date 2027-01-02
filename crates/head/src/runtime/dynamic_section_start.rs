// SPDX-License-Identifier: GPL-2.0-only
//! The start of the tools Dynamic Section and Visual Clip, and where their settings are (#4405).
//!
//! The document keeps settings only for surfaces. In a part without a visible body the tool keeps
//! them, and the first visible body gets them.

use super::{DynamicSectionConfig, NO_BODY, PROMPT, SectionTool, TITLE};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;

pub(super) struct SectionDraft {
    config: DynamicSectionConfig,
    /// The document that had no visible body.
    generation: u64,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn try_dynamic_section_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let front = self.workspace.active_document();
        let part = front.and_then(|it| it.as_part()).map(|it| it.document());
        let panel = part.and_then(|part| part.dynamic_section_panel(command, None));
        let (Some(_), Some(document)) = (panel, self.workspace.active_document_id()) else {
            return Ok(false);
        };
        // The other of the two tools must not end the sections.
        self.frame.dynamic_sections.tool = None;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let draft = self.first_sections(document, DynamicSectionConfig::default())?;
        self.run_section_tool(command, document, draft);
        Ok(true)
    }

    fn run_section_tool(
        &mut self,
        command: &str,
        document: DocumentId,
        draft: Option<SectionDraft>,
    ) {
        self.frame.dynamic_sections.tool = Some(SectionTool {
            command: command.to_owned(),
            document,
            draft,
        });
        if let Some(panel) = self.section_panel() {
            self.shell.open_property_panel(panel);
        }
        let prompt = [PROMPT, NO_BODY][usize::from(self.section_waits())];
        self.status_message = prompt.into();
    }

    /// Give the document its first settings with the values of `draft`. The answer is the draft
    /// that waits for a visible body.
    fn first_sections(
        &mut self,
        document: DocumentId,
        draft: DynamicSectionConfig,
    ) -> Result<Option<SectionDraft>, String> {
        if self.section_settings().is_some() && !self.section_waits() {
            return Ok(None);
        }
        let faces = self.selected_faces();
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let front = self.workspace.active_document().ok_or("no open document")?;
        let part = front.as_part().ok_or("expected an open part")?;
        let config = evaluated.first_dynamic_section(part.document(), &faces, draft);
        let config = config.map_err(|cause| cause.to_string())?;
        let generation = front.generation();
        self.store_or_wait(document, SectionDraft { config, generation })
    }

    fn store_or_wait(
        &mut self,
        document: DocumentId,
        first: SectionDraft,
    ) -> Result<Option<SectionDraft>, String> {
        if first.config.surfaces.is_none() {
            return Ok(Some(first));
        }
        self.store_sections(document, Some(first.config))?;
        Ok(None)
    }

    fn selected_faces(&self) -> Vec<String> {
        let items = self.selected_model_items().iter();
        let faces = items.filter_map(|item| item.strip_prefix("face:").map(str::to_owned));
        faces.collect()
    }

    pub(super) fn store_sections(
        &mut self,
        document: DocumentId,
        config: Option<DynamicSectionConfig>,
    ) -> Result<(), String> {
        let edited = self
            .workspace
            .edit_part(document, TITLE, |part| part.set_dynamic_section(config));
        edited.map(|_| ()).map_err(|cause| cause.to_string())
    }

    fn section_draft(&self) -> Option<&SectionDraft> {
        self.running_section_tool()?.draft.as_ref()
    }

    /// The tool waits for the first visible body.
    pub(super) fn section_waits(&self) -> bool {
        self.section_draft().is_some()
    }

    pub(super) fn section_settings(&self) -> Option<&DynamicSectionConfig> {
        if let Some(draft) = self.section_draft() {
            return Some(&draft.config);
        }
        let part = self.workspace.active_document()?.as_part()?;
        part.document().dynamic_section()
    }

    fn section_panel(&self) -> Option<oblikovati_command_core::PropertyPanelSpec> {
        let tool = self.running_section_tool()?;
        let part = self.workspace.active_document()?.as_part()?;
        let draft = tool.draft.as_ref().map(|draft| &draft.config);
        part.document().dynamic_section_panel(&tool.command, draft)
    }

    pub(super) fn change_sections(&mut self, config: DynamicSectionConfig) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let tool = self.frame.dynamic_sections.tool.as_mut();
        match tool.and_then(|tool| tool.draft.as_mut()) {
            Some(draft) => draft.config = config,
            None => self.store_sections(document.ok_or("expected an open part")?, Some(config))?,
        }
        self.show_section_panel();
        Ok(())
    }

    fn show_section_panel(&mut self) {
        if let Some(panel) = self.section_panel() {
            self.shell.update_property_panel(panel);
        }
    }

    /// The settings that wait, when the front document changed after the last look at its bodies.
    fn stale_draft(&self) -> Option<(DocumentId, SectionDraft)> {
        let front = self.workspace.active_document()?;
        let (draft, generation) = (self.section_draft()?, front.generation());
        let config = draft.config.clone();
        let next = SectionDraft { config, generation };
        (draft.generation != generation).then_some((front.id(), next))
    }

    /// Cut the first visible body that the waiting tool gets.
    pub(super) fn cut_first_body(&mut self) {
        let Some((document, draft)) = self.stale_draft() else {
            return;
        };
        let next = self.first_sections(document, draft.config.clone());
        self.status_message = match &next {
            Ok(None) => PROMPT.into(),
            Ok(Some(_)) => NO_BODY.into(),
            Err(reason) => format!("{TITLE}: {reason}"),
        };
        if let Some(tool) = &mut self.frame.dynamic_sections.tool {
            tool.draft = next.unwrap_or(Some(draft));
        }
        self.show_section_panel();
    }
}
