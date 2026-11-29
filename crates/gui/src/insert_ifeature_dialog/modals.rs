// SPDX-License-Identifier: GPL-2.0-only
//! Transient Open file picker (with preview pane) and placement error modal for Insert iFeature (#3918).
use super::types::{GuiInsertIFeaturePositionRow, GuiInsertIFeatureSizeRow};
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog,
    dialog_buttons, file_name_field, file_type_field, full_path,
};
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::widget_abi;
use imgui::Ui;
use serde::Deserialize;
use std::path::Path;
use std::rc::Rc;

pub(super) const OPEN_TITLE: &str = "Open";
pub(super) const ERROR_TITLE: &str = "Insert iFeature Error";
const OPEN_SIZE: [f32; 2] = [940., 480.];
const PREVIEW_WIDTH: f32 = 190.;

/// Parsed `.oif` package metadata loaded for preview and wizard initialization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LoadedIFeature {
    pub(super) path: String,
    pub(super) filename: String,
    pub(super) display_name: String,
    pub(super) kind_label: String,
    pub(super) selected_features: Vec<String>,
    pub(super) size_parameters: Vec<GuiInsertIFeatureSizeRow>,
    pub(super) position_geometry: Vec<GuiInsertIFeaturePositionRow>,
}

/// Outcome of the Insert iFeature Open dialog in a single frame.
pub(super) enum OpenOutcome {
    Pending,
    Opened(LoadedIFeature),
    Cancelled,
}

#[derive(Deserialize)]
struct RawIFeaturePackage {
    #[serde(default)]
    ifeature_type: String,
    #[serde(default)]
    selected_features: Vec<String>,
    #[serde(default)]
    size_parameters: Vec<RawSizeParameter>,
    #[serde(default)]
    position_geometry: Vec<RawPositionGeometry>,
}

#[derive(Deserialize)]
struct RawSizeParameter {
    name: String,
    value: String,
    limit: String,
    prompt: String,
}

#[derive(Deserialize)]
struct RawPositionGeometry {
    name: String,
    prompt: String,
}

/// Transient Open dialog filtering for reusable-feature files (`.oif;*.ide`) with live preview.
pub(super) struct InsertOpenModal {
    browser: FolderBrowser,
    file_name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
    open_requested: bool,
    pub(super) active: bool,
    inspected_path: Option<String>,
    pub(super) preview: Option<LoadedIFeature>,
    load_error: Option<String>,
}

impl Default for InsertOpenModal {
    fn default() -> Self {
        let folders: Rc<dyn GuiFolders> = Rc::new(NativeFolders);
        let mut browser = FolderBrowser::new(folders);
        browser.folders_select_first = true;
        Self {
            browser,
            file_name: String::new(),
            types: FileTypeList::ifeatures(),
            file_type: 0,
            escape: DialogEscape::default(),
            open_requested: false,
            active: false,
            inspected_path: None,
            preview: None,
            load_error: None,
        }
    }
}

impl InsertOpenModal {
    pub(super) fn open_in(&mut self, initial_dir: Option<&Path>) {
        if let Some(dir) = initial_dir.filter(|path| path.is_dir()) {
            self.browser.folder = dir.display().to_string();
        } else {
            self.browser.reset();
        }
        self.file_name.clear();
        self.file_type = 0;
        self.inspected_path = None;
        self.preview = None;
        self.load_error = None;
        self.browser.begin_showing();
        self.browser.refresh();
        self.escape = DialogEscape::default();
        self.open_requested = true;
        self.active = true;
    }

    pub(super) fn is_opening(&self) -> bool {
        self.active && (self.open_requested || self.browser.selection_redraw)
    }

    pub(super) fn close(&mut self) {
        self.active = false;
        self.open_requested = false;
        self.file_name.clear();
        self.inspected_path = None;
        self.preview = None;
        self.load_error = None;
    }

