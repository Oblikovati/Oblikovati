// SPDX-License-Identifier: GPL-2.0-only
//! Docked `"Command"` window driven directly by `oblikovati_command_core::CommandRepl`
//! and `KeyboardRouter` (`BeginCommandTyping`), replacing the sketch-only `CommandAliasBox`.

use super::DeclarativeGuiEvent;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{InputTextCallback, InputTextCallbackHandler, Key, StyleColor, TextCallbackData, Ui};
use oblikovati_command_core::{CommandRepl, CommandSeverity, RouteDecision};

/// Canonical docked title & stable ImGui ID for the declarative Command Window.
pub const DECLARATIVE_COMMAND_WINDOW_TITLE: &str = "Command###declarative-command-window";
const MAX_AUTOCOMPLETE_ROWS: usize = 8;

/// Docked `"Command"` window backed by [`CommandRepl`] and [`oblikovati_command_core::KeyboardRouter`].
pub struct DeclarativeCommandWindow {
    open: DockableState,
    input: String,
    history_cursor: Option<usize>,
    autocomplete: Vec<String>,
    autocomplete_index: usize,
    autocomplete_for: String,
    focus_input_next: bool,
    cursor_to_end: bool,
    had_keyboard: bool,
    last_scrollback_len: usize,
}

impl Default for DeclarativeCommandWindow {
    fn default() -> Self {
        let open = DockableState::default();
        open.set_open(true);
        Self {
            open,
            input: String::new(),
            history_cursor: None,
            autocomplete: Vec::new(),
            autocomplete_index: 0,
            autocomplete_for: String::new(),
            focus_input_next: false,
            cursor_to_end: false,
            had_keyboard: false,
            last_scrollback_len: 0,
        }
    }
}

impl DockableWindow for DeclarativeCommandWindow {}

