// SPDX-License-Identifier: GPL-2.0-only
//! Docked `"Command"` window driven directly by `oblikovati_command_core::CommandRepl`
//! and `KeyboardRouter` (`BeginCommandTyping`), replacing the sketch-only `CommandAliasBox`.

#[path = "command_window_draw.rs"]
mod draw;

use super::{DeclarativeGuiEvent, alias_notice::AliasNotice};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;
use oblikovati_command_core::{CommandRepl, RouteDecision};

/// Canonical docked title & stable ImGui ID for the declarative Command Window.
pub const DECLARATIVE_COMMAND_WINDOW_TITLE: &str = "Command###declarative-command-window";
const MAX_AUTOCOMPLETE_ROWS: usize = 8;

/// Docked `"Command"` window backed by [`CommandRepl`] and [`oblikovati_command_core::KeyboardRouter`].
pub struct DeclarativeCommandWindow {
    pub(super) open: DockableState,
    pub(super) input: String,
    pub(super) history_cursor: Option<usize>,
    pub(super) autocomplete: Vec<String>,
    pub(super) autocomplete_index: usize,
    pub(super) autocomplete_for: String,
    pub(super) focus_input_next: bool,
    pub(super) cursor_to_end: bool,
    /// The text started with a key in the viewport, not with a click into the command line.
    pub(super) from_viewport: bool,
    pub(super) had_keyboard: bool,
    /// The input had the keyboard in the last frame. The input widget drops it on Escape.
    pub(super) keyboard_before: bool,
    pub(super) last_scrollback_len: usize,
    alias_notice: AliasNotice,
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
            from_viewport: false,
            had_keyboard: false,
            keyboard_before: false,
            last_scrollback_len: 0,
            alias_notice: AliasNotice::default(),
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
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// assert!(DeclarativeCommandWindow::default().is_open());
    /// ```
    pub fn is_open(&self) -> bool {
        self.open.is_open()
    }

    /// Show or hide the Command Window, focusing input when reopening.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.set_open(false);
    /// assert!(!cmd.is_open());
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
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// assert!(DeclarativeCommandWindow::default().input().is_empty());
    /// ```
    pub fn input(&self) -> &str {
        &self.input
    }

    /// The text that the user types into the command line now; the status bar shows it also.
    /// Text that stays there after the user went to a different window is no input.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::RouteDecision;
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// assert_eq!(cmd.typed_alias(), None);
    /// cmd.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('8') });
    /// assert_eq!(cmd.typed_alias(), Some("8"));
    /// ```
    pub fn typed_alias(&self) -> Option<&str> {
        let is_typing = self.had_keyboard || self.focus_input_next;
        Some(self.input.as_str()).filter(|text| is_typing && !text.is_empty())
    }

    /// The typed alias for the status bar; a new result of the host takes its place (#4429).
    /// Example: `window.shown_alias(request.status.as_deref())`.
    pub(super) fn shown_alias(&mut self, status: Option<&str>) -> Option<&str> {
        let mut notice = std::mem::take(&mut self.alias_notice);
        let shows = notice.follow(self.typed_alias(), status).is_some();
        self.alias_notice = notice;
        self.typed_alias().filter(|_| shows)
    }

    /// Replace the command input buffer text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.set_input("EXTRUDE");
    /// assert_eq!(cmd.input(), "EXTRUDE");
    /// ```
    pub fn set_input(&mut self, value: impl Into<String>) {
        self.input = value.into();
        self.from_viewport = false;
    }

    /// Return whether the command input held keyboard focus on the last frame.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// assert!(!DeclarativeCommandWindow::default().had_keyboard());
    /// ```
    pub fn had_keyboard(&self) -> bool {
        self.had_keyboard
    }

    /// Return whether keyboard focus is queued for the next frame.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// assert!(!DeclarativeCommandWindow::default().focus_requested());
    /// ```
    pub fn focus_requested(&self) -> bool {
        self.focus_input_next
    }

    /// Append one character typed during the focus-handoff frame before ImGui activates input.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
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
    /// ```
    /// use oblikovati_gui::DeclarativeCommandWindow;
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
    /// ```
    /// use oblikovati_command_core::RouteDecision;
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// assert!(cmd.apply_route_decision(&RouteDecision::BeginCommandTyping { seed: Some('l') }));
    /// assert_eq!(cmd.input(), "l");
    /// ```
    pub fn apply_route_decision(&mut self, decision: &RouteDecision) -> bool {
        let RouteDecision::BeginCommandTyping { seed } = decision else {
            return false;
        };
        self.open.set_open(true);
        self.from_viewport = self.input.is_empty();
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
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let repl = CommandRepl::new(CommandCatalog::new());
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.recall_history_up(&repl);
    /// assert!(cmd.input().is_empty());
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
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let repl = CommandRepl::new(CommandCatalog::new());
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// cmd.recall_history_down(&repl);
    /// assert!(cmd.input().is_empty());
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
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// use oblikovati_gui::DeclarativeCommandWindow;
    /// let repl = CommandRepl::new(CommandCatalog::new());
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// assert!(cmd.refresh_autocomplete(&repl).is_empty());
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
    /// and restore focus to the Command Window. For text that a key in the viewport started, one
    /// `Escape` does both, and the viewport has the keys again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{DeclarativeCommandWindow, DeclarativeGuiEvent};
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// let mut events = Vec::new();
    /// cmd.handle_escape(&mut events);
    /// assert_eq!(events, [DeclarativeGuiEvent::EscapeCommandLine]);
    /// ```
    pub fn handle_escape(&mut self, events: &mut Vec<DeclarativeGuiEvent>) {
        let from_viewport = std::mem::take(&mut self.from_viewport);
        if from_viewport || self.input.is_empty() {
            events.push(DeclarativeGuiEvent::EscapeCommandLine);
        }
        self.input.clear();
        self.clear_autocomplete();
        self.history_cursor = None;
        self.focus_input_next = !from_viewport;
    }

    /// Submit the current input buffer and emit [`DeclarativeGuiEvent::SubmitCommandLine`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{DeclarativeCommandWindow, DeclarativeGuiEvent};
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// let mut events = Vec::new();
    /// cmd.set_input("EXTRUDE");
    /// cmd.submit_current(&mut events);
    /// assert_eq!(events, [DeclarativeGuiEvent::SubmitCommandLine("EXTRUDE".into())]);
    /// ```
    pub fn submit_current(&mut self, events: &mut Vec<DeclarativeGuiEvent>) {
        let line = std::mem::take(&mut self.input);
        self.from_viewport = false;
        self.clear_autocomplete();
        self.history_cursor = None;
        self.focus_input_next = true;
        events.push(DeclarativeGuiEvent::SubmitCommandLine(line));
    }

    /// Draw the docked `"Command"` window inside an active ImGui frame.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// # use oblikovati_gui::{DeclarativeCommandWindow, DeclarativeGuiEvent};
    /// # fn render(ui: &imgui::Ui) {
    /// let repl = CommandRepl::new(CommandCatalog::new());
    /// let mut cmd = DeclarativeCommandWindow::default();
    /// let mut events: Vec<DeclarativeGuiEvent> = Vec::new();
    /// cmd.draw(ui, &repl, &mut events);
    /// # }
    /// ```
    pub fn draw(&mut self, ui: &Ui, repl: &CommandRepl, events: &mut Vec<DeclarativeGuiEvent>) {
        draw::draw_window(self, ui, repl, events);
    }

    fn clear_autocomplete(&mut self) {
        self.autocomplete.clear();
        self.autocomplete_for.clear();
        self.autocomplete_index = 0;
    }
}