    pub(super) fn selected_filename(&self) -> Option<String> {
        let trimmed = self.file_name.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> OpenOutcome {
        if !self.active {
            return OpenOutcome::Pending;
        }
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(OPEN_TITLE);
        }
        center_dialog(ui, OPEN_SIZE);
        let Some(_modal) = ui.begin_modal_popup(OPEN_TITLE) else {
            return OpenOutcome::Pending;
        };
        let filter = self.types.filter(self.file_type);
        let mut chosen = None;
        ui.child_window("##insert-ifeature-browser-col")
            .size([BROWSER_COLUMN_WIDTH, 340.])
            .border(false)
            .build(|| {
                chosen = self.browser.controls(ui, "Look in", filter);
            });
        if let Some(picked) = chosen {
            self.file_name = picked;
        }
        self.refresh_preview_if_needed();
        ui.same_line();
        self.draw_preview_pane(ui);

        if let FileRequest::Open(file) = self.browser.take_request() {
            self.file_name = file;
            self.refresh_preview_if_needed();
            if let Some(loaded) = self.preview.clone() {
                ui.close_current_popup();
                self.close();
                return OpenOutcome::Opened(loaded);
            }
        }
        ui.separator();
        let submitted = file_name_field(ui, &mut self.file_name);
        file_type_field(ui, &self.types, &mut self.file_type);
        self.refresh_preview_if_needed();
        let can_open =
            self.browser.highlighted_folder().is_some() || !self.file_name.trim().is_empty();
        let end = dialog_buttons(ui, "Open", can_open, submitted, &mut self.escape);
        match end {
            Some(DialogEnd::Accepted) if can_open => {
                if self.browser.enter_highlighted_folder() {
                    return OpenOutcome::Pending;
                }
                self.refresh_preview_if_needed();
                if let Some(loaded) = self.preview.clone() {
                    ui.close_current_popup();
                    self.close();
                    OpenOutcome::Opened(loaded)
                } else {
                    OpenOutcome::Pending
                }
            }
            Some(DialogEnd::Cancelled) => {
                ui.close_current_popup();
                self.close();
                OpenOutcome::Cancelled
            }
            _ => OpenOutcome::Pending,
        }
    }

    fn refresh_preview_if_needed(&mut self) {
        let candidate = self.file_name.trim();
        if candidate.is_empty() {
            self.inspected_path = None;
            self.preview = None;
            self.load_error = None;
            return;
        }
        let resolved = if Path::new(candidate).is_absolute() {
            candidate.to_owned()
        } else {
            full_path(&self.browser.folder, candidate)
        };
        if self.inspected_path.as_deref() == Some(resolved.as_str()) {
            return;
        }
        self.inspected_path = Some(resolved.clone());
        match load_ifeature_file(Path::new(&resolved)) {
            Ok(loaded) => {
                self.preview = Some(loaded);
                self.load_error = None;
            }
            Err(cause) => {
                self.preview = None;
                self.load_error = Some(cause);
            }
        }
    }

    fn draw_preview_pane(&self, ui: &Ui) {
        ui.child_window("##insert-ifeature-preview-pane")
            .size([PREVIEW_WIDTH, 340.])
            .border(true)
            .build(|| {
                ui.text("Preview");
                ui.separator();
                let Some(loaded) = &self.preview else {
                    if let Some(err) = &self.load_error {
                        ui.text_wrapped(err);
                    } else {
                        ui.text_disabled("Select an iFeature file");
                    }
                    return;
                };
                draw_ifeature_thumbnail(ui);
                ui.dummy([0., 6.]);
                ui.text_wrapped(&loaded.filename);
                ui.text_disabled(&loaded.kind_label);
                ui.text_disabled(format!("Features: {}", loaded.selected_features.len()));
                ui.text_disabled(format!("Parameters: {}", loaded.size_parameters.len()));
            });
    }
}

