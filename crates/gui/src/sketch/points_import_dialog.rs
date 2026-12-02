// SPDX-License-Identifier: GPL-2.0-only
//! Excel point-data file picker (`Open`) and nested `File Open Options` modal for 2D/3D Sketch Insert -> Points.
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    FileTypeList, FolderBrowser, center_dialog, file_name_field_focused, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use crate::{GuiCommandState, GuiShellAction, widget_abi};
use imgui::{Key, StyleColor, Ui};
use std::{path::Path, rc::Rc};

const PICKER_TITLE: &str = "Open";
const OPTIONS_TITLE: &str = "File Open Options";
const WARNING_TITLE: &str = "Points Import Warning";
const PICKER_SIZE: [f32; 2] = [860., 480.];
const RADIO_BLUE: [f32; 4] = [0.06, 0.45, 0.85, 1.0];
const MAX_HISTORY: usize = 10;

/// Geometry creation choice offered by 2D Sketch Points Import (`File Open Options`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchPointImportMode {
    #[default]
    CreatePoints,
    CreateLines,
    CreateSpline,
}

impl GuiSketchPointImportMode {
    pub const ALL: [Self; 3] = [Self::CreatePoints, Self::CreateLines, Self::CreateSpline];

    pub fn label(self) -> &'static str {
        match self {
            Self::CreatePoints => "Create points",
            Self::CreateLines => "Create lines",
            Self::CreateSpline => "Create spline",
        }
    }
}

/// GUI actions emitted by 2D Sketch Insert -> Points and its file picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchPointsImportAction {
    Open,
    Import {
        path: String,
        mode: GuiSketchPointImportMode,
    },
    Cancel,
}

impl GuiSketchPointsImportAction {
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        state.active_sketch.is_some()
    }
}

pub(crate) enum PointsImportEvent<M> {
    None,
    Import { path: String, mode: M },
    Cancel,
}

pub(crate) struct PointsImportConfig<M: Copy + 'static> {
    pub(crate) options_group_id: &'static str,
    pub(crate) choices: &'static [(M, &'static str)],
    pub(crate) reset_mode_on_open: Option<M>,
    pub(crate) validate_slashes: bool,
    pub(crate) use_history: bool,
}

pub(crate) struct PointsImportCore<M: Copy + PartialEq> {
    browser: FolderBrowser,
    document: Option<u64>,
    open: bool,
    opening: bool,
    focus_file_name: bool,
    file_name: String,
    file_history: Vec<String>,
    types: FileTypeList,
    file_type: usize,
    mode: M,
    options_open: bool,
    options_opening: bool,
    options_draft: M,
    warning_open: bool,
    warning_opening: bool,
    warning_message: String,
    popup_was_open: bool,
}

impl<M: Copy + Default + PartialEq> Default for PointsImportCore<M> {
    fn default() -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.folders_select_first = true;
        Self {
            browser,
            document: None,
            open: false,
            opening: false,
            focus_file_name: false,
            file_name: String::new(),
            file_history: Vec::new(),
            types: FileTypeList::excel_points(),
            file_type: 0,
            mode: M::default(),
            options_open: false,
            options_opening: false,
            options_draft: M::default(),
            warning_open: false,
            warning_opening: false,
            warning_message: String::new(),
            popup_was_open: false,
        }
    }
}

impl<M: Copy + PartialEq> PointsImportCore<M> {
    pub(crate) fn is_opening(&self) -> bool {
        self.open
            && (self.opening
                || self.focus_file_name
                || self.options_opening
                || self.warning_opening
                || self.browser.selection_redraw)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, reset_mode: Option<M>) {
        let Some(document) = state.document else {
            return;
        };
        let initial_dir = state
            .browser
            .as_ref()
            .and_then(|b| b.path.as_deref())
            .and_then(|p| Path::new(p).parent());
        if let Some(dir) = initial_dir.filter(|path| path.is_dir()) {
            self.browser.folder = dir.display().to_string();
        }
        self.document = Some(document);
        self.file_name.clear();
        self.file_type = 0;
        if let Some(mode) = reset_mode {
            self.mode = mode;
        }
        self.options_open = false;
        self.options_opening = false;
        self.options_draft = self.mode;
        self.warning_open = false;
        self.warning_opening = false;
        self.warning_message.clear();
        self.browser.begin_showing();
        self.browser.refresh();
        self.open = true;
        self.opening = true;
        self.focus_file_name = true;
        self.popup_was_open = false;
    }

    pub(crate) fn close(&mut self) {
        self.document = None;
        self.open = false;
        self.opening = false;
        self.focus_file_name = false;
        self.options_open = false;
        self.options_opening = false;
        self.warning_open = false;
        self.warning_opening = false;
        self.warning_message.clear();
        self.file_name.clear();
    }

