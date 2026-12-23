// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Command Bar widget with rolling transcript, prompt pills, and ranked autocomplete (ADR-0037).
pub mod types;

use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAuthoringContext, GuiCommandBarAction, GuiCommandState, GuiShellAction};
use imgui::{Key, StyleColor, Ui};
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING};
use oblikovati_command_core::{CommandContext, CommandSeverity, CommandVocabulary};

const COMMAND_BAR_TITLE: &str = "Command Bar";
const MAX_COMPLETIONS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletionRow {
    canonical: &'static str,
    context: &'static str,
    summary: &'static str,
}

/// Dockable Command Bar window registered with the GUI dock lifecycle.
pub(crate) struct CommandBarPanel {
    open: DockableState,
    input: String,
    history_cursor: Option<usize>,
    completions: Vec<CompletionRow>,
    completion_index: usize,
    comp_for_input: String,
    transcript_expanded: bool,
    last_line_count: usize,
    focus_input_next: bool,
    consumed_focus_seq: u64,
    consumed_seed_seq: u64,
    consumed_toggle_seq: u64,
    consumed_action_seq: u64,
    had_keyboard: bool,
}

impl Default for CommandBarPanel {
    fn default() -> Self {
        Self {
            open: DockableState::default(),
            input: String::new(),
            history_cursor: None,
            completions: Vec::new(),
            completion_index: 0,
            comp_for_input: String::new(),
            transcript_expanded: true,
            last_line_count: 0,
            focus_input_next: false,
            consumed_focus_seq: 0,
            consumed_seed_seq: 0,
            consumed_toggle_seq: 0,
            consumed_action_seq: 0,
            had_keyboard: false,
        }
    }
}

impl DockableWindow for CommandBarPanel {}

