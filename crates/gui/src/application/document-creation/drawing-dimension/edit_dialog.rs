// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Edit Dimension dialog for drawing general dimensions (Text, Precision and Tolerance, Inspection Dimension).
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::drawing::{
    DrawingDimensionDefinition, DrawingDimensionStyle, DrawingInspectionShape,
    DrawingTextAlignment, DrawingToleranceMethod, iso_hole_fit_deviations_mm,
};

pub(crate) const EDIT_DIMENSION_WINDOW: &str = "Edit Dimension###drawing-edit-dimension";
const WINDOW_WIDTH: f32 = 380.0;
const WINDOW_HEIGHT: f32 = 340.0;
const HOLE_FITS: [&str; 7] = ["H6", "H7", "H8", "H9", "H11", "G7", "JS7"];
const SHAFT_FITS: [&str; 6] = ["h6", "h7", "h8", "g6", "f7", "js6"];
const PRECISION_LABELS: [&str; 9] = [
    "0",
    "0.1",
    "0.12",
    "0.123",
    "0.1234",
    "0.12345",
    "0.123456",
    "0.1234567",
    "0.12345678",
];

/// Active tab in the Edit Dimension dialog; remembered across openings in the session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum EditDimensionTab {
    #[default]
    Text,
    PrecisionAndTolerance,
    InspectionDimension,
}

impl EditDimensionTab {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::PrecisionAndTolerance => "Precision and Tolerance",
            Self::InspectionDimension => "Inspection Dimension",
        }
    }
}

/// Outcome returned when Edit Dimension closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EditDimensionOutcome {
    Accepted,
    Cancelled,
}

/// Owns the dockable Edit Dimension dialog state and live preview draft.
pub(crate) struct EditDimensionDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    is_new: bool,
    pub(crate) active_tab: EditDimensionTab,
    working: Option<DrawingDimensionDefinition>,
    upper_text: String,
    lower_text: String,
}

impl Default for EditDimensionDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            is_new: false,
            active_tab: EditDimensionTab::Text,
            working: None,
            upper_text: "0.00".into(),
            lower_text: "0.00".into(),
        }
    }
}

impl DockableWindow for EditDimensionDialog {}

