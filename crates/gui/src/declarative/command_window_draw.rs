// SPDX-License-Identifier: GPL-2.0-only
//! ImGui rendering and keyboard navigation helpers for [`DeclarativeCommandWindow`].

use super::{DECLARATIVE_COMMAND_WINDOW_TITLE, DeclarativeCommandWindow};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::DeclarativeGuiEvent;
use crate::dockable_window::DockableWindow;
use imgui::{InputTextCallback, InputTextCallbackHandler, Key, StyleColor, TextCallbackData, Ui};
use oblikovati_command_core::{CommandRepl, CommandSeverity};

pub(super) fn draw_window(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    repl: &CommandRepl,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    window_state.had_keyboard = false;
    if !window_state.open.is_open() {
        return;
    }
    let mut open = true;
    let width = (ui.io().display_size[0] * 0.65).clamp(420., 960.);
    crate::widget_abi::window_size(ui, [width, 180.], imgui::Condition::FirstUseEver);
    let win = configure_window(ui, &mut open, window_state.focus_input_next);
    win.build(|| draw_contents(window_state, ui, repl, events));
    window_state.open.set_open(open);
}

fn configure_window<'ui, 'p>(
    ui: &'ui Ui,
    open: &'p mut bool,
    focus: bool,
) -> crate::dockable_window::ToolWindow<'ui, 'p>
where
    'ui: 'p,
{
    let win = DeclarativeCommandWindow::dockable_window(ui, DECLARATIVE_COMMAND_WINDOW_TITLE, open);
    if focus { win.focused(true) } else { win }
}

fn draw_contents(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    repl: &CommandRepl,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    crate::accessibility::record_current_window(
        ui,
        crate::GuiAccessibleRole::TextInput,
        "Command Window",
    );
    draw_prompt_row(window_state, ui, repl, events);
    draw_scrollback(window_state, ui, repl);
    window_state.refresh_autocomplete(repl);
    draw_autocomplete(window_state, ui, events);
    draw_input_row(window_state, ui, repl, events);
}

fn draw_prompt_row(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    repl: &CommandRepl,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    let Some(tool) = repl.active_tool() else {
        ui.plain_text("Command:");
        return;
    };
    ui.plain_text(tool.prompt());
    draw_tool_option_buttons(window_state, ui, tool.options(), events);
    draw_prompt_action_buttons(window_state, ui, events);
}

fn draw_prompt_action_buttons(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    ui.same_line();
    if ui.small_push_button("OK##repl-ok") {
        events.push(DeclarativeGuiEvent::SubmitCommandLine(String::new()));
        window_state.focus_input_next = true;
    }
    ui.same_line();
    if ui.small_push_button("Cancel##repl-cancel") {
        events.push(DeclarativeGuiEvent::EscapeCommandLine);
        window_state.focus_input_next = true;
    }
}

fn draw_tool_option_buttons(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    options: &[&str],
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    for (idx, option) in options.iter().enumerate() {
        ui.same_line();
        if ui.small_push_button(format!("{option}##repl-opt-{idx}")) {
            events.push(DeclarativeGuiEvent::SubmitCommandLine((*option).to_owned()));
            window_state.focus_input_next = true;
        }
    }
}

fn draw_scrollback(window_state: &mut DeclarativeCommandWindow, ui: &Ui, repl: &CommandRepl) {
    let entries = repl.scrollback().lines();
    let grew = entries.len() > window_state.last_scrollback_len;
    window_state.last_scrollback_len = entries.len();
    let comp_reserve = window_state.autocomplete.len() as f32 * 19.;
    let avail = (ui.content_region_avail()[1] - 32. - comp_reserve).max(40.);
    ui.child_window("##declarative-cmd-scrollback")
        .size([0., avail])
        .border(true)
        .build(|| draw_scrollback_entries(ui, entries, grew));
}

fn draw_autocomplete(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if window_state.autocomplete.is_empty() {
        return;
    }
    let chosen = pick_autocomplete_row(
        ui,
        &window_state.autocomplete,
        window_state.autocomplete_index,
    );
    if let Some(cmd_id) = chosen {
        window_state.input = cmd_id;
        window_state.submit_current(events);
    }
}

