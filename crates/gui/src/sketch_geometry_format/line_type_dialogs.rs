// SPDX-License-Identifier: GPL-2.0-only
//! Modal dialogs for sketch Geometry Format: Color, Select Line Type, Load Line Types, and Browse.
use super::types::{
    BUILTIN_SELECT_LINE_TYPES, GuiSketchGeometryFormatAction, LinDefinition,
    default_lin_definitions, parse_lin_definitions,
};
use crate::application::model_browser::color_dialog::{self, ColorAnswer, ColorDialog};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};
use std::path::{Path, PathBuf};

const SELECT_TITLE: &str = "Select Line Type";
const LOAD_TITLE: &str = "Load Line Types";
const BROWSE_TITLE: &str = "Open Line Type File";

#[derive(Default)]
pub(crate) struct SketchGeometryFormatDialogs {
    color_dialog: ColorDialog,
    open_color_pending: bool,
    color_open: bool,
    recent_custom_color: Option<[u8; 3]>,
    select_open: bool,
    selected_type: Option<String>,
    load_open: bool,
    definition_file_label: String,
    available_defs: Vec<LinDefinition>,
    selected_available: Option<usize>,
    browse_open: bool,
    browse_dir: PathBuf,
    browse_dir_input: String,
    browse_filename: String,
    browse_files: Vec<String>,
}

impl SketchGeometryFormatDialogs {
    pub(crate) fn recent_custom_color(&self) -> Option<[u8; 3]> {
        self.recent_custom_color
    }

    pub(crate) fn any_open(&self) -> bool {
        self.color_open || self.select_open || self.load_open || self.browse_open
    }

    pub(crate) fn open_color_dialog(&mut self, current: Option<[u8; 3]>) {
        self.color_dialog.begin_with_color(current);
        self.open_color_pending = true;
        self.color_open = true;
    }

    pub(crate) fn open_select_line_type(&mut self, state: &GuiCommandState) {
        self.select_open = true;
        let current = state.sketch_geometry_format.line_type.trim();
        self.selected_type = if current.is_empty() {
            Some("By Layer".to_owned())
        } else {
            Some(super::types::line_type_label(current))
        };
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_color_dialog(ui, actions);
        self.draw_select_dialog(ui, state, actions);
        self.draw_load_dialog(ui, state, actions);
        self.draw_browse_dialog(ui);
    }

