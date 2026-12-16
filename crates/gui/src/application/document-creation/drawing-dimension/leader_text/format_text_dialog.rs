// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Format Text dialog for creating and editing drawing leader text notes.
use crate::GuiCommandState;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;

pub(crate) const LEADER_FORMAT_TEXT_WINDOW: &str = "Format Text###drawing-leader-format-text";
const WINDOW_WIDTH: f32 = 420.0;
const WINDOW_HEIGHT: f32 = 310.0;
const PRESETS: [&str; 1] = ["No Preset"];
const FONTS: [&str; 3] = ["ISOPEUR", "Arial", "Tahoma"];
const SIZES: [&str; 4] = ["2.5 mm", "3.5 mm", "5.0 mm", "7.0 mm"];
const PROP_TYPES: [&str; 2] = ["Properties - Model", "Sheet Properties"];
const PROP_NAMES: [&str; 3] = ["PART NUMBER", "SCALE", "SHEET"];

/// Outcome reported when the Leader Text Format Text dialog finishes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LeaderFormatOutcome {
    Accepted(String),
    Cancelled,
}

/// Dockable Format Text dialog for entering and editing drawing leader note text.
pub(crate) struct LeaderFormatTextDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    text: String,
    preset: usize,
    font: usize,
    size: usize,
    bold: bool,
    italic: bool,
    underline: bool,
    prop_type: usize,
    prop_name: usize,
    focus_input: bool,
}

impl Default for LeaderFormatTextDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            text: String::new(),
            preset: 0,
            font: 0,
            size: 1,
            bold: false,
            italic: false,
            underline: false,
            prop_type: 0,
            prop_name: 0,
            focus_input: false,
        }
    }
}

impl DockableWindow for LeaderFormatTextDialog {}

impl LeaderFormatTextDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(LEADER_FORMAT_TEXT_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn current_text(&self) -> &str {
        &self.text
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn open_with(&mut self, document: u64, initial_text: &str) {
        self.document = Some(document);
        self.text = initial_text.to_owned();
        self.open = true;
        self.focus_input = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.text.clear();
        self.focus_input = false;
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<LeaderFormatOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, LEADER_FORMAT_TEXT_WINDOW, &mut keep_open)
            .size(
                [WINDOW_WIDTH, WINDOW_HEIGHT],
                imgui::Condition::FirstUseEver,
            )
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, LEADER_FORMAT_TEXT_WINDOW);
            self.draw_toolbar(ui);
            ui.separator();
            if std::mem::take(&mut self.focus_input) {
                ui.set_keyboard_focus_here();
            }
            ui.input_text_multiline("##leader-format-text-body", &mut self.text, [396.0, 92.0])
                .build();
            crate::accessibility::record_input(ui, "Format Text Body", true);
            ui.separator();
            let can_accept = !self.text.trim().is_empty();
            let disabled = ui.begin_disabled(!can_accept);
            if crate::accessibility::button(ui, "OK", [0., 0.], can_accept) {
                outcome = Some(LeaderFormatOutcome::Accepted(self.text.clone()));
            }
            drop(disabled);
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true)
                || (!ui.io().want_capture_keyboard && ui.is_key_pressed(imgui::Key::Escape))
            {
                outcome = Some(LeaderFormatOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            outcome = Some(LeaderFormatOutcome::Cancelled);
        }
        if outcome.is_some() {
            self.close();
        }
        outcome
    }

    fn draw_toolbar(&mut self, ui: &Ui) {
        draw_format_text_toolbar(
            ui,
            &mut self.preset,
            &mut self.font,
            &mut self.size,
            &mut self.bold,
            &mut self.italic,
            &mut self.underline,
            &mut self.prop_type,
            &mut self.prop_name,
            Some(&mut self.text),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_format_text_toolbar(
    ui: &Ui,
    preset: &mut usize,
    font: &mut usize,
    size: &mut usize,
    bold: &mut bool,
    italic: &mut bool,
    underline: &mut bool,
    prop_type: &mut usize,
    prop_name: &mut usize,
    target_text: Option<&mut String>,
) {
    ui.set_next_item_width(150.0);
    crate::accessibility::combo_simple_string(ui, "Preset", preset, &PRESETS, true);
    ui.separator();
    ui.set_next_item_width(120.0);
    crate::accessibility::combo_simple_string(ui, "Font", font, &FONTS, true);
    ui.same_line();
    ui.set_next_item_width(85.0);
    crate::accessibility::combo_simple_string(ui, "Size", size, &SIZES, true);
    crate::accessibility::checkbox(ui, "Bold", bold, true);
    ui.same_line();
    crate::accessibility::checkbox(ui, "Italic", italic, true);
    ui.same_line();
    crate::accessibility::checkbox(ui, "Underline", underline, true);
    ui.separator();
    ui.set_next_item_width(150.0);
    crate::accessibility::combo_simple_string(ui, "Type", prop_type, &PROP_TYPES, true);
    ui.same_line();
    ui.set_next_item_width(95.0);
    crate::accessibility::combo_simple_string(ui, "Property", prop_name, &PROP_NAMES, true);
    ui.same_line();
    if crate::accessibility::button(ui, "Add Parameter", [0., 0.], true)
        && let Some(text) = target_text
    {
        let token = PROP_NAMES[*prop_name];
        text.push_str(&format!("<{token}>"));
    }
}