impl CommandBarPanel {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(COMMAND_BAR_TITLE, &self.open)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_open()
    }

    pub(crate) fn open(&mut self) {
        self.open.set_open(true);
        self.focus_input_next = true;
    }

    pub(crate) fn set_open(&mut self, open: bool) {
        if open && !self.open.is_open() {
            self.focus_input_next = true;
        }
        self.open.set_open(open);
    }

    pub(crate) fn toggle(&mut self) {
        let next = !self.open.is_open();
        self.set_open(next);
    }

    pub(crate) fn had_keyboard(&self) -> bool {
        self.had_keyboard
    }

    /// Inject a one-shot owner-dispatched GUI action before `open_drafts` runs.
    pub(crate) fn consume_pending_action(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some((seq, action)) = &state.command_bar.pending_action else {
            return;
        };
        if *seq <= self.consumed_action_seq {
            return;
        }
        self.consumed_action_seq = *seq;
        actions.push((**action).clone());
    }

    /// Handle Ctrl+9 toggle, owner focus/seed handoffs, and draw the dockable Command Bar.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.had_keyboard = false;
        self.sync_owner_signals(ui, state);
        if !self.open.is_open() {
            return;
        }
        let mut open = self.open.is_open();
        let display = ui.io().display_size;
        let width = (display[0] * 0.65).clamp(420., 960.);
        let height = if self.transcript_expanded { 188. } else { 76. };
        crate::widget_abi::window_size(ui, [width, height], imgui::Condition::FirstUseEver);
        crate::widget_abi::window_position(
            ui,
            [
                (display[0] - width) * 0.5,
                (display[1] - height - 30.).max(40.),
            ],
            imgui::Condition::FirstUseEver,
        );
        Self::dockable_window(ui, COMMAND_BAR_TITLE, &mut open)
            .build(|| self.draw_contents(ui, state, actions));
        self.open.set_open(open);
    }

    fn sync_owner_signals(&mut self, ui: &Ui, state: &GuiCommandState) {
        let ctrl9 = ui.io().key_ctrl
            && !ui.io().key_alt
            && !ui.io().key_shift
            && ui.is_key_pressed_no_repeat(Key::Alpha9);
        if ctrl9 {
            self.toggle();
        }
        if state.command_bar.toggle_request_seq > self.consumed_toggle_seq {
            self.consumed_toggle_seq = state.command_bar.toggle_request_seq;
            self.toggle();
        }
        if let Some((seq, seed)) = &state.command_bar.type_seed
            && *seq > self.consumed_seed_seq
        {
            self.consumed_seed_seq = *seq;
            self.open.set_open(true);
            self.input.push_str(seed);
            self.focus_input_next = true;
            self.history_cursor = None;
        }
        if state.command_bar.focus_request_seq > self.consumed_focus_seq {
            self.consumed_focus_seq = state.command_bar.focus_request_seq;
            if self.open.is_open() {
                self.focus_input_next = true;
            }
        }
    }

    fn draw_contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_header_row(ui, state, actions);
        if self.transcript_expanded {
            self.draw_transcript(ui, state);
        }
        self.refresh_completions(state);
        self.draw_completions(ui, actions);
        self.draw_input_row(ui, state, actions);
    }

    fn draw_header_row(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let prompt = if state.command_bar.prompt.is_empty() {
            "Command:"
        } else {
            state.command_bar.prompt.as_str()
        };
        ui.plain_text(prompt);
        if !state.command_bar.active_chord_prefix.is_empty() {
            ui.same_line();
            let badge = format!("[Chord: {}]", state.command_bar.active_chord_prefix);
            let _color = crate::widget_abi::push_style_color(
                ui,
                StyleColor::Text,
                ui.style_color(StyleColor::NavHighlight),
            );
            ui.plain_text(&badge);
        }
        for (idx, option) in state.command_bar.options.iter().enumerate() {
            ui.same_line();
            if ui.small_button(format!("{option}##cmd-opt-{idx}")) {
                actions.push(GuiShellAction::CommandBar(
                    GuiCommandBarAction::SelectOption(option.clone()),
                ));
                self.focus_input_next = true;
            }
        }
        let toggle_label = if self.transcript_expanded {
            "Compact##cmd-toggle-transcript"
        } else {
            "History##cmd-toggle-transcript"
        };
        ui.same_line();
        if ui.small_button(toggle_label) {
            self.transcript_expanded = !self.transcript_expanded;
        }
        ui.same_line();
        if ui.small_button("Clear##cmd-clear") {
            actions.push(GuiShellAction::CommandBar(GuiCommandBarAction::Clear));
        }
    }

    fn draw_transcript(&mut self, ui: &Ui, state: &GuiCommandState) {
        let comp_rows = self.completions.len().min(MAX_COMPLETIONS) as f32;
        let reserve = 32. + comp_rows * 19.;
        let avail = (ui.content_region_avail()[1] - reserve).max(36.);
        let lines = &state.command_bar.lines;
        let grew = lines.len() > self.last_line_count;
        self.last_line_count = lines.len();
        ui.child_window("##cmd-bar-transcript")
            .size([0., avail])
            .border(true)
            .build(|| {
                if lines.is_empty() {
                    ui.text_disabled("Type a command (e.g. LINE, EXTRUDE, SURFSKIN, HELP)...");
                }
                for line in lines {
                    let _color = severity_color(ui, line.severity).map(|rgba| {
                        crate::widget_abi::push_style_color(ui, StyleColor::Text, rgba)
                    });
                    ui.plain_text_wrapped(&line.text);
                }
                if grew {
                    ui.set_scroll_here_y_with_ratio(1.0);
                }
            });
    }

    fn refresh_completions(&mut self, state: &GuiCommandState) {
        if !state.command_bar.prompt.is_empty() || self.input.contains(' ') {
            self.completions.clear();
            self.comp_for_input.clear();
            self.completion_index = 0;
            return;
        }
        if self.input == self.comp_for_input {
            return;
        }
        self.comp_for_input = self.input.clone();
        self.completion_index = 0;
        let ctx = active_command_context(state);
        self.completions = CommandVocabulary::default_vocabulary()
            .completions(&self.input, Some(ctx))
            .into_iter()
            .take(MAX_COMPLETIONS)
            .map(|spec| CompletionRow {
                canonical: spec.canonical,
                context: spec.context.label(),
                summary: spec.summary,
            })
            .collect();
    }

    fn draw_completions(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if self.completions.is_empty() {
            return;
        }
        let mut clicked: Option<&'static str> = None;
        for (idx, row) in self.completions.iter().enumerate() {
            let selected = idx == self.completion_index;
            let label = format!(
                "{} [{}] — {}##cmd-comp-{idx}",
                row.canonical, row.context, row.summary
            );
            if ui.choice_row_config(label).selected(selected).build() {
                clicked = Some(row.canonical);
            }
        }
        if let Some(canonical) = clicked {
            self.submit_line(canonical.to_owned(), actions);
        }
    }

    fn draw_input_row(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.focus_input_next) {
            ui.set_keyboard_focus_here();
        }
        ui.set_next_item_width(-1.);
        let entered = ui
            .input_text("##cmd-bar-input", &mut self.input)
            .hint("Enter command, alias, or coordinate...")
            .enter_returns_true(true)
            .build();
        let active = ui.is_item_active() || ui.is_item_focused();
        self.had_keyboard = active;
        if active {
            self.handle_input_keys(ui, state, actions);
        }
        if entered {
            let line = std::mem::take(&mut self.input);
            self.submit_line(line, actions);
        }
    }

    fn handle_input_keys(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.is_key_pressed_no_repeat(Key::Tab) && !self.completions.is_empty() {
            let idx = self.completion_index.min(self.completions.len() - 1);
            self.input = self.completions[idx].canonical.to_owned();
            self.comp_for_input = self.input.clone();
            self.focus_input_next = true;
            return;
        }
        if ui.is_key_pressed_no_repeat(Key::UpArrow) {
            self.navigate_up(&state.command_bar.history);
            return;
        }
        if ui.is_key_pressed_no_repeat(Key::DownArrow) {
            self.navigate_down(&state.command_bar.history);
            return;
        }
        if ui.is_key_pressed_no_repeat(Key::Space) {
            let trimmed = self.input.trim();
            if trimmed.is_empty() {
                self.submit_line(String::new(), actions);
                return;
            }
            if !state.command_bar.prompt.is_empty() && !trimmed.contains(' ') {
                let token = trimmed.to_owned();
                self.submit_line(token, actions);
                return;
            }
        }
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            if !self.input.is_empty() {
                self.input.clear();
                self.completions.clear();
                self.history_cursor = None;
            } else {
                actions.push(GuiShellAction::CommandBar(GuiCommandBarAction::Cancel));
            }
            self.focus_input_next = true;
        }
    }

    fn navigate_up(&mut self, history: &[String]) {
        if !self.completions.is_empty() {
            if self.completion_index == 0 {
                self.completion_index = self.completions.len() - 1;
            } else {
                self.completion_index -= 1;
            }
            return;
        }
        if history.is_empty() {
            return;
        }
        let next = match self.history_cursor {
            None => history.len() - 1,
            Some(0) => 0,
            Some(idx) => idx - 1,
        };
        self.history_cursor = Some(next);
        self.input = history[next].clone();
    }

    fn navigate_down(&mut self, history: &[String]) {
        if !self.completions.is_empty() {
            self.completion_index = (self.completion_index + 1) % self.completions.len();
            return;
        }
        let Some(idx) = self.history_cursor else {
            return;
        };
        if idx + 1 >= history.len() {
            self.history_cursor = None;
            self.input.clear();
        } else {
            self.history_cursor = Some(idx + 1);
            self.input = history[idx + 1].clone();
        }
    }

    fn submit_line(&mut self, line: String, actions: &mut Vec<GuiShellAction>) {
        self.input.clear();
        self.completions.clear();
        self.comp_for_input.clear();
        self.completion_index = 0;
        self.history_cursor = None;
        self.focus_input_next = true;
        actions.push(GuiShellAction::CommandBar(GuiCommandBarAction::Submit(
            line,
        )));
    }
}

fn active_command_context(state: &GuiCommandState) -> CommandContext {
    match state.authoring {
        GuiAuthoringContext::Sketch => CommandContext::Sketch2D,
        GuiAuthoringContext::Part => {
            if state.active_spatial_sketch.is_some() {
                CommandContext::Sketch3D
            } else {
                CommandContext::Part
            }
        }
        _ => match state.document_type {
            Some(DOCUMENT_ASSEMBLY) => CommandContext::Assembly,
            Some(DOCUMENT_DRAWING) => CommandContext::Drawing,
            _ => CommandContext::Global,
        },
    }
}

fn severity_color(ui: &Ui, severity: CommandSeverity) -> Option<[f32; 4]> {
    match severity {
        CommandSeverity::Info => None,
        CommandSeverity::Echo => Some(ui.style_color(StyleColor::TextDisabled)),
        CommandSeverity::Prompt => Some(ui.style_color(StyleColor::NavHighlight)),
        CommandSeverity::Warning => Some([0.96, 0.72, 0.22, 1.0]),
        CommandSeverity::Error => Some([0.95, 0.36, 0.36, 1.0]),
    }
}

#[cfg(test)]
mod tests;