fn pick_autocomplete_row(ui: &Ui, rows: &[String], selected_index: usize) -> Option<String> {
    let mut chosen = None;
    for (idx, cmd_id) in rows.iter().enumerate() {
        if ui
            .choice_row_config(format!("{cmd_id}##repl-ac-{idx}"))
            .selected(idx == selected_index)
            .build()
        {
            chosen = Some(cmd_id.clone());
        }
    }
    chosen
}

fn draw_input_row(
    window_state: &mut DeclarativeCommandWindow,
    ui: &Ui,
    repl: &CommandRepl,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if std::mem::take(&mut window_state.focus_input_next) {
        ui.set_keyboard_focus_here();
    }
    let had_keyboard = window_state.had_keyboard;
    let entered = build_input_widget(window_state, ui);
    window_state.had_keyboard = ui.is_item_active();
    // The input widget itself drops the keyboard on Escape, thus the last frame counts for it.
    if had_keyboard && ui.is_key_pressed_no_repeat(Key::Escape) {
        window_state.handle_escape(events);
    } else if window_state.had_keyboard {
        handle_keys(window_state, ui, repl);
    }
    if entered {
        window_state.submit_current(events);
    }
}

fn build_input_widget(window_state: &mut DeclarativeCommandWindow, ui: &Ui) -> bool {
    ui.set_next_item_width(-1.);
    let entered = ui
        .input_text("##declarative-cmd-input", &mut window_state.input)
        .hint("Enter command, alias, distance, or coordinate...")
        .enter_returns_true(true)
        .callback(
            InputTextCallback::ALWAYS,
            CursorToEndCallback(&mut window_state.cursor_to_end),
        )
        .build();
    crate::accessibility::record_input(ui, "Command input", &window_state.input, true);
    entered
}

fn handle_keys(window_state: &mut DeclarativeCommandWindow, ui: &Ui, repl: &CommandRepl) {
    if ui.is_key_pressed_no_repeat(Key::Tab) {
        accept_autocomplete_selection(window_state);
    } else if ui.is_key_pressed_no_repeat(Key::UpArrow) {
        step_selection_up(window_state, repl);
    } else if ui.is_key_pressed_no_repeat(Key::DownArrow) {
        step_selection_down(window_state, repl);
    }
}

fn accept_autocomplete_selection(window_state: &mut DeclarativeCommandWindow) {
    if window_state.autocomplete.is_empty() {
        return;
    }
    let idx = window_state
        .autocomplete_index
        .min(window_state.autocomplete.len() - 1);
    window_state.input = window_state.autocomplete[idx].clone();
    window_state.autocomplete_for = window_state.input.clone();
    window_state.focus_input_next = true;
}

fn step_selection_up(window_state: &mut DeclarativeCommandWindow, repl: &CommandRepl) {
    if window_state.autocomplete.is_empty() {
        window_state.recall_history_up(repl);
        return;
    }
    window_state.autocomplete_index = window_state
        .autocomplete_index
        .checked_sub(1)
        .unwrap_or(window_state.autocomplete.len() - 1);
}

fn step_selection_down(window_state: &mut DeclarativeCommandWindow, repl: &CommandRepl) {
    if window_state.autocomplete.is_empty() {
        window_state.recall_history_down(repl);
        return;
    }
    window_state.autocomplete_index =
        (window_state.autocomplete_index + 1) % window_state.autocomplete.len();
}

fn draw_scrollback_entries(
    ui: &Ui,
    entries: &[oblikovati_command_core::CommandLineEntry],
    grew: bool,
) {
    if entries.is_empty() {
        ui.muted_text("Type any command or alias (e.g. E, L, FILLET, LOFT)...");
    }
    for entry in entries {
        let _col = severity_rgba(ui, entry.severity)
            .map(|rgba| crate::widget_abi::push_style_color(ui, StyleColor::Text, rgba));
        ui.plain_text_wrapped(&entry.text);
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

#[cfg(test)]
#[path = "command_window_draw_tests.rs"]
mod tests;
