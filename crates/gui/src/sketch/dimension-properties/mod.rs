// SPDX-License-Identifier: GPL-2.0-only
//! Dimension Properties dockable dialog (Dimension Settings + Document Settings tabs).
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDimensionAction, GuiShellAction};
use imgui::{Condition, Key, Ui};
use oblikovati_api::types::{
    MODEL_VALUE_NOMINAL, ModelValueType, TOLERANCE_DEFAULT, TOLERANCE_DEVIATION,
    TOLERANCE_LIMITS_FITS_SHOW_SIZE, TOLERANCE_SYMMETRIC, Tolerance, ToleranceType,
};
use oblikovati_foundation::ToleranceFormat;

mod doc_settings_tab;
mod fields;
pub mod types;
pub use types::{
    GuiDimensionPropertiesEdit, GuiDimensionPropertiesSnapshot, GuiDocumentDimensionSettings,
};

const TITLE: &str = "Dimension Properties";
const FAILURE_MODAL: &str = "Set Dimension and Tolerance Settings";
pub(super) const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.];
pub(super) const NOMINAL_YELLOW: [f32; 4] = [0.95, 0.85, 0.2, 1.];

#[derive(Default)]
pub(crate) struct GuiDimensionPropertiesDialog {
    dock: crate::dockable_lifecycle::DockableState,
    open_key: Option<(u64, u64)>,
    snapshot: Option<GuiDimensionPropertiesSnapshot>,
    pub(super) name: String,
    pub(super) focus_name: bool,
    pub(super) precision: i64,
    pub(super) tol_type: ToleranceType,
    pub(super) upper_text: String,
    pub(super) lower_text: String,
    pub(super) upper_negative: bool,
    pub(super) lower_negative: bool,
    pub(super) hole: String,
    pub(super) shaft: String,
    pub(super) selection: ModelValueType,
    pub(super) committed_selection: ModelValueType,
    pub(super) committed_tolerance: Tolerance,
    committed_std_tol_display: Option<String>,
    pub(super) dim_dirty: bool,
    doc_draft: doc_settings_tab::DocSettingsDraft,
    select_dim_tab: bool,
    failure_detail: Option<String>,
    failure_requested: bool,
    failure_expanded: bool,
}

impl DockableWindow for GuiDimensionPropertiesDialog {}

impl GuiDimensionPropertiesDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock)
    }

    pub(crate) fn had_keyboard(&self) -> bool {
        self.open_key.is_some() || self.failure_detail.is_some()
    }

    pub(crate) fn report_failure(&mut self, detail: String) {
        self.failure_detail = Some(detail);
        self.failure_requested = true;
        self.failure_expanded = false;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        let Some(snap) = state.dimension_properties.as_ref() else {
            self.open_key = None;
            self.snapshot = None;
            self.dock.set_open(false);
            return;
        };
        let key = (snap.document, snap.parameter);
        if self.open_key != Some(key) {
            self.load_snapshot(snap, true);
            self.open_key = Some(key);
            self.dock.set_open(true);
        } else if self.snapshot.as_ref() != Some(snap) {
            self.refresh_committed(snap);
        }
    }

    fn load_snapshot(&mut self, snap: &GuiDimensionPropertiesSnapshot, fresh_open: bool) {
        self.snapshot = Some(snap.clone());
        self.name.clone_from(&snap.name);
        self.focus_name = fresh_open;
        self.select_dim_tab = fresh_open;
        self.precision = snap.precision;
        self.tol_type = if snap.tolerance.type_.0 == 0 {
            TOLERANCE_DEFAULT
        } else {
            snap.tolerance.type_
        };
        self.hole = if snap.tolerance.hole_tolerance.is_empty() {
            "N/A".into()
        } else {
            snap.tolerance.hole_tolerance.clone()
        };
        self.shaft = if snap.tolerance.shaft_tolerance.is_empty() {
            "N/A".into()
        } else {
            snap.tolerance.shaft_tolerance.clone()
        };
        self.selection = if snap.model_value_type.0 == 0 {
            MODEL_VALUE_NOMINAL
        } else {
            snap.model_value_type
        };
        self.committed_selection = self.selection;
        self.committed_tolerance = snap.tolerance.clone();
        self.doc_draft.load(&snap.document_settings);
        let eff_prec = self.effective_precision(snap);
        let std_raw = if snap.is_angle {
            &snap.document_settings.angular_standard_tolerance
        } else {
            &snap.document_settings.linear_standard_tolerance
        };
        self.committed_std_tol_display = if snap.document_settings.use_standard_tolerances {
            ToleranceFormat::standard_tolerance_for_precision(std_raw, eff_prec)
        } else {
            None
        };
        self.sync_bound_texts(snap);
        self.dim_dirty = false;
    }

    fn refresh_committed(&mut self, snap: &GuiDimensionPropertiesSnapshot) {
        self.snapshot = Some(snap.clone());
        self.committed_selection = if snap.model_value_type.0 == 0 {
            MODEL_VALUE_NOMINAL
        } else {
            snap.model_value_type
        };
        self.committed_tolerance = snap.tolerance.clone();
        self.doc_draft.load(&snap.document_settings);
        if self.committed_std_tol_display.is_none()
            && snap.document_settings.use_standard_tolerances
        {
            let eff_prec = self.effective_precision(snap);
            let std_raw = if snap.is_angle {
                &snap.document_settings.angular_standard_tolerance
            } else {
                &snap.document_settings.linear_standard_tolerance
            };
            self.committed_std_tol_display =
                ToleranceFormat::standard_tolerance_for_precision(std_raw, eff_prec);
            if self.committed_std_tol_display.is_some() {
                self.sync_bound_texts(snap);
                self.dim_dirty = false;
                return;
            }
        }
        let keep_default_std =
            self.tol_type == TOLERANCE_DEFAULT && self.committed_std_tol_display.is_some();
        if !keep_default_std && self.upper_valid() && self.lower_valid() {
            self.sync_bound_texts(snap);
        }
        self.dim_dirty = false;
    }

    pub(super) fn effective_precision(&self, snap: &GuiDimensionPropertiesSnapshot) -> i64 {
        if self.precision > 0 {
            self.precision
        } else if snap.is_angle {
            snap.document_settings.angular_dimension_precision
        } else {
            snap.document_settings.linear_dimension_precision
        }
    }

    fn sync_bound_texts(&mut self, snap: &GuiDimensionPropertiesSnapshot) {
        let digits = self.effective_precision(snap).clamp(0, 8) as usize;
        let unit = &snap.display_unit;
        let comma = snap.decimal_comma;
        if self.tol_type == TOLERANCE_DEFAULT {
            let val = self
                .committed_std_tol_display
                .as_deref()
                .and_then(types::parse_numeric_field)
                .unwrap_or(0.0);
            let text = types::format_with_unit(val, digits, unit, comma);
            self.upper_text = text.clone();
            self.lower_text = text;
            self.upper_negative = false;
            self.lower_negative = false;
            return;
        }
        let up_disp =
            types::working_to_display(snap.tolerance.upper, snap.is_angle, snap.working_scale);
        let lo_disp =
            types::working_to_display(snap.tolerance.lower, snap.is_angle, snap.working_scale);
        if types::is_absolute_limits(self.tol_type)
            || self.tol_type == TOLERANCE_LIMITS_FITS_SHOW_SIZE
        {
            self.upper_text =
                types::format_with_unit(snap.nominal_display + up_disp, digits, unit, comma);
            self.lower_text =
                types::format_with_unit(snap.nominal_display + lo_disp, digits, unit, comma);
            self.upper_negative = false;
            self.lower_negative = false;
        } else if self.tol_type == TOLERANCE_DEVIATION || types::is_fit_type(self.tol_type) {
            self.upper_negative = up_disp < -1e-12;
            self.lower_negative = lo_disp < -1e-12;
            self.upper_text = types::format_with_unit(up_disp.abs(), digits, unit, comma);
            self.lower_text = types::format_with_unit(lo_disp.abs(), digits, unit, comma);
        } else if self.tol_type == TOLERANCE_SYMMETRIC {
            let text = types::format_with_unit(up_disp.abs(), digits, unit, comma);
            self.upper_text = text.clone();
            self.lower_text = text;
            self.upper_negative = false;
            self.lower_negative = false;
        } else {
            let zero = types::format_with_unit(0.0, digits, unit, comma);
            self.upper_text = zero.clone();
            self.lower_text = zero;
            self.upper_negative = false;
            self.lower_negative = false;
        }
    }

    pub(super) fn upper_valid(&self) -> bool {
        types::parse_numeric_field(&self.upper_text).is_some()
    }

    pub(super) fn lower_valid(&self) -> bool {
        types::parse_numeric_field(&self.lower_text).is_some()
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        request: &crate::GuiFrameRequest,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(&request.commands);
        let Some(snap) = self.snapshot.clone() else {
            return;
        };
        let mut window_open = true;
        crate::widget_abi::window_size(ui, [540., 560.], Condition::FirstUseEver);
        Self::dockable_window(ui, TITLE, &mut window_open).build(|| {
            if let Some(_tabs) = ui.tab_bar("##dim-props-tabs") {
                let dim_flags = if std::mem::take(&mut self.select_dim_tab) {
                    imgui::TabItemFlags::SET_SELECTED
                } else {
                    imgui::TabItemFlags::empty()
                };
                if let Some(_dim) = ui.tab_item_with_flags("Dimension Settings", None, dim_flags) {
                    self.draw_dim_settings(ui, &snap);
                }
                if let Some(_doc) = ui.tab_item("Document Settings") {
                    self.doc_draft.draw(ui);
                }
            }
            ui.separator();
            if self.draw_footer(ui, &snap, actions) {
                actions.push(GuiShellAction::Dimension(
                    GuiDimensionAction::CloseProperties,
                ));
            }
            self.draw_failure_modal(ui);
        });
        if !window_open {
            actions.push(GuiShellAction::Dimension(
                GuiDimensionAction::CloseProperties,
            ));
        }
    }

    fn draw_footer(
        &mut self,
        ui: &Ui,
        snap: &GuiDimensionPropertiesSnapshot,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let dirty = self.dim_dirty || self.doc_draft.dirty;
        if crate::widget_abi::button(ui, "OK", [0., 0.]) {
            self.emit_apply(snap, actions);
            return true;
        }
        ui.same_line();
        {
            let _dis = ui.begin_disabled(!dirty);
            if crate::widget_abi::button(ui, "Apply", [0., 0.]) {
                self.emit_apply(snap, actions);
            }
        }
        ui.same_line();
        crate::widget_abi::button(ui, "Cancel", [0., 0.])
            || (self.failure_detail.is_none()
                && ui.is_window_focused()
                && ui.is_key_pressed_no_repeat(Key::Escape))
    }

    fn emit_apply(
        &mut self,
        snap: &GuiDimensionPropertiesSnapshot,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.doc_draft.dirty {
            actions.push(GuiShellAction::Dimension(
                GuiDimensionAction::ApplyDocumentSettings(self.doc_draft.to_settings()),
            ));
            self.doc_draft.dirty = false;
        }
        if self.dim_dirty
            && let Some(edit) = self.build_dim_edit(snap)
        {
            actions.push(GuiShellAction::Dimension(
                GuiDimensionAction::ApplyProperties(edit),
            ));
            self.dim_dirty = false;
        }
    }

    fn draw_failure_modal(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.failure_requested) {
            ui.open_popup(FAILURE_MODAL);
        }
        crate::widget_abi::window_size(ui, [500., 180.], Condition::FirstUseEver);
        let Some(_popup) = ui.begin_modal_popup(FAILURE_MODAL) else {
            return;
        };
        ui.text(
            "Set Dimension and Tolerance Settings: problems encountered while executing this command.",
        );
        if ui.collapsing_header("Details", imgui::TreeNodeFlags::empty()) || self.failure_expanded {
            self.failure_expanded = true;
            if let Some(detail) = &self.failure_detail {
                ui.text_wrapped(detail);
            }
        }
        if crate::widget_abi::button(ui, "Cancel", [0., 0.])
            || ui.is_key_pressed_no_repeat(Key::Escape)
        {
            ui.close_current_popup();
            self.failure_detail = None;
            self.failure_expanded = false;
            self.focus_name = true;
        }
    }
}

/// Sketch canvas context-menu submenu for changing the document dimension display mode.
pub(crate) fn dimension_display_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_menu("Dimension Display") else {
        return;
    };
    let current = if state.dimension_display_type.0 == 0 {
        oblikovati_api::types::DIMENSION_DISPLAY_VALUE
    } else {
        state.dimension_display_type
    };
    for (mode, label) in types::CONTEXT_DISPLAY_MODES {
        if ui.menu_item_config(label).selected(current == mode).build() {
            actions.push(GuiShellAction::Dimension(
                GuiDimensionAction::SetDisplayType(mode),
            ));
        }
    }
}