    fn record_history(&mut self, entry: &str) {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            return;
        }
        self.file_history.retain(|item| item != trimmed);
        self.file_history.insert(0, trimmed.to_owned());
        self.file_history.truncate(MAX_HISTORY);
    }

    fn submit_candidate(
        &mut self,
        ui: &Ui,
        raw: &str,
        cfg: &PointsImportConfig<M>,
    ) -> PointsImportEvent<M> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return PointsImportEvent::None;
        }
        if cfg.validate_slashes && is_invalid_filename_slash(trimmed) {
            self.warning_message = format!("{trimmed}\nThe file name is not valid.");
            self.warning_open = true;
            self.warning_opening = true;
            return PointsImportEvent::None;
        }
        let resolved = if cfg.validate_slashes {
            resolve_import_path(&self.browser.folder, trimmed)
        } else if Path::new(trimmed).is_absolute() {
            trimmed.to_string()
        } else {
            full_path(&self.browser.folder, trimmed)
        };
        if cfg.use_history {
            self.record_history(trimmed);
        }
        let mode = self.mode;
        ui.close_current_popup();
        self.close();
        PointsImportEvent::Import {
            path: resolved,
            mode,
        }
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        context_active: bool,
        cfg: &PointsImportConfig<M>,
    ) -> PointsImportEvent<M> {
        if !self.open {
            return PointsImportEvent::None;
        }
        if self.document != state.document || !context_active {
            self.close();
            return PointsImportEvent::None;
        }
        if std::mem::take(&mut self.opening) {
            ui.open_popup(PICKER_TITLE);
        }
        center_dialog(ui, PICKER_SIZE);
        let Some(_modal) = ui.begin_modal_popup(PICKER_TITLE) else {
            return PointsImportEvent::None;
        };

        let filter = self.types.filter(self.file_type);
        if let Some(picked) = self.browser.controls(ui, "Look in", filter) {
            self.file_name = picked;
        }
        if let FileRequest::Open(file) = self.browser.take_request() {
            self.file_name = file.clone();
            let event = self.submit_candidate(ui, &file, cfg);
            if !matches!(event, PointsImportEvent::None) {
                return event;
            }
        }
        ui.separator();
        ui.dummy([0., 4.]);
        let request_focus = std::mem::take(&mut self.focus_file_name);
        let submitted = file_name_field_focused(ui, &mut self.file_name, request_focus);
        file_type_field(ui, &self.types, &mut self.file_type);

        let has_file = !self.file_name.trim().is_empty();
        let can_open = self.browser.highlighted_folder().is_some() || has_file;

        ui.dummy([0., 4.]);
        let _help = widget_abi::button(ui, "?", [28., 28.]);
        if ui.is_item_hovered() {
            ui.tooltip_text("Help");
        }
        if cfg.use_history {
            self.draw_history_picker(ui);
        }
        let buttons_width = 96. + 8. + 84. + 8. + 84.;
        let avail = ui.content_region_avail()[0];
        let right_x = (ui.cursor_pos()[0] + avail - buttons_width).max(ui.cursor_pos()[0] + 40.);
        ui.same_line_with_pos(right_x);
        let options_clicked = widget_abi::button(ui, "Options...", [96., 28.]);
        ui.same_line_with_spacing(0., 8.);
        let open_clicked = {
            let _disabled = (!can_open).then(|| ui.begin_disabled(true));
            widget_abi::button(ui, "Open", [84., 28.])
                || (submitted && can_open && !self.options_open && !self.warning_open)
        };
        ui.same_line_with_spacing(0., 8.);
        let escape_pressed = !self.options_open
            && !self.warning_open
            && !self.popup_was_open
            && ui.is_key_pressed_no_repeat(Key::Escape);
        let cancel_clicked = widget_abi::button(ui, "Cancel", [84., 28.]) || escape_pressed;

        if options_clicked {
            self.options_draft = self.mode;
            self.options_open = true;
            self.options_opening = true;
        }

        self.draw_options_modal(ui, cfg);
        if cfg.validate_slashes {
            self.draw_warning_modal(ui);
        }
        self.popup_was_open =
            self.options_open || self.warning_open || widget_abi::nested_popup_open(ui);

        if open_clicked && can_open {
            if (!cfg.validate_slashes || self.file_name.trim().is_empty())
                && self.browser.enter_highlighted_folder()
            {
                return PointsImportEvent::None;
            }
            let raw = self.file_name.clone();
            return self.submit_candidate(ui, &raw, cfg);
        } else if cancel_clicked {
            ui.close_current_popup();
            self.close();
            return PointsImportEvent::Cancel;
        }
        PointsImportEvent::None
    }

    fn draw_history_picker(&mut self, ui: &Ui) {
        if self.file_history.is_empty() {
            return;
        }
        ui.same_line_with_spacing(0., 8.);
        if widget_abi::button(ui, "History", [72., 28.]) {
            ui.open_popup("##points-import-history");
        }
        if let Some(_popup) = ui.begin_popup("##points-import-history") {
            let mut chosen = None;
            for entry in &self.file_history {
                if ui.selectable_config(entry).build() {
                    chosen = Some(entry.clone());
                }
            }
            if let Some(entry) = chosen {
                self.file_name = entry;
            }
        }
    }

    fn draw_options_modal(&mut self, ui: &Ui, cfg: &PointsImportConfig<M>) {
        if !self.options_open {
            return;
        }
        if std::mem::take(&mut self.options_opening) {
            ui.open_popup(OPTIONS_TITLE);
        }
        let Some(_popup) = ui
            .modal_popup_config(OPTIONS_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };

        ui.text("Import Options");
        ui.child_window(cfg.options_group_id)
            .size([240., 96.])
            .border(true)
            .build(|| {
                let _blue = ui.push_style_color(StyleColor::CheckMark, RADIO_BLUE);
                for &(choice, label) in cfg.choices {
                    let _ = ui.radio_button(label, &mut self.options_draft, choice);
                }
            });

        ui.dummy([0., 4.]);
        ui.separator();
        ui.dummy([0., 4.]);

        let _help = widget_abi::button(ui, "?", [28., 28.]);
        if ui.is_item_hovered() {
            ui.tooltip_text("Help");
        }
        ui.same_line_with_spacing(0., 60.);
        let ok = widget_abi::button(ui, "OK", [72., 28.]);
        ui.same_line_with_spacing(0., 8.);
        let cancel = widget_abi::button(ui, "Cancel", [72., 28.])
            || ui.is_key_pressed_no_repeat(Key::Escape);
        if ok {
            self.mode = self.options_draft;
            ui.close_current_popup();
            self.options_open = false;
        } else if cancel {
            ui.close_current_popup();
            self.options_open = false;
        }
    }

    fn draw_warning_modal(&mut self, ui: &Ui) {
        if !self.warning_open {
            return;
        }
        if std::mem::take(&mut self.warning_opening) {
            ui.open_popup(WARNING_TITLE);
        }
        let Some(_popup) = ui
            .modal_popup_config(WARNING_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        ui.text_wrapped(&self.warning_message);
        ui.dummy([0., 8.]);
        let dismiss = widget_abi::button(ui, "OK", [72., 28.])
            || ui.is_key_pressed_no_repeat(Key::Enter)
            || ui.is_key_pressed_no_repeat(Key::Escape);
        if dismiss {
            ui.close_current_popup();
            self.warning_open = false;
            self.focus_file_name = true;
        }
    }
}

