// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the File Names stage, and why the user cannot continue.

use super::{
    CopyWindow,
    names::{NameFacts, RowFacts, expanded, free_name, require_file_name},
};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiCopyFile, GuiCopyKind, GuiCopyStatus};
use oblikovati_workspace::DocumentFiles;
use std::path::PathBuf;

/// The assembly or a new component file.
#[derive(Clone, Debug)]
pub(super) struct Output {
    pub(super) document: DocumentId,
    pub(super) source: PathBuf,
    pub(super) name: String,
    pub(super) display: String,
    pub(super) is_new: bool,
}

impl Output {
    /// The new file is in the folder of its source.
    pub(super) fn path(&self) -> PathBuf {
        let extension = self.source.extension().unwrap_or_default();
        let extension = extension.to_string_lossy();
        self.source
            .with_file_name(format!("{}.{extension}", self.name))
    }

    fn stem(&self) -> String {
        let stem = self.source.file_stem().unwrap_or_default();
        stem.to_string_lossy().into_owned()
    }

    pub(super) fn shown(&self) -> GuiCopyFile {
        let new = |text: &str| if self.is_new { text } else { "" }.to_owned();
        GuiCopyFile {
            source: self.stem(),
            output: self.name.clone(),
            display: self.display.clone(),
            location: new("Source Path"),
            status: new("New File"),
        }
    }
}

/// What the window shows after each change.
#[derive(Clone, Debug, Default)]
pub(super) struct Outputs {
    /// The assembly is the first one.
    pub(super) rows: Vec<Output>,
    pub(super) can_increment: bool,
    pub(super) refusal: String,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn solve_copies(&mut self) {
        let Some(window) = self.frame.copies.take() else {
            return;
        };
        let outputs = self
            .copy_outputs(&window)
            .unwrap_or_else(|refusal| Outputs {
                refusal,
                ..Outputs::default()
            });
        self.frame.copies = Some(CopyWindow { outputs, ..window });
    }

    fn copy_outputs(&mut self, window: &CopyWindow) -> Result<Outputs, String> {
        self.require_free_mirror(window)?;
        let mut found = Outputs::default();
        let assembly = self.output_of(window.assembly, window.draft.new_assembly)?;
        let facts = NameFacts {
            assembly: assembly.stem(),
            project: self.workspace.project().name().to_owned(),
            date: oblikovati_gui::utc_date(std::time::SystemTime::now()),
        };
        found.rows.push(assembly);
        for row in &window.rows {
            let is_listed = found.rows.iter().any(|it| it.document == row.document);
            if row.status == GuiCopyStatus::NewFile && !is_listed {
                self.require_source(window, row.document)?;
                found.rows.push(self.output_of(row.document, true)?);
            }
        }
        self.name_outputs(window, &facts, &mut found)?;
        Ok(found)
    }

    fn require_free_mirror(&self, window: &CopyWindow) -> Result<(), String> {
        if window.kind != GuiCopyKind::Mirror || !window.draft.relationships {
            return Ok(());
        }
        let chosen: Vec<u64> = window.included().map(|row| row.id).collect();
        let related = self
            .workspace
            .relationships_between(window.assembly, &chosen);
        let related = related.map_err(|cause| cause.to_string())?;
        if related.is_empty() {
            return Ok(());
        }
        Err(format!(
            "{}: a mirrored component has other faces, and this relationship cannot follow them. \
             Clear Mirror Relationships.",
            related.join(", ")
        ))
    }

    fn require_source(&self, window: &CopyWindow, id: DocumentId) -> Result<(), String> {
        let document = self.workspace.document(id);
        let is_assembly = document.is_some_and(|it| it.as_assembly().is_some());
        if window.kind == GuiCopyKind::Mirror && is_assembly {
            let name = document.map_or("", |it| it.display_name());
            return Err(format!(
                "{name}: expected a part for Mirror to New File, got an assembly. Use Reuse."
            ));
        }
        Ok(())
    }

    fn output_of(&self, id: DocumentId, is_new: bool) -> Result<Output, String> {
        let document = self
            .workspace
            .document(id)
            .ok_or_else(|| format!("document {id}: expected it open"))?;
        let display = document.display_name().to_owned();
        let path = document.path().map(PathBuf::from);
        if path.is_none() && is_new {
            return Err(format!(
                "{display}: expected a saved source for a new file. Save it, or use Reuse."
            ));
        }
        let source = path.unwrap_or_else(|| PathBuf::from(&display));
        let name = source
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(Output {
            document: id,
            source,
            name,
            display,
            is_new,
        })
    }

    fn name_outputs(
        &mut self,
        window: &CopyWindow,
        facts: &NameFacts,
        found: &mut Outputs,
    ) -> Result<(), String> {
        let (mut names, mut displays) = (Vec::new(), Vec::new());
        let new_rows = found.rows.iter_mut().filter(|row| row.is_new);
        for (index, row) in new_rows.enumerate() {
            let exists = self.name_one_output(
                &window.draft,
                facts,
                index + 1,
                row,
                &mut names,
                &mut displays,
            )?;
            found.can_increment |= exists;
            if exists && !window.draft.increment && found.refusal.is_empty() {
                found.refusal = name_in_use(row);
            }
        }
        Ok(())
    }

    fn name_one_output(
        &mut self,
        draft: &oblikovati_gui::GuiCopyDraft,
        facts: &NameFacts,
        ordinal: usize,
        row: &mut Output,
        names: &mut Vec<String>,
        displays: &mut Vec<String>,
    ) -> Result<bool, String> {
        let source = row.stem();
        let mut of_row = RowFacts::unnamed(&source, ordinal);
        let wanted = expanded(&draft.file_rule, facts, of_row);
        let exists = self.name_file(row, &wanted, names, draft.increment)?;
        names.push(row.name.clone());
        of_row.file = &row.name;
        let shown = expanded(&draft.display_rule, facts, of_row);
        row.display = free_name(&shown, |name| is_in(displays, name));
        displays.push(row.display.clone());
        Ok(exists)
    }

    /// Give a row its file name, and tell if the first name that is free in the window is in use
    /// on the disk or in an open document.
    fn name_file(
        &mut self,
        row: &mut Output,
        wanted: &str,
        names: &[String],
        increments: bool,
    ) -> Result<bool, String> {
        require_file_name(wanted)?;
        row.name = free_name(wanted, |name| is_in(names, name));
        let exists = self.name_exists(row)?;
        if exists && increments {
            row.name = self.next_free_name(row, wanted, names)?;
        }
        Ok(exists)
    }

    fn next_free_name(
        &mut self,
        row: &Output,
        wanted: &str,
        names: &[String],
    ) -> Result<String, String> {
        for number in 1_u64.. {
            let next = Output {
                name: format!("{wanted}{number}"),
                ..row.clone()
            };
            if !is_in(names, &next.name) && !self.name_exists(&next)? {
                return Ok(next.name);
            }
        }
        Err(format!("{wanted}: expected a free number"))
    }

    /// Two open documents with one name are the same component for the assembly.
    fn name_exists(&mut self, row: &Output) -> Result<bool, String> {
        if row.name.is_empty() {
            return Ok(false);
        }
        let is_open = self.require_no_document(&row.name).is_err();
        let has_file = self.workspace.has_file(&row.path());
        Ok(is_open || has_file.map_err(|cause| cause.to_string())?)
    }
}

fn is_in(names: &[String], name: &str) -> bool {
    names.iter().any(|known| known.eq_ignore_ascii_case(name))
}

fn name_in_use(row: &Output) -> String {
    let path = row.path();
    let path = path.display();
    format!("{path}: this name is in use. Select Increment.")
}
