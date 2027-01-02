// SPDX-License-Identifier: GPL-2.0-only
//! Simplify for an assembly (#4433): the user selects the parts and the features that a new part
//! does not have, and the envelopes that replace the other parts.

mod items;
mod output;
mod preview;

use super::DesktopRuntime;
use items::{Item, SourcePart};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{
    GuiCommandState, GuiDetailRule, GuiEnvelopeScope, GuiSimplifyAction, GuiSimplifyDraft,
    GuiSimplifyWindow, SIMPLIFY_DETAILS,
};
use oblikovati_workspace::DocumentFiles;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const PROMPT: &str = "Select parts to exclude";

/// The sizes in the window, in centimeters. A field that is not in use has none.
#[derive(Clone, Debug, Default)]
struct Limits {
    max_diagonal: Option<f64>,
    details: [Option<f64>; 6],
}

/// The open command.
pub(super) struct SimplifyWindow {
    assembly: DocumentId,
    file: PathBuf,
    draft: GuiSimplifyDraft,
    parts: Vec<SourcePart>,
    /// The parts, or the components at the top, that one click takes.
    items: Vec<Item>,
    /// What the user selected by hand, in place of the rule for the size.
    picked: BTreeMap<Vec<u64>, bool>,
    limits: Limits,
    envelopes: Vec<preview::Envelope>,
    refusal: String,
}

/// What stays after the window closes.
#[derive(Default)]
pub(super) struct SimplifyMemory {
    /// The sections that were open the last time.
    sections: Option<[bool; 6]>,
    /// The message about an assembly without a file is open.
    needs_file: bool,
    /// The files for new parts that are not saved yet.
    pub(super) files: BTreeMap<DocumentId, PathBuf>,
}

impl SimplifyWindow {
    fn is_excluded(&self, item: &Item) -> bool {
        let by_size = || {
            self.limits
                .max_diagonal
                .is_some_and(|max| item.diagonal <= max)
        };
        self.picked.get(&item.path).copied().unwrap_or_else(by_size)
    }