const SKETCH_POINTS_CONFIG: PointsImportConfig<GuiSketchPointImportMode> = PointsImportConfig {
    options_group_id: "##sketch-point-import-options-group",
    choices: &[
        (GuiSketchPointImportMode::CreatePoints, "Create points"),
        (GuiSketchPointImportMode::CreateLines, "Create lines"),
        (GuiSketchPointImportMode::CreateSpline, "Create spline"),
    ],
    reset_mode_on_open: None,
    validate_slashes: true,
    use_history: true,
};

#[derive(Default)]
pub(crate) struct SketchPointsImportDialog(PointsImportCore<GuiSketchPointImportMode>);

impl SketchPointsImportDialog {
    pub(crate) fn is_opening(&self) -> bool {
        self.0.is_opening()
    }
    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        if state.active_sketch.is_some() {
            self.0.open(state, SKETCH_POINTS_CONFIG.reset_mode_on_open);
        }
    }
    pub(crate) fn close(&mut self) {
        self.0.close();
    }
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ev = self.0.draw(
            ui,
            state,
            state.active_sketch.is_some(),
            &SKETCH_POINTS_CONFIG,
        );
        let action = match ev {
            PointsImportEvent::Import { path, mode } => {
                GuiSketchPointsImportAction::Import { path, mode }
            }
            PointsImportEvent::Cancel => GuiSketchPointsImportAction::Cancel,
            PointsImportEvent::None => return,
        };
        actions.push(GuiShellAction::SketchPointsImport(action));
    }
}

/// Forward slashes inside a Windows-style or relative filename are invalid in the Open dialog.
pub(crate) fn is_invalid_filename_slash(raw: &str) -> bool {
    raw.contains('/') && !raw.starts_with('/')
}

/// Resolve a typed filename (including Windows backslash paths on Linux) to a readable path.
pub(crate) fn resolve_import_path(folder: &str, raw: &str) -> String {
    let trimmed = raw.trim();
    if Path::new(trimmed).exists() {
        return trimmed.to_owned();
    }
    if trimmed.contains('\\') {
        let bytes = trimmed.as_bytes();
        let stripped = if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            &trimmed[2..]
        } else {
            trimmed
        };
        let posix = stripped.replace('\\', "/");
        if Path::new(&posix).exists() {
            return posix;
        }
        let joined = full_path(folder, posix.trim_start_matches('/'));
        return if Path::new(&joined).exists() {
            joined
        } else {
            posix
        };
    }
    if Path::new(trimmed).is_absolute() {
        trimmed.to_owned()
    } else {
        full_path(folder, trimmed)
    }
}
