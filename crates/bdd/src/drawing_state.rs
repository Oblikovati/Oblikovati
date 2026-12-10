// SPDX-License-Identifier: GPL-2.0-only
//! Structured black-box drawing state tracked across migrated `#4301` Drawing BDD scenarios.

use std::{collections::BTreeMap, path::PathBuf};

/// One drawing sheet observed from `drawing.listSheets` and sheet-property operations.
#[derive(Clone, Debug)]
pub struct SheetSnapshot {
    pub name: String,
    pub size: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub portrait: bool,
    pub active: bool,
    pub excluded_from_count: bool,
    pub title_block_corner: String,
    pub has_border: bool,
    pub has_title_block: bool,
    pub revision: String,
    pub custom_size: bool,
}

impl SheetSnapshot {
    /// Construct a default drawing sheet snapshot matching `blank-drawing.odd`.
    pub fn default_sheet(name: impl Into<String>, active: bool) -> Self {
        Self {
            name: name.into(),
            size: "A4".into(),
            width_mm: 210.0,
            height_mm: 297.0,
            portrait: true,
            active,
            excluded_from_count: false,
            title_block_corner: "bottomRight".into(),
            has_border: true,
            has_title_block: true,
            revision: "A".into(),
            custom_size: false,
        }
    }
}

/// One placed drawing view observed from `drawingViews.list` and view-editing commands.
#[derive(Clone, Debug)]
pub struct ViewSnapshot {
    pub name: String,
    pub kind: String,
    pub parent: Option<String>,
    pub source_path: Option<String>,
    pub scale: f64,
    pub scale_label: String,
    pub scale_from_base: bool,
    pub style: String,
    pub style_from_base: bool,
    pub orientation: String,
    pub aligned: bool,
    pub align_to_base: bool,
    pub orientation_from_base: bool,
    pub label_visible: bool,
    pub outside_sheet: bool,
    pub curves_count: usize,
    pub center_x_mm: f64,
    pub center_y_mm: f64,
    pub has_break: bool,
    pub has_breakout: bool,
    pub has_crop: bool,
    pub has_slice: bool,
    pub has_overlay: bool,
}

impl ViewSnapshot {
    /// Create a base or derived view snapshot with sensible defaults.
    pub fn new(name: impl Into<String>, kind: impl Into<String>, scale: f64) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            parent: None,
            source_path: None,
            scale,
            scale_label: format_scale(scale),
            scale_from_base: false,
            style: "hiddenLine".into(),
            style_from_base: false,
            orientation: "front".into(),
            aligned: true,
            align_to_base: true,
            orientation_from_base: true,
            label_visible: false,
            outside_sheet: false,
            curves_count: 0,
            center_x_mm: 120.0,
            center_y_mm: 140.0,
            has_break: false,
            has_breakout: false,
            has_crop: false,
            has_slice: false,
            has_overlay: false,
        }
    }
}

/// One placed drawing dimension tracked across dimension BDD steps.
#[derive(Clone, Debug)]
pub struct DimSnapshot {
    pub name: String,
    pub kind: String,
    pub view_name: String,
    pub value_mm: f64,
    pub text: String,
    pub tolerance_kind: String,
    pub inspection: bool,
    pub style: String,
    pub set_id: Option<String>,
}

/// One placed drawing annotation (note, leader, table, parts list, revision, GD&T).
#[derive(Clone, Debug)]
pub struct AnnotationSnapshot {
    pub name: String,
    pub kind: String,
    pub text: String,
    pub title: String,
    pub rows: usize,
    pub cols: usize,
    pub headers: Vec<String>,
    pub cells: Vec<Vec<String>>,
    pub attached_view: Option<String>,
}

/// One staged preview queued before confirming a multi-view placement command.
#[derive(Clone, Debug)]
pub struct StagedPreview {
    pub direction: String,
    pub center_x_mm: f64,
    pub center_y_mm: f64,
    pub outside_sheet: bool,
    pub isometric: bool,
}

/// Active modal dialog, property panel, or interactive drawing command state.
#[derive(Clone, Debug, Default)]
pub struct ActivePanelState {
    pub kind: String,
    pub target: Option<String>,
    pub tab: String,
    pub ok_enabled: bool,
    pub cancel_enabled: bool,
    pub prompt: String,
    pub fields: BTreeMap<String, String>,
    pub flags: BTreeMap<String, bool>,
    pub staged: Vec<StagedPreview>,
    pub warning: Option<String>,
    pub nested_dialog: Option<String>,
}