    fn excluded(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| self.is_excluded(item))
    }

    fn kept_items(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| !self.is_excluded(item))
    }

    fn kept_parts(&self) -> Vec<&SourcePart> {
        let kept: Vec<_> = self.kept_items().map(|item| &item.path).collect();
        let parts = self.parts.iter();
        let is_kept = |part: &&SourcePart| kept.iter().any(|path| part.path.starts_with(path));
        parts.filter(is_kept).collect()
    }

    /// Envelopes hide the parts that they replace.
    fn veiled(&self) -> BTreeSet<Vec<u64>> {
        let excluded: Vec<_> = self.excluded().map(|item| &item.path).collect();
        let parts = self.parts.iter();
        let is_out = |part: &&SourcePart| excluded.iter().any(|path| part.path.starts_with(path));
        parts.filter(is_out).map(|part| part.path.clone()).collect()
    }

    /// Why OK is not available; empty when it is.
    fn find_refusal(&self) -> Result<(), String> {
        let draft = &self.draft;
        for (field, text) in [("Name", &draft.name), ("Location", &draft.location)] {
            if text.trim().is_empty() {
                return Err(format!("{field}: expected a text, got {text:?}"));
            }
        }
        let missing = self.kept_parts().into_iter().find(|it| it.file.is_none());
        match missing {
            Some(part) => Err(format!(
                "{}: expected a saved part, because the new part reads its file",
                part.name
            )),
            None => Ok(()),
        }
    }

    fn shown(&self) -> GuiSimplifyWindow {
        let excluded = self.excluded().count();
        let primary = || "[Primary]".to_owned();
        GuiSimplifyWindow {
            draft: self.draft.clone(),
            input: [primary(), primary(), primary()],
            excluded,
            total: self.items.len(),
            envelope_sizes: self.envelope_sizes(),
            refusal: self.refusal.clone(),
            can_accept: self.refusal.is_empty() && excluded < self.items.len(),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_simplify_command(&mut self, command: &str) -> Result<bool, String> {
        if command != "Assembly.Simplify" {
            return Ok(false);
        }
        if !self.is_active_kind(DocumentKind::Assembly) {
            return Err("Simplify: expected an open assembly in front".into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.clear_model_items();
        let front = self.workspace.active_document();
        let front = front.and_then(|it| Some((it.id(), it.path()?.to_path_buf())));
        let Some((assembly, file)) = front else {
            self.frame.simplify_memory.needs_file = true;
            return Ok(true);
        };
        self.open_simplify(assembly, file)?;
        Ok(true)
    }

    fn open_simplify(&mut self, assembly: DocumentId, file: PathBuf) -> Result<(), String> {
        let parts = self.simplify_sources(assembly)?;
        let draft = initial_simplify_draft(&file, self.frame.simplify_memory.sections);
        let items = self.simplify_items(assembly, &parts, false)?;
        self.frame.simplify = Some(SimplifyWindow {
            assembly,
            file,
            draft,
            parts,
            items,
            picked: BTreeMap::new(),
            limits: Limits::default(),
            envelopes: Vec::new(),
            refusal: String::new(),
        });
        self.status_message = PROMPT.into();
        self.solve_simplify()
    }

    pub(super) fn simplify_action(&mut self, action: &GuiSimplifyAction) {
        let done = match action {
            GuiSimplifyAction::Change(draft) => self.change_simplify(draft),
            GuiSimplifyAction::Accept => self.accept_simplify(),
            GuiSimplifyAction::Close => self.end_simplify(),
            GuiSimplifyAction::CloseMessage => {
                self.frame.simplify_memory.needs_file = false;
                Ok(())
            }
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn change_simplify(&mut self, draft: &GuiSimplifyDraft) -> Result<(), String> {
        let Some(mut window) = self.frame.simplify.take() else {
            return Ok(());
        };
        let is_top = draft.envelope == GuiEnvelopeScope::Top;
        let has_new_items = is_top != (window.draft.envelope == GuiEnvelopeScope::Top);
        if has_new_items || draft.preset != window.draft.preset {
            window.picked.clear();
        }
        if draft.picks_parts != window.draft.picks_parts {
            self.status_message = PROMPT.into();
        }
        let items = self.next_simplify_items(&mut window, is_top, has_new_items);
        window.draft = draft.clone();
        self.frame.simplify = Some(window);
        items?;
        self.frame.simplify_memory.sections = Some(draft.sections);
        self.solve_simplify()
    }

    fn next_simplify_items(
        &mut self,
        window: &mut SimplifyWindow,
        is_top: bool,
        has_new_items: bool,
    ) -> Result<(), String> {
        if has_new_items {
            window.items = self.simplify_items(window.assembly, &window.parts, is_top)?;
        }
        Ok(())
    }

    /// Bring the refusal, the envelopes, and the view up to date with the inputs.
    fn solve_simplify(&mut self) -> Result<(), String> {
        let Some(mut window) = self.frame.simplify.take() else {
            return Ok(());
        };
        let refusal = match self.simplify_limits(&window) {
            Ok(limits) => {
                window.limits = limits;
                window.find_refusal()
            }
            // The last good sizes stay in the view while the user types.
            Err(reason) => Err(reason),
        };
        window.refusal = refusal.err().unwrap_or_default();
        let envelopes = self.envelopes_of(&window);
        let (assembly, veiled) = (window.assembly, window.veiled());
        let envelopes = envelopes.map(|found| window.envelopes = found);
        self.frame.simplify = Some(window);
        envelopes?;
        self.veil_in_view(assembly, veiled)
    }

    fn simplify_limits(&self, window: &SimplifyWindow) -> Result<Limits, String> {
        let draft = &window.draft;
        let mut limits = Limits::default();
        if draft.by_size {
            limits.max_diagonal = Some(self.positive_simplify_size(
                window.assembly,
                "Max. Diagonal",
                &draft.max_diagonal,
            )?);
        }
        for (index, (filter, (_, field))) in draft.details.iter().zip(SIMPLIFY_DETAILS).enumerate()
        {
            if filter.rule == GuiDetailRule::Range {
                limits.details[index] =
                    Some(self.positive_simplify_size(window.assembly, field, &filter.max)?);
            }
        }
        Ok(limits)
    }

    fn positive_simplify_size(
        &self,
        assembly: DocumentId,
        field: &str,
        text: &str,
    ) -> Result<f64, String> {
        let value = self
            .workspace
            .assembly_quantity(assembly, text, "mm")
            .map_err(|cause| format!("{field}: {cause}"))?;
        if value > 0.0 {
            Ok(value)
        } else {
            Err(format!(
                "{field} {text:?}: expected a size of more than zero"
            ))
        }
    }

    fn veil_in_view(
        &mut self,
        assembly: DocumentId,
        veiled: BTreeSet<Vec<u64>>,
    ) -> Result<(), String> {
        if self.workspace.veil_components(assembly, veiled) {
            // The document has the same generation, thus the view must be told to build again.
            self.frame.last_scene_stamp = None;
            let _ = self.sync_display_from_workspace()?;
        }
        Ok(())
    }

    /// The parts come back in the view. The status text stays, as after each other selection.
    fn end_simplify(&mut self) -> Result<(), String> {
        match self.frame.simplify.take() {
            Some(window) => self.veil_in_view(window.assembly, BTreeSet::new()),
            None => Ok(()),
        }
    }

    /// Escape and Cancel change nothing; false when neither the window nor its message is open.
    pub(super) fn close_simplify(&mut self) -> bool {
        let had_message = std::mem::take(&mut self.frame.simplify_memory.needs_file);
        let was_open = self.frame.simplify.is_some();
        if let Err(reason) = self.end_simplify() {
            self.status_message = reason;
        }
        had_message || was_open
    }

    fn simplify_in_front(&self) -> Option<&SimplifyWindow> {
        let front = self.workspace.active_document_id();
        let window = self.frame.simplify.as_ref();
        window.filter(|window| Some(window.assembly) == front)
    }

    /// True while a click in the view or in the browser excludes a part.
    pub(super) fn takes_simplify_items(&self) -> bool {
        self.simplify_in_front()
            .is_some_and(|it| it.draft.picks_parts)
    }

    pub(super) fn apply_simplify(&self, commands: &mut GuiCommandState) {
        commands.simplify_needs_file = self.frame.simplify_memory.needs_file;
        if let Some(window) = self.simplify_in_front() {
            commands.simplify_window = Some(window.shown());
            self.draw_envelopes(window, commands);
        }
    }
}

fn initial_simplify_draft(file: &Path, saved_sections: Option<[bool; 6]>) -> GuiSimplifyDraft {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let folder = file.parent().unwrap_or(Path::new("")).to_string_lossy();
    let mut draft = GuiSimplifyDraft::new(&format!("{stem}_Simplified"), &folder);
    draft.sections = saved_sections.unwrap_or(draft.sections);
    draft
}
