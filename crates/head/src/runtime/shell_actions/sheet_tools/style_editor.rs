// SPDX-License-Identifier: GPL-2.0-only
//! The Style and Standard Editor of the drawing in front, and the style of the selected dimension
//! (#4434).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiDimensionStyles, GuiStyleEditor, GuiStyleEditorAction as Action};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

/// The style that the editor shows, with the values that are not saved.
#[derive(Default)]
pub(super) struct StyleEditing {
    selected: String,
    edits: BTreeMap<String, PanelValue>,
    /// The styles that the editor showed before, for Back.
    trail: Vec<String>,
    new_style: Option<String>,
}

impl StyleEditing {
    fn of(selected: String) -> Self {
        Self {
            selected,
            ..Self::default()
        }
    }

    /// Show a different style; changes that are not saved must not go away without a word.
    fn show(&mut self, style: String) -> Result<(), String> {
        if !self.edits.is_empty() {
            let (own, expected) = (&self.selected, "Save or Reset first");
            return Err(format!("Style {own:?} has changes: expected {expected}"));
        }
        if self.selected != style {
            self.trail
                .push(std::mem::replace(&mut self.selected, style));
        }
        Ok(())
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_style_editor(&mut self, dimension: &str) -> Result<(), String> {
        let expected = || format!("Edit Dimension Style: expected a dimension, got {dimension:?}");
        let style = self.workspace.style_of_dimension(dimension);
        let editing = StyleEditing::of(style.ok_or_else(expected)?);
        self.frame.sheet_tool.style_editing = Some(editing);
        self.status_message = "Style and Standard Editor".into();
        Ok(())
    }

    /// Close the editor without its changes; `false` when it is not open.
    pub(in crate::runtime) fn close_style_editor(&mut self) -> bool {
        let was_open = self.frame.sheet_tool.style_editing.take().is_some();
        if was_open {
            self.status_message = "Ready".into();
        }
        was_open
    }

    pub(in crate::runtime) fn style_editor_action(&mut self, action: &Action) {
        let done = match action {
            Action::Assign(style) => self.assign_style(style.as_deref()),
            Action::Create(name, in_standard) => self.create_style(name, *in_standard),
            Action::Save => self.save_style(),
            Action::SaveAndClose => {
                self.save_style()?;
                self.close_style_editor();
                Ok(())
            }
            Action::Close => {
                self.close_style_editor();
                Ok(())
            }
            other => self.change_style_page(other),
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn style_editing(&mut self) -> Result<&mut StyleEditing, String> {
        let editing = self.frame.sheet_tool.style_editing.as_mut();
        editing.ok_or_else(|| "Dimension Style: expected an open editor, got none".into())
    }

    /// The actions that change only what the editor shows.
    fn change_style_page(&mut self, action: &Action) -> Result<(), String> {
        if let Action::Set(field, value) = action {
            return self.set_style_value(field, value);
        }
        let suggested = self.suggested_style_name()?;
        let editing = self.style_editing()?;
        match action {
            Action::Select(name) => editing.show(name.clone())?,
            Action::Back => {
                if let Some(last) = editing.trail.last().cloned() {
                    editing.show(last)?;
                    editing.trail.truncate(editing.trail.len() - 2);
                }
            }
            Action::Reset => editing.edits.clear(),
            Action::AskName => editing.new_style = Some(suggested),
            _ => editing.new_style = None,
        }
        Ok(())
    }

    /// A value that the style refuses does not stay in the editor.
    fn set_style_value(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        let editing = self.style_editing()?;
        let mut edits = editing.edits.clone();
        edits.insert(field.to_owned(), value.clone());
        let style = editing.selected.clone();
        let pages = self.workspace.dimension_style_pages(&style, &edits);
        pages.map_err(|cause| cause.to_string())?;
        self.style_editing()?.edits = edits;
        Ok(())
    }

    fn save_style(&mut self) -> Result<(), String> {
        let editing = self.style_editing()?;
        if editing.edits.is_empty() {
            return Ok(());
        }
        let (style, edits) = (editing.selected.clone(), editing.edits.clone());
        let saved = self.workspace.save_dimension_style(&style, &edits);
        saved.map_err(|cause| cause.to_string())?;
        self.style_editing()?.edits.clear();
        self.status_message = format!("Saved style {style}");
        self.sync_display_from_workspace().map(drop)
    }

    /// The copy starts with the values that the editor shows, thus these must be saved first.
    fn create_style(&mut self, name: &str, in_standard: bool) -> Result<(), String> {
        let editing = self.style_editing()?;
        let source = editing.selected.clone();
        editing.new_style = None;
        editing.show(source.clone())?;
        let copied = self
            .workspace
            .copy_dimension_style(&source, name, in_standard);
        copied.map_err(|cause| cause.to_string())?;
        self.style_editing()?.show(name.trim().to_owned())
    }

    /// The first name of the form "Copy of …" that no style has.
    fn suggested_style_name(&self) -> Result<String, String> {
        let editing = self.frame.sheet_tool.style_editing.as_ref();
        let editing = editing.ok_or("Dimension Style: expected an open editor, got none")?;
        let styles = self.workspace.dimension_styles();
        let mut name = format!("Copy of {}", editing.selected);
        while styles.iter().any(|(own, _)| *own == name) {
            name = format!("Copy of {name}");
        }
        Ok(name)
    }

    fn assign_style(&mut self, style: Option<&str>) -> Result<(), String> {
        let dimension = self.frame.sheet_tool.selected_dimension.clone();
        let dimension = dimension.ok_or("Dimension Style: expected a selected dimension")?;
        let assigned = self.workspace.assign_dimension_style(&dimension, style);
        assigned.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }

    pub(in crate::runtime) fn shown_style_editor(&self) -> Option<GuiStyleEditor> {
        let editing = self.frame.sheet_tool.style_editing.as_ref()?;
        let pages = self
            .workspace
            .dimension_style_pages(&editing.selected, &editing.edits);
        // An undo can remove the style that the editor shows; the tree still offers the others.
        Some(GuiStyleEditor {
            styles: self.workspace.dimension_styles(),
            selected: editing.selected.clone(),
            pages: pages.unwrap_or_default(),
            changed: !editing.edits.is_empty(),
            can_go_back: !editing.trail.is_empty(),
            new_style: editing.new_style.clone(),
        })
    }

    /// The style list of the ribbon.
    pub(super) fn offered_styles(&self) -> GuiDimensionStyles {
        let mut names = self.workspace.dimension_style_names();
        if names.is_empty() {
            return GuiDimensionStyles::default();
        }
        let standard = names.remove(0);
        let selected = self.frame.sheet_tool.selected_dimension.as_deref();
        let own = selected.and_then(|name| self.workspace.style_of_dimension(name));
        GuiDimensionStyles {
            names,
            can_assign: own.is_some(),
            assigned: own.filter(|own| *own != standard),
        }
    }
}