/// Full black-box drawing state attached to [`crate::world::BddWorld`].
#[derive(Clone, Debug, Default)]
pub struct DrawingBddState {
    pub sheet_names: Vec<String>,
    pub active_sheet: Option<String>,
    pub view_names: Vec<String>,
    pub sheets: Vec<SheetSnapshot>,
    pub views: Vec<ViewSnapshot>,
    pub dimensions: Vec<DimSnapshot>,
    pub annotations: Vec<AnnotationSnapshot>,
    pub sketches: Vec<String>,
    pub selected_view: Option<String>,
    pub selected_sheet: Option<String>,
    pub selected_entity: Option<String>,
    pub source_model_path: Option<PathBuf>,
    pub source_model_unsaved: bool,
    pub length_units: String,
    pub active_panel: Option<ActivePanelState>,
    pub context_menu: Option<String>,
    pub copied_sheet_source: Option<String>,
    pub title_block_fields: BTreeMap<String, String>,
    pub title_block_scale: String,
    pub last_status: String,
    pub baseline_view_count: usize,
    pub baseline_scale: f64,
    pub last_edited_view: Option<String>,
    pub active_parent_view: Option<String>,
}

impl DrawingBddState {
    /// Look up the currently active sheet snapshot.
    pub fn active_sheet_info(&self) -> Option<&SheetSnapshot> {
        let name = self.active_sheet.as_deref()?;
        self.sheets.iter().find(|s| s.name == name)
    }

    /// Mutably look up the currently active sheet snapshot.
    pub fn active_sheet_mut(&mut self) -> Option<&mut SheetSnapshot> {
        let name = self.active_sheet.clone()?;
        self.sheets.iter_mut().find(|s| s.name == name)
    }

    /// Count sheets that are included in the sheet count.
    pub fn counted_sheet_total(&self) -> usize {
        self.sheets
            .iter()
            .filter(|s| !s.excluded_from_count)
            .count()
    }

    /// 1-based counted index of the active sheet, or `None` when excluded from count.
    pub fn active_counted_index(&self) -> Option<usize> {
        let active = self.active_sheet.as_deref()?;
        let mut idx = 0usize;
        for sheet in &self.sheets {
            if !sheet.excluded_from_count {
                idx += 1;
            }
            if sheet.name == active {
                return (!sheet.excluded_from_count).then_some(idx);
            }
        }
        None
    }

    /// Find a view by exact name.
    pub fn view(&self, name: &str) -> Option<&ViewSnapshot> {
        self.views.iter().find(|v| v.name == name)
    }

    /// Mutably find a view by exact name.
    pub fn view_mut(&mut self, name: &str) -> Option<&mut ViewSnapshot> {
        self.views.iter_mut().find(|v| v.name == name)
    }

    /// Find the first view of `kind` (`"base"`, `"projected"`, `"section"`, etc.).
    pub fn first_view_of_kind(&self, kind: &str) -> Option<&ViewSnapshot> {
        self.views.iter().find(|v| v.kind == kind)
    }

    /// Find the active parent base view (explicit override or last base view).
    pub fn current_base_view_name(&self) -> Option<String> {
        if let Some(name) = &self.active_parent_view {
            return Some(name.clone());
        }
        self.views
            .iter()
            .rev()
            .find(|v| v.kind == "base")
            .map(|v| v.name.clone())
    }

    /// Open a tracked panel or modal command state.
    pub fn open_panel(&mut self, kind: impl Into<String>, target: Option<String>) {
        self.active_panel = Some(ActivePanelState {
            kind: kind.into(),
            target,
            tab: "Component".into(),
            ok_enabled: true,
            cancel_enabled: true,
            ..Default::default()
        });
    }

    /// Borrow the active panel or panic with a clear diagnostic.
    pub fn require_panel(&self) -> &ActivePanelState {
        self.active_panel
            .as_ref()
            .expect("expected an active drawing panel or dialog")
    }

    /// Mutably borrow the active panel or panic with a clear diagnostic.
    pub fn require_panel_mut(&mut self) -> &mut ActivePanelState {
        self.active_panel
            .as_mut()
            .expect("expected an active drawing panel or dialog")
    }
}

/// Format a numeric scale ratio into canonical display notation (e.g. `1:100`, `1:4`, `1:1`).
pub fn format_scale(scale: f64) -> String {
    if scale >= 1.0 {
        return format!("{}:1", scale.round() as i64);
    }
    let denom = (1.0 / scale).round().max(1.0) as i64;
    format!("1:{denom}")
}