impl EditDimensionDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(EDIT_DIMENSION_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open && self.working.is_some()
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state.set_open(self.is_open());
    }

    pub(crate) fn preview_dimension(&self) -> Option<&DrawingDimensionDefinition> {
        self.open.then_some(self.working.as_ref()).flatten()
    }

    /// Open Edit Dimension for a newly created or existing dimension, using the last-used tab unless overridden.
    pub(crate) fn open_for(
        &mut self,
        document: u64,
        dimension: DrawingDimensionDefinition,
        is_new: bool,
        override_tab: Option<EditDimensionTab>,
    ) {
        self.document = Some(document);
        self.is_new = is_new;
        if let Some(tab) = override_tab {
            self.active_tab = tab;
        }
        self.upper_text = format!("{:.2}", dimension.upper_tolerance);
        self.lower_text = format!("{:.2}", dimension.lower_tolerance);
        self.working = Some(dimension);
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.working = None;
        self.document = None;
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        edit_when_created: &mut bool,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<EditDimensionOutcome> {
        if !self.is_open() {
            return None;
        }
        let doc_id = self.document?;
        let style = state
            .drawing_documents
            .get(&doc_id)
            .map(|doc| {
                let sname = self.working.as_ref().and_then(|d| d.style_name.as_deref());
                doc.resolve_dimension_style(sname)
            })
            .unwrap_or_else(|| {
                DrawingDimensionStyle::for_standard(oblikovati_api::types::DRAFTING_ISO)
            });

        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, EDIT_DIMENSION_WINDOW, &mut keep_open)
            .size(
                [WINDOW_WIDTH, WINDOW_HEIGHT],
                imgui::Condition::FirstUseEver,
            )
            .begin();
        if let Some(_win) = _token {
            self.draw_tab_strip(ui);
            ui.separator();
            match self.active_tab {
                EditDimensionTab::Text => self.draw_text_tab(ui),
                EditDimensionTab::PrecisionAndTolerance => self.draw_precision_tab(ui, &style),
                EditDimensionTab::InspectionDimension => self.draw_inspection_tab(ui),
            }
            ui.separator();
            ui.checkbox("Edit dimension when created", edit_when_created);
            if ui.button("OK") {
                if let Some(dim) = self.working.clone() {
                    let action = if self.is_new {
                        GuiDrawingDimensionAction::Create {
                            drawing: doc_id,
                            dimension: Box::new(dim),
                        }
                    } else {
                        GuiDrawingDimensionAction::Update {
                            drawing: doc_id,
                            dimension: Box::new(dim),
                        }
                    };
                    actions.push(GuiShellAction::DrawingDimension(action));
                }
                self.close();
                outcome = Some(EditDimensionOutcome::Accepted);
            }
            ui.same_line();
            if ui.button("Cancel") {
                self.close();
                outcome = Some(EditDimensionOutcome::Cancelled);
            }
        }
        if !keep_open && self.open {
            self.close();
            outcome = Some(EditDimensionOutcome::Cancelled);
        }
        outcome
    }

    fn draw_tab_strip(&mut self, ui: &Ui) {
        for (idx, tab) in [
            EditDimensionTab::Text,
            EditDimensionTab::PrecisionAndTolerance,
            EditDimensionTab::InspectionDimension,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line();
            }
            let selected = self.active_tab == tab;
            let btn_id = format!("{}##dim-edit-tab-{idx}", tab.label());
            if selected {
                let _c = ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]);
                if ui.button(&btn_id) {
                    self.active_tab = tab;
                }
            } else if ui.button(&btn_id) {
                self.active_tab = tab;
            }
        }
    }

    fn draw_text_tab(&mut self, ui: &Ui) {
        let Some(dim) = self.working.as_mut() else {
            return;
        };
        ui.text("Alignment:");
        ui.same_line();
        for (label, align) in [
            ("Left", DrawingTextAlignment::Left),
            ("Center", DrawingTextAlignment::Center),
            ("Right", DrawingTextAlignment::Right),
        ] {
            let active = dim.text_alignment == align;
            if active {
                let _c = ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]);
                if ui.small_button(label) {
                    dim.text_alignment = align;
                }
            } else if ui.small_button(label) {
                dim.text_alignment = align;
            }
            ui.same_line();
        }
        ui.new_line();

        let prev_hide = dim.hide_dimension_value;
        if ui.checkbox("Hide Dimension Value", &mut dim.hide_dimension_value)
            && dim.hide_dimension_value != prev_hide
        {
            if dim.hide_dimension_value {
                dim.text_template = dim.text_template.replace("<<>>", "");
            } else if !dim.text_template.contains("<<>>") {
                dim.text_template = format!("<<>>{}", dim.text_template);
            }
        }

        ui.text("Symbols:");
        ui.same_line();
        for sym in ["\u{00D8}", "\u{00B1}", "\u{00B0}", "R", "\u{25A1}"] {
            if ui.small_button(sym) {
                dim.text_template.push_str(sym);
            }
            ui.same_line();
        }
        ui.new_line();

        ui.input_text_multiline("##dim-text-area", &mut dim.text_template, [356.0, 92.0])
            .build();
    }

    fn draw_precision_tab(&mut self, ui: &Ui, style: &DrawingDimensionStyle) {
        let Some(dim) = self.working.as_mut() else {
            return;
        };
        let model_val = dim.model_value_in_style_units(style);
        ui.text(format!("Model Value: {model_val:.3}"));

        ui.checkbox(
            "Override Displayed Value",
            &mut dim.override_displayed_value,
        );
        {
            let _dis = ui.begin_disabled(!dim.override_displayed_value);
            ui.set_next_item_width(140.0);
            ui.input_text("Displayed Value", &mut dim.displayed_value_override)
                .build();
        }

        ui.set_next_item_width(220.0);
        if let Some(_combo) = ui.begin_combo_with_flags(
            "Tolerance Method",
            dim.tolerance_method.label(),
            imgui::ComboBoxFlags::HEIGHT_LARGEST,
        ) {
            for method in DrawingToleranceMethod::ALL {
                let selected = dim.tolerance_method == method;
                if ui
                    .selectable_config(method.label())
                    .selected(selected)
                    .build()
                {
                    dim.tolerance_method = method;
                }
            }
        }

        let (upper_enabled, lower_enabled, show_na, hole_enabled, shaft_enabled, show_fit_calc) =
            tolerance_field_states(dim.tolerance_method);

        if show_na {
            let mut na_up = String::from("N/A");
            let mut na_lo = String::from("N/A");
            let _dis = ui.begin_disabled(true);
            ui.set_next_item_width(110.0);
            ui.input_text("Upper", &mut na_up).read_only(true).build();
            ui.same_line();
            ui.set_next_item_width(110.0);
            ui.input_text("Lower", &mut na_lo).read_only(true).build();
        } else if show_fit_calc {
            let (up_mm, lo_mm) = iso_hole_fit_deviations_mm(&dim.hole_fit, dim.model_value_mm);
            let mut calc_up = format!("{:+.3}", style.linear_unit.from_mm(up_mm));
            let mut calc_lo = format!("{:+.3}", style.linear_unit.from_mm(lo_mm));
            let _dis = ui.begin_disabled(true);
            ui.set_next_item_width(110.0);
            ui.input_text("Upper", &mut calc_up).read_only(true).build();
            ui.same_line();
            ui.set_next_item_width(110.0);
            ui.input_text("Lower", &mut calc_lo).read_only(true).build();
        } else {
            {
                let _dis = ui.begin_disabled(!upper_enabled);
                ui.set_next_item_width(110.0);
                if ui.input_text("Upper", &mut self.upper_text).build()
                    && let Ok(v) = self.upper_text.trim().parse::<f64>()
                {
                    dim.upper_tolerance = v;
                }
            }
            ui.same_line();
            {
                let _dis = ui.begin_disabled(!lower_enabled);
                ui.set_next_item_width(110.0);
                if ui.input_text("Lower", &mut self.lower_text).build()
                    && let Ok(v) = self.lower_text.trim().parse::<f64>()
                {
                    dim.lower_tolerance = v;
                }
            }
        }

        if hole_enabled || shaft_enabled {
            {
                let _dis = ui.begin_disabled(!hole_enabled);
                ui.set_next_item_width(100.0);
                if let Some(_c) = ui.begin_combo_with_flags(
                    "Hole",
                    &dim.hole_fit,
                    imgui::ComboBoxFlags::HEIGHT_LARGEST,
                ) {
                    for fit in HOLE_FITS {
                        let sel = dim.hole_fit == fit;
                        if ui.selectable_config(fit).selected(sel).build() {
                            dim.hole_fit = fit.to_owned();
                        }
                    }
                }
            }
            ui.same_line();
            {
                let _dis = ui.begin_disabled(!shaft_enabled);
                let preview = if shaft_enabled {
                    dim.shaft_fit.as_str()
                } else {
                    "N/A"
                };
                ui.set_next_item_width(100.0);
                if let Some(_c) = ui.begin_combo("Shaft", preview) {
                    for fit in SHAFT_FITS {
                        let sel = dim.shaft_fit == fit;
                        if ui.selectable_config(fit).selected(sel).build() {
                            dim.shaft_fit = fit.to_owned();
                        }
                    }
                }
            }
        }

        let current_prec = dim.effective_precision(style).min(8);
        ui.set_next_item_width(130.0);
        if let Some(_c) = ui.begin_combo_with_flags(
            "Primary Unit",
            PRECISION_LABELS[current_prec],
            imgui::ComboBoxFlags::HEIGHT_LARGEST,
        ) {
            for (idx, label) in PRECISION_LABELS.iter().enumerate() {
                if ui
                    .selectable_config(label)
                    .selected(current_prec == idx)
                    .build()
                {
                    dim.precision = Some(idx as u8);
                }
            }
        }
        let tol_prec = (dim.tolerance_precision as usize).min(8);
        ui.set_next_item_width(130.0);
        if let Some(_c) = ui.begin_combo("Primary Tolerance", PRECISION_LABELS[tol_prec]) {
            for (idx, label) in PRECISION_LABELS.iter().enumerate() {
                if ui
                    .selectable_config(label)
                    .selected(tol_prec == idx)
                    .build()
                {
                    dim.tolerance_precision = idx as u8;
                }
            }
        }
    }

    fn draw_inspection_tab(&mut self, ui: &Ui) {
        let Some(dim) = self.working.as_mut() else {
            return;
        };
        ui.checkbox(
            "Inspection Dimension##chk-inspection",
            &mut dim.inspection_enabled,
        );
        let _dis = ui.begin_disabled(!dim.inspection_enabled);
        ui.text("Shape:");
        for (label, shape) in [
            ("None", DrawingInspectionShape::None),
            ("Rounded", DrawingInspectionShape::Rounded),
            ("Angular", DrawingInspectionShape::Angular),
        ] {
            ui.same_line();
            if ui.radio_button_bool(label, dim.inspection_shape == shape) {
                dim.inspection_shape = shape;
            }
        }
        ui.set_next_item_width(180.0);
        ui.input_text("Label", &mut dim.inspection_label).build();
        ui.set_next_item_width(180.0);
        ui.input_text("Inspection Rate", &mut dim.inspection_rate)
            .build();
    }
}

/// Returns `(upper_enabled, lower_enabled, show_na, hole_enabled, shaft_enabled, show_fit_calc)`.
fn tolerance_field_states(method: DrawingToleranceMethod) -> (bool, bool, bool, bool, bool, bool) {
    match method {
        DrawingToleranceMethod::Symmetric => (true, false, false, false, false, false),
        DrawingToleranceMethod::Deviation
        | DrawingToleranceMethod::LimitsStacked
        | DrawingToleranceMethod::LimitsLinear => (true, true, false, false, false, false),
        DrawingToleranceMethod::LimitsFitsStacked | DrawingToleranceMethod::LimitsFitsLinear => {
            (false, false, true, true, true, false)
        }
        DrawingToleranceMethod::LimitsFitsShowSize
        | DrawingToleranceMethod::LimitsFitsShowTolerance => {
            (false, false, false, true, false, true)
        }
        _ => (false, false, false, false, false, false),
    }
}