impl DeclarativeCommandWindow {
    /// Register this dockable window with [`DockRegistry`].
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DECLARATIVE_COMMAND_WINDOW_TITLE, &self.open)
    }

    /// Return whether the docked Command Window is open.
    ///
    /// # Example
    /// ```ignore
    /// assert!(DeclarativeCommandWindow::default().is_open());
    /// ```
    pub fn is_open(&self) -> bool {
        self.open.is_open()
    }

    /// Show or hide the Command Window, focusing input when reopening.
    ///
    /// # Example
    /// ```ignore
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.set_open(false);
    /// ```
    pub fn set_open(&mut self, open: bool) {
        if open && !self.open.is_open() {
            self.focus_input_next = true;
        }
        self.open.set_open(open);
    }

    /// Return the current text in the command input buffer.
    ///
    /// # Example
    /// ```ignore
    /// assert!(DeclarativeCommandWindow::default().input().is_empty());
    /// ```
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Replace the command input buffer text.
    ///
    /// # Example
    /// ```ignore
    /// cmd.set_input("EXTRUDE");
    /// ```
    pub fn set_input(&mut self, value: impl Into<String>) {
        self.input = value.into();
    }

    /// Return whether the command input held keyboard focus on the last frame.
    ///
    /// # Example
    /// ```ignore
    /// assert!(!DeclarativeCommandWindow::default().had_keyboard());
    /// ```
    pub fn had_keyboard(&self) -> bool {
        self.had_keyboard
    }

    /// Return whether keyboard focus is queued for the next frame.
    ///
    /// # Example
    /// ```ignore
    /// assert!(!DeclarativeCommandWindow::default().focus_requested());
    /// ```
    pub fn focus_requested(&self) -> bool {
        self.focus_input_next
    }

    /// Append one character typed during the focus-handoff frame before ImGui activates input.
    ///
    /// # Example
    /// ```ignore
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.push_input_char('e');
    /// assert_eq!(cmd.input(), "e");
    /// ```
    pub fn push_input_char(&mut self, ch: char) {
        self.input.push(ch);
        self.history_cursor = None;
        self.focus_input_next = true;
        self.cursor_to_end = true;
    }

    /// Keep keyboard focus in the Command Window input on the next frame when open.
    ///
    /// # Example
    /// ```ignore
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.request_focus();
    /// assert!(cmd.focus_requested());
    /// ```
    pub fn request_focus(&mut self) {
        if self.open.is_open() {
            self.focus_input_next = true;
        }
    }

    /// Apply a [`RouteDecision::BeginCommandTyping`] emitted by `KeyboardRouter`,
    /// opening, focusing, and seeding the Command Window input buffer.
    ///
    /// # Example
    /// ```ignore
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// assert!(cmd.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('l') }));
    /// ```
    pub fn apply_route_decision(&mut self, decision: &RouteDecision) -> bool {
        let RouteDecision::BeginCommandTyping { seed } = decision else {
            return false;
        };
        self.open.set_open(true);
        if let Some(ch) = seed {
            self.input.push(*ch);
            self.cursor_to_end = true;
        }
        self.history_cursor = None;
        self.focus_input_next = true;
        true
    }

    /// Recall the previous command in `repl.scrollback().history()` (Up arrow).
    ///
    /// # Example
    /// ```ignore
    /// cmd.recall_history_up(&repl);
    /// ```
    pub fn recall_history_up(&mut self, repl: &CommandRepl) {
        let history = repl.scrollback().history();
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

    /// Recall the next command in `repl.scrollback().history()` (Down arrow).
    ///
    /// # Example
    /// ```ignore
    /// cmd.recall_history_down(&repl);
    /// ```
    pub fn recall_history_down(&mut self, repl: &CommandRepl) {
        let history = repl.scrollback().history();
        let Some(idx) = self.history_cursor else {
            return;
        };
        if idx + 1 >= history.len() {
            self.history_cursor = None;
            self.input.clear();
            return;
        }
        self.history_cursor = Some(idx + 1);
        self.input = history[idx + 1].clone();
    }

    /// Refresh autocomplete suggestions from [`CommandRepl::autocomplete`].
    ///
    /// # Example
    /// ```ignore
    /// let suggestions = cmd.refresh_autocomplete(&repl);
    /// ```
    pub fn refresh_autocomplete(&mut self, repl: &CommandRepl) -> &[String] {
        if repl.active_tool().is_some() || self.input.trim().is_empty() || self.input.contains(' ')
        {
            self.clear_autocomplete();
            return &self.autocomplete;
        }
        if self.input != self.autocomplete_for {
            self.autocomplete_for = self.input.clone();
            self.autocomplete_index = 0;
            self.autocomplete = repl
                .autocomplete(&self.input)
                .into_iter()
                .take(MAX_AUTOCOMPLETE_ROWS)
                .collect();
        }
        &self.autocomplete
    }

    /// Handle `Escape`: clear pending input first, otherwise emit [`DeclarativeGuiEvent::EscapeCommandLine`]
    /// and restore focus to the Command Window.
    ///
    /// # Example
    /// ```ignore
    /// cmd.handle_escape(&mut events);
    /// ```
    pub fn handle_escape(&mut self, events: &mut Vec<DeclarativeGuiEvent>) {
        if !self.input.is_empty() {
            self.input.clear();
            self.clear_autocomplete();
            self.history_cursor = None;
        } else {
            events.push(DeclarativeGuiEvent::EscapeCommandLine);
        }
        self.focus_input_next = true;
    }

    /// Submit the current input buffer and emit [`DeclarativeGuiEvent::SubmitCommandLine`].
    ///
    /// # Example
    /// ```ignore
    /// cmd.set_input("EXTRUDE");
    /// cmd.submit_current(&mut events);
    /// ```
    pub fn submit_current(&mut self, events: &mut Vec<DeclarativeGuiEvent>) {
        let line = std::mem::take(&mut self.input);
        self.clear_autocomplete();
        self.history_cursor = None;
        self.focus_input_next = true;
        events.push(DeclarativeGuiEvent::SubmitCommandLine(line));
    }

    /// Draw the docked `"Command"` window inside an active ImGui frame.
    ///
    /// # Example
    /// ```ignore
    /// cmd.draw(ui, &repl, &mut events);
    /// ```
    pub fn draw(&mut self, ui: &Ui, repl: &CommandRepl, events: &mut Vec<DeclarativeGuiEvent>) {
        self.had_keyboard = false;
        if !self.open.is_open() {
            return;
        }
        let mut open = true;
        let width = (ui.io().display_size[0] * 0.65).clamp(420., 960.);
        crate::widget_abi::window_size(ui, [width, 180.], imgui::Condition::FirstUseEver);
        let window = Self::dockable_window(ui, DECLARATIVE_COMMAND_WINDOW_TITLE, &mut open);
        let window = if self.focus_input_next {
            window.focused(true)
        } else {
            window
        };
        window.build(|| self.draw_contents(ui, repl, events));
        self.open.set_open(open);
    }

    fn clear_autocomplete(&mut self) {
        self.autocomplete.clear();
        self.autocomplete_for.clear();
        self.autocomplete_index = 0;
    }

    fn draw_contents(
        &mut self,
        ui: &Ui,
        repl: &CommandRepl,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.draw_prompt_row(ui, repl, events);
        self.draw_scrollback(ui, repl);
        self.refresh_autocomplete(repl);
        self.draw_autocomplete(ui, events);
        self.draw_input_row(ui, repl, events);
    }

    fn draw_prompt_row(
        &mut self,
        ui: &Ui,
        repl: &CommandRepl,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let Some(tool) = repl.active_tool() else {
            ui.text("Command:");
            return;
        };
        ui.text(tool.prompt());
        self.draw_tool_option_buttons(ui, tool.options(), events);
        self.draw_prompt_action_buttons(ui, events);
    }

    fn draw_prompt_action_buttons(&mut self, ui: &Ui, events: &mut Vec<DeclarativeGuiEvent>) {
        ui.same_line();
        if ui.small_button("OK##repl-ok") {
            events.push(DeclarativeGuiEvent::SubmitCommandLine(String::new()));
            self.focus_input_next = true;
        }
        ui.same_line();
        if ui.small_button("Cancel##repl-cancel") {
            events.push(DeclarativeGuiEvent::EscapeCommandLine);
            self.focus_input_next = true;
        }
    }

    fn draw_tool_option_buttons(
        &mut self,
        ui: &Ui,
        options: &[&str],
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        for (idx, option) in options.iter().enumerate() {
            ui.same_line();
            if ui.small_button(format!("{option}##repl-opt-{idx}")) {
                events.push(DeclarativeGuiEvent::SubmitCommandLine((*option).to_owned()));
                self.focus_input_next = true;
            }
        }
    }

    fn draw_scrollback(&mut self, ui: &Ui, repl: &CommandRepl) {
        let entries = repl.scrollback().lines();
        let grew = entries.len() > self.last_scrollback_len;
        self.last_scrollback_len = entries.len();
        let comp_reserve = self.autocomplete.len() as f32 * 19.;
        let avail = (ui.content_region_avail()[1] - 32. - comp_reserve).max(40.);
        ui.child_window("##declarative-cmd-scrollback")
            .size([0., avail])
            .border(true)
            .build(|| draw_scrollback_entries(ui, entries, grew));
    }

    fn draw_autocomplete(&mut self, ui: &Ui, events: &mut Vec<DeclarativeGuiEvent>) {
        if self.autocomplete.is_empty() {
            return;
        }
        let mut chosen = None;
        for (idx, cmd_id) in self.autocomplete.iter().enumerate() {
            let selected = idx == self.autocomplete_index;
            if ui
                .selectable_config(format!("{cmd_id}##repl-ac-{idx}"))
                .selected(selected)
                .build()
            {
                chosen = Some(cmd_id.clone());
            }
        }
        if let Some(cmd_id) = chosen {
            self.input = cmd_id;
            self.submit_current(events);
        }
    }

    fn draw_input_row(
        &mut self,
        ui: &Ui,
        repl: &CommandRepl,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        if std::mem::take(&mut self.focus_input_next) {
            ui.set_keyboard_focus_here();
        }
        let entered = self.build_input_widget(ui);
        self.had_keyboard = ui.is_item_active();
        if self.had_keyboard {
            self.handle_keys(ui, repl, events);
        }
        if entered {
            self.submit_current(events);
        }
    }

    fn build_input_widget(&mut self, ui: &Ui) -> bool {
        ui.set_next_item_width(-1.);
        ui.input_text("##declarative-cmd-input", &mut self.input)
            .hint("Enter command, alias, distance, or coordinate...")
            .enter_returns_true(true)
            .callback(
                InputTextCallback::ALWAYS,
                CursorToEndCallback(&mut self.cursor_to_end),
            )
            .build()
    }

    fn handle_keys(&mut self, ui: &Ui, repl: &CommandRepl, events: &mut Vec<DeclarativeGuiEvent>) {
        if ui.is_key_pressed_no_repeat(Key::Tab) {
            self.accept_autocomplete_selection();
        } else if ui.is_key_pressed_no_repeat(Key::UpArrow) {
            self.step_selection_up(repl);
        } else if ui.is_key_pressed_no_repeat(Key::DownArrow) {
            self.step_selection_down(repl);
        } else if ui.is_key_pressed_no_repeat(Key::Escape) {
            self.handle_escape(events);
        }
    }

    fn accept_autocomplete_selection(&mut self) {
        if self.autocomplete.is_empty() {
            return;
        }
        let idx = self.autocomplete_index.min(self.autocomplete.len() - 1);
        self.input = self.autocomplete[idx].clone();
        self.autocomplete_for = self.input.clone();
        self.focus_input_next = true;
    }

    fn step_selection_up(&mut self, repl: &CommandRepl) {
        if self.autocomplete.is_empty() {
            self.recall_history_up(repl);
            return;
        }
        self.autocomplete_index = self
            .autocomplete_index
            .checked_sub(1)
            .unwrap_or(self.autocomplete.len() - 1);
    }

    fn step_selection_down(&mut self, repl: &CommandRepl) {
        if self.autocomplete.is_empty() {
            self.recall_history_down(repl);
            return;
        }
        self.autocomplete_index = (self.autocomplete_index + 1) % self.autocomplete.len();
    }
}

