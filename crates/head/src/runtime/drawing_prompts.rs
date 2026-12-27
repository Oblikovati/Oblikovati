// SPDX-License-Identifier: GPL-2.0-only
//! Questions of the drawing commands, and what each answer does (#4434).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{DrawingPanelKind, GuiDrawingPrompt};
use oblikovati_workspace::DocumentFiles;

/// The open question, and what the panel had when it opened.
#[derive(Default)]
pub(super) struct DrawingPromptState {
    pub(super) shown: Option<GuiDrawingPrompt>,
    /// The orientation of the base view before the user changed it in the panel.
    orientation: Option<PanelValue>,
    /// The user agreed that the dependent views change too.
    approved: bool,
    /// The file dialog is open for the model of a base view.
    pub(super) chooses_model: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A drawing finds its model by the file, thus a model without a file stops a new base view.
    pub(super) fn ask_to_save_model(
        &mut self,
        kind: DrawingPanelKind,
        mode: ToolLaunchMode,
    ) -> bool {
        if kind != DrawingPanelKind::BaseView || mode != ToolLaunchMode::Create {
            return false;
        }
        let unsaved = self.workspace.unsaved_model_of_base_view();
        let document = unsaved.and_then(|id| self.workspace.documents().get(&id));
        let Some(model) = document.map(|document| document.display_name().to_owned()) else {
            return false;
        };
        self.status_message = format!("Save {model} before you place a view of it");
        self.frame.drawing_prompt.shown = Some(GuiDrawingPrompt::SaveSource { model });
        true
    }

    /// Keep the orientation that the edited view has now, to see a change of it.
    pub(super) fn note_view_orientation(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values());
        self.frame.drawing_prompt = DrawingPromptState {
            orientation: values.and_then(|mut values| values.remove("orientation")),
            ..Default::default()
        };
    }

    /// Ask before OK turns a view that gives its orientation to other views.
    pub(super) fn ask_about_dependent_views(&mut self) -> bool {
        if std::mem::take(&mut self.frame.drawing_prompt.approved) {
            return false;
        }
        let views = self.views_that_turn();
        if views.is_empty() {
            return false;
        }
        self.frame.drawing_prompt.shown = Some(GuiDrawingPrompt::DependentViews { views });
        true
    }

    fn views_that_turn(&self) -> Vec<String> {
        let tool = self.workspace.repl().active_tool();
        let edited = tool.filter(|tool| tool.command_id() == "Drawing.BaseView");
        let Some((tool, ToolLaunchMode::Edit { target_id })) =
            edited.map(|tool| (tool, tool.launch_mode()))
        else {
            return Vec::new();
        };
        let before = self.frame.drawing_prompt.orientation.as_ref();
        if tool.commit_values().get("orientation") == before {
            return Vec::new();
        }
        let listed = self.workspace.active_drawing_views().unwrap_or_default();
        let edited = listed.iter().find(|view| view.ordinal == target_id.raw());
        edited.map_or_else(Vec::new, |view| self.views_below(&view.name))
    }

    /// All views that hang from a view, also through other views.
    fn views_below(&self, name: &str) -> Vec<String> {
        let drawing = self.frame.projection.drawing();
        let sheet = drawing.and_then(|drawing| drawing.sheets().get(drawing.active_sheet()));
        let views = sheet.map_or(&[][..], |sheet| &sheet.views);
        let mut found = vec![name.to_owned()];
        let mut next = 0;
        while next < found.len() {
            let parent = found[next].clone();
            let children = views.iter().filter(|view| {
                view.parent_view.as_ref() == Some(&parent) && !found.contains(&view.name)
            });
            let children: Vec<_> = children.map(|view| view.name.clone()).collect();
            found.extend(children);
            next += 1;
        }
        found.split_off(1)
    }

    pub(super) fn answer_drawing_prompt(&mut self, accepted: bool) -> Result<(), String> {
        let shown = self.frame.drawing_prompt.shown.take();
        let shown = shown.ok_or("Drawing: expected an open question, got none")?;
        if !accepted {
            self.status_message = "Ready".into();
            return Ok(());
        }
        match shown {
            GuiDrawingPrompt::SaveSource { model } => self.save_base_view_source(&model),
            GuiDrawingPrompt::DependentViews { .. } => {
                self.frame.drawing_prompt.approved = true;
                self.commit_panel_tool(false);
                Ok(())
            }
        }
    }

    fn save_base_view_source(&mut self, model: &str) -> Result<(), String> {
        let id = self
            .workspace
            .unsaved_model_of_base_view()
            .ok_or_else(|| format!("{model}: expected a model without a file"))?;
        self.save_or_prompt_save_as(id)
    }

    /// The Browse button of a base view opens the file dialog; `false` for each other field.
    pub(super) fn browse_for_model(&mut self, field: &str) -> bool {
        let tool = self.workspace.repl().active_tool();
        let is_base = tool.is_some_and(|tool| tool.command_id() == "Drawing.BaseView");
        let browses = is_base && field == "browse";
        self.frame.drawing_prompt.chooses_model |= browses;
        browses
    }

    /// The file of the dialog goes to the panel of the base view.
    pub(super) fn give_model_file(&mut self, file: &str) -> Result<(), String> {
        self.frame.drawing_prompt.chooses_model = false;
        let file = std::path::Path::new(file);
        let given = self
            .workspace
            .give_model_to_base_view(file, &self.version, &mut self.guids);
        let given = given.map_err(|cause| format!("model file {file:?}: {cause}"))?;
        self.show_panel_after(given);
        Ok(())
    }

    /// Escape answers an open question with Cancel; `false` when no question is open.
    pub(super) fn cancel_drawing_prompt(&mut self) -> bool {
        self.frame.drawing_prompt.shown.take().is_some()
    }
}

#[cfg(test)]
#[path = "tests/drawing_prompts_tests.rs"]
mod tests;