fn draw_ifeature_thumbnail(ui: &Ui) {
    let origin = ui.cursor_screen_pos();
    let box_size = [168., 112.];
    let dl = ui.get_window_draw_list();
    let max = [origin[0] + box_size[0], origin[1] + box_size[1]];
    dl.add_rect(origin, max, [0.14, 0.16, 0.21, 1.0])
        .filled(true)
        .rounding(4.0)
        .build();
    dl.add_rect(origin, max, [0.30, 0.34, 0.44, 1.0])
        .rounding(4.0)
        .build();
    let cx = origin[0] + box_size[0] * 0.5;
    let cy = origin[1] + box_size[1] * 0.54;
    let top = [
        [cx, cy - 26.],
        [cx + 46., cy - 4.],
        [cx, cy + 18.],
        [cx - 46., cy - 4.],
    ];
    dl.add_polyline(top.to_vec(), [0.51, 0.45, 0.98, 1.0])
        .thickness(2.0)
        .build();
    let inner = [
        [cx, cy - 14.],
        [cx + 26., cy - 2.],
        [cx, cy + 10.],
        [cx - 26., cy - 2.],
    ];
    dl.add_polyline(inner.to_vec(), [0.13, 0.77, 0.37, 1.0])
        .thickness(2.0)
        .build();
    ui.dummy(box_size);
}

fn load_ifeature_file(path: &Path) -> Result<LoadedIFeature, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|cause| format!("cannot read {}: {cause}", path.display()))?;
    let parsed: RawIFeaturePackage =
        serde_json::from_str(&raw).map_err(|cause| format!("invalid iFeature file: {cause}"))?;
    let filename = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let display_name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| filename.clone());
    let kind_label = if parsed.ifeature_type == "SheetMetalPunch" {
        "Sheet Metal Punch".to_owned()
    } else {
        "Standard iFeature".to_owned()
    };
    let size_parameters = parsed
        .size_parameters
        .into_iter()
        .map(|row| GuiInsertIFeatureSizeRow {
            name: row.name,
            value: row.value,
            limit: row.limit,
            prompt: row.prompt,
        })
        .collect();
    let mut position_geometry: Vec<GuiInsertIFeaturePositionRow> = parsed
        .position_geometry
        .into_iter()
        .map(|row| GuiInsertIFeaturePositionRow {
            name: row.name,
            prompt: row.prompt,
        })
        .collect();
    if position_geometry.is_empty() {
        position_geometry.push(GuiInsertIFeaturePositionRow {
            name: "Sketch Plane".to_owned(),
            prompt: "Pick Sketch Plane".to_owned(),
        });
    }
    Ok(LoadedIFeature {
        path: path.display().to_string(),
        filename,
        display_name,
        kind_label,
        selected_features: parsed.selected_features,
        size_parameters,
        position_geometry,
    })
}

/// Transient modal reporting a failed iFeature placement or update.
#[derive(Default)]
pub(super) struct PlacementErrorModal {
    open_requested: bool,
    pub(super) active: bool,
    pub(super) headline: String,
    cause: String,
    dismiss_label: String,
    escape: DialogEscape,
}

impl PlacementErrorModal {
    pub(super) fn request(&mut self, headline: String, cause: String, dismiss_label: &str) {
        self.headline = headline;
        self.cause = cause;
        self.dismiss_label = dismiss_label.to_owned();
        self.open_requested = true;
        self.active = true;
        self.escape = DialogEscape::default();
    }

    pub(super) fn is_opening(&self) -> bool {
        self.active && self.open_requested
    }

    pub(super) fn close(&mut self) {
        self.active = false;
        self.open_requested = false;
        self.headline.clear();
        self.cause.clear();
        self.dismiss_label.clear();
    }

    /// Returns `true` when the user dismissed the error modal.
    pub(super) fn draw(&mut self, ui: &Ui) -> bool {
        if !self.active {
            return false;
        }
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(ERROR_TITLE);
        }
        center_dialog(ui, [480., 180.]);
        let Some(_modal) = ui.begin_modal_popup(ERROR_TITLE) else {
            return false;
        };
        ui.text_wrapped(&self.headline);
        if !self.cause.is_empty() {
            ui.dummy([0., 4.]);
            ui.text_disabled(&self.cause);
        }
        ui.dummy([0., 12.]);
        ui.separator();
        ui.dummy([0., 4.]);
        let label = if self.dismiss_label.is_empty() {
            "Cancel"
        } else {
            &self.dismiss_label
        };
        let dismissed = widget_abi::button(ui, label, [84., 28.]) || self.escape.pressed(ui);
        if dismissed {
            self.active = false;
            ui.close_current_popup();
            return true;
        }
        false
    }
}