fn draw_scrollback_entries(
    ui: &Ui,
    entries: &[oblikovati_command_core::CommandLineEntry],
    grew: bool,
) {
    if entries.is_empty() {
        ui.text_disabled("Type any command or alias (e.g. E, L, FILLET, LOFT)...");
    }
    for entry in entries {
        let _col = severity_rgba(ui, entry.severity)
            .map(|rgba| crate::widget_abi::push_style_color(ui, StyleColor::Text, rgba));
        ui.text_wrapped(&entry.text);
    }
    if grew {
        ui.set_scroll_here_y_with_ratio(1.0);
    }
}

struct CursorToEndCallback<'a>(&'a mut bool);

impl InputTextCallbackHandler for CursorToEndCallback<'_> {
    fn on_always(&mut self, mut callback_state: TextCallbackData) {
        if std::mem::take(self.0) {
            callback_state.clear_selection();
            let end = callback_state.str().len();
            callback_state.set_cursor_pos(end);
        }
    }
}

fn severity_rgba(ui: &Ui, severity: CommandSeverity) -> Option<[f32; 4]> {
    match severity {
        CommandSeverity::Info => None,
        CommandSeverity::Echo => Some(ui.style_color(StyleColor::TextDisabled)),
        CommandSeverity::Prompt => Some(ui.style_color(StyleColor::NavHighlight)),
        CommandSeverity::Warning => Some([0.96, 0.72, 0.22, 1.0]),
        CommandSeverity::Error => Some([0.95, 0.36, 0.36, 1.0]),
    }
}