    fn draw_color_dialog(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.open_color_pending) {
            ui.open_popup(color_dialog::TITLE);
        }
        if let Some(answer) = self.color_dialog.panel(ui) {
            self.color_open = false;
            if let ColorAnswer::Chosen(rgb) = answer {
                let is_named = super::types::NAMED_COLORS
                    .iter()
                    .any(|&(_, swatch)| swatch == rgb);
                if !is_named {
                    self.recent_custom_color = Some(rgb);
                }
                actions.push(GuiShellAction::SketchGeometryFormat(
                    GuiSketchGeometryFormatAction::SetColor(Some(rgb)),
                ));
            }
        }
    }

    fn draw_select_dialog(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.select_open {
            return;
        }
        let size = [330., 320.];
        let [w, h] = ui.io().display_size;
        crate::widget_abi::window_geometry(
            ui,
            [(60.0_f32).min((w - size[0]).max(0.)), (h - size[1]) * 0.5],
            size,
            Condition::Appearing,
        );
        let mut open = self.select_open;
        let mut close_now = false;
        ui.window(SELECT_TITLE)
            .opened(&mut open)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS)
            .build(|| {
                let list_h = (ui.content_region_avail()[1] - 36.).max(80.);
                let region =
                    crate::widget_abi::scroll_region(ui, "##select-line-type-list", [0., list_h]);
                if region.visible {
                    for &name in BUILTIN_SELECT_LINE_TYPES {
                        let selected = self
                            .selected_type
                            .as_deref()
                            .is_some_and(|cur| cur.eq_ignore_ascii_case(name));
                        if ui.selectable_config(name).selected(selected).build() {
                            self.selected_type = Some(name.to_owned());
                        }
                    }
                    for name in &state.sketch_geometry_format.loaded_line_types {
                        let selected = self
                            .selected_type
                            .as_deref()
                            .is_some_and(|cur| cur.eq_ignore_ascii_case(name));
                        if ui.selectable_config(name).selected(selected).build() {
                            self.selected_type = Some(name.clone());
                        }
                    }
                }
                drop(region);
                ui.separator();
                if crate::widget_abi::button(ui, "Load##select-lt", [76., 0.]) {
                    self.open_load_dialog(state);
                }
                ui.same_line();
                let ok_disabled = ui.begin_disabled(self.selected_type.is_none());
                if crate::widget_abi::button(ui, "OK##select-lt", [76., 0.])
                    && let Some(chosen) = self.selected_type.clone()
                {
                    let key = normalize_selected_line_type(&chosen);
                    actions.push(GuiShellAction::SketchGeometryFormat(
                        GuiSketchGeometryFormatAction::SetLineType(key),
                    ));
                    close_now = true;
                }
                drop(ok_disabled);
                ui.same_line();
                if crate::widget_abi::button(ui, "Cancel##select-lt", [76., 0.]) {
                    close_now = true;
                }
            });
        self.select_open = open && !close_now;
    }

    fn open_load_dialog(&mut self, state: &GuiCommandState) {
        self.load_open = true;
        self.selected_available = None;
        if self.definition_file_label.is_empty() {
            let loaded_default = state
                .sketch_geometry_format
                .browser_start_dir
                .as_ref()
                .map(|dir| dir.join("acadiso.lin"))
                .filter(|path| path.is_file())
                .and_then(|path| std::fs::read_to_string(&path).ok())
                .map(|src| parse_lin_definitions(&src))
                .filter(|defs| !defs.is_empty());
            self.definition_file_label = "acadiso.lin".to_owned();
            self.available_defs = loaded_default.unwrap_or_else(default_lin_definitions);
        }
    }

    fn draw_load_dialog(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.load_open {
            return;
        }
        let size = [380., 340.];
        let [w, h] = ui.io().display_size;
        crate::widget_abi::window_geometry(
            ui,
            [(410.0_f32).min((w - size[0]).max(0.)), (h - size[1]) * 0.5],
            size,
            Condition::Appearing,
        );
        let mut open = self.load_open;
        let mut close_now = false;
        ui.window(LOAD_TITLE)
            .opened(&mut open)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS)
            .build(|| {
                ui.text(format!("File: {}", self.definition_file_label));
                ui.same_line();
                if crate::widget_abi::button(ui, "Browse##load-lt", [76., 0.]) {
                    self.open_browse_dialog(state);
                }
                ui.separator();
                let list_h = (ui.content_region_avail()[1] - 36.).max(80.);
                let region =
                    crate::widget_abi::scroll_region(ui, "##load-line-types-list", [0., list_h]);
                if region.visible {
                    for (index, def) in self.available_defs.iter().enumerate() {
                        let selected = self.selected_available == Some(index);
                        if ui.selectable_config(&def.name).selected(selected).build() {
                            self.selected_available = Some(index);
                        }
                        if !def.description.is_empty() {
                            ui.same_line();
                            ui.text_disabled(&def.description);
                        }
                    }
                }
                drop(region);
                ui.separator();
                let ok_disabled = ui.begin_disabled(self.selected_available.is_none());
                if crate::widget_abi::button(ui, "OK##load-lt", [76., 0.])
                    && let Some(def) = self
                        .selected_available
                        .and_then(|idx| self.available_defs.get(idx))
                {
                    let name = def.name.clone();
                    actions.push(GuiShellAction::SketchGeometryFormat(
                        GuiSketchGeometryFormatAction::RegisterLoadedLineType(name.clone()),
                    ));
                    self.selected_type = Some(name);
                    close_now = true;
                }
                drop(ok_disabled);
                ui.same_line();
                if crate::widget_abi::button(ui, "Cancel##load-lt", [76., 0.]) {
                    self.selected_available = None;
                    close_now = true;
                }
            });
        self.load_open = open && !close_now;
    }

    fn open_browse_dialog(&mut self, state: &GuiCommandState) {
        let dir = state
            .sketch_geometry_format
            .browser_start_dir
            .clone()
            .filter(|path| path.is_dir())
            .or_else(|| self.browse_dir.is_dir().then(|| self.browse_dir.clone()))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        self.browse_dir = dir;
        self.browse_dir_input = self.browse_dir.to_string_lossy().into_owned();
        self.browse_filename = "acadiso".to_owned();
        self.refresh_browse_files();
        self.browse_open = true;
    }

    fn refresh_browse_files(&mut self) {
        self.browse_files.clear();
        let Ok(entries) = std::fs::read_dir(&self.browse_dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let is_lin = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lin"));
            if is_lin && let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                self.browse_files.push(name.to_owned());
            }
        }
        self.browse_files.sort();
    }

    fn draw_browse_dialog(&mut self, ui: &Ui) {
        if !self.browse_open {
            return;
        }
        let size = [420., 340.];
        let [w, h] = ui.io().display_size;
        crate::widget_abi::window_geometry(
            ui,
            [(810.0_f32).min((w - size[0]).max(0.)), (h - size[1]) * 0.5],
            size,
            Condition::Appearing,
        );
        let mut open = self.browse_open;
        let mut close_now = false;
        ui.window(BROWSE_TITLE)
            .opened(&mut open)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS)
            .build(|| {
                ui.set_next_item_width((ui.content_region_avail()[0] - 52.).max(120.));
                let dir_enter = ui
                    .input_text("##lin-dir", &mut self.browse_dir_input)
                    .enter_returns_true(true)
                    .build();
                ui.same_line();
                let go = crate::widget_abi::button(ui, "Go##lin-dir", [44., 0.]);
                if dir_enter || go {
                    let candidate = PathBuf::from(self.browse_dir_input.trim());
                    if candidate.is_dir() {
                        self.browse_dir = candidate;
                        self.refresh_browse_files();
                    }
                }
                ui.separator();
                let list_h = (ui.content_region_avail()[1] - 66.).max(80.);
                let region = crate::widget_abi::scroll_region(ui, "##lin-file-list", [0., list_h]);
                if region.visible {
                    let files = self.browse_files.clone();
                    for name in files {
                        let selected = self.browse_filename == name;
                        if ui.selectable_config(&name).selected(selected).build() {
                            self.browse_filename = name;
                        }
                    }
                }
                drop(region);
                ui.separator();
                ui.text("File name:");
                ui.same_line();
                ui.set_next_item_width((ui.content_region_avail()[0] - 168.).max(100.));
                let file_enter = ui
                    .input_text("##lin-filename", &mut self.browse_filename)
                    .enter_returns_true(true)
                    .build();
                ui.same_line();
                if crate::widget_abi::button(ui, "Open##lin-browse", [72., 0.]) || file_enter {
                    if self.load_selected_lin_file() {
                        close_now = true;
                    }
                }
                ui.same_line();
                if crate::widget_abi::button(ui, "Cancel##lin-browse", [72., 0.]) {
                    self.selected_available = None;
                    close_now = true;
                }
            });
        self.browse_open = open && !close_now;
    }

    fn load_selected_lin_file(&mut self) -> bool {
        let raw = self.browse_filename.trim();
        if raw.is_empty() {
            return false;
        }
        let Some(path) = resolve_lin_path(&self.browse_dir, raw) else {
            return false;
        };
        let Ok(src) = std::fs::read_to_string(&path) else {
            return false;
        };
        let defs = parse_lin_definitions(&src);
        if defs.is_empty() {
            return false;
        }
        self.definition_file_label = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(raw)
            .to_owned();
        self.available_defs = defs;
        self.selected_available = None;
        true
    }
}

fn resolve_lin_path(dir: &Path, input: &str) -> Option<PathBuf> {
    let candidate = PathBuf::from(input);
    let direct = if candidate.is_absolute() {
        candidate
    } else {
        dir.join(candidate)
    };
    if direct.is_file() {
        return Some(direct);
    }
    let with_ext = direct.with_extension("lin");
    with_ext.is_file().then_some(with_ext)
}

fn normalize_selected_line_type(label: &str) -> String {
    let trimmed = label.trim();
    if trimmed.eq_ignore_ascii_case("By Layer") || trimmed.eq_ignore_ascii_case("Default") {
        return String::new();
    }
    for &(known_label, key) in super::types::DROPDOWN_LINE_TYPES {
        if known_label.eq_ignore_ascii_case(trimmed) {
            return key.to_owned();
        }
    }
    trimmed.to_owned()
}
