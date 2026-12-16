// SPDX-License-Identifier: GPL-2.0-only
//! Helical Curve dialog tabs, table-form parameter entry, and context menu.
use super::equation_curve_ui::draw_selected_line_menu;
use super::line_types::GuiSpatialLineState;
use super::types::{GuiHelicalCurveDefinition, GuiSpatialSketchAction};
use crate::GuiShellAction;
use imgui::Ui;
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

/// End condition dropdown choice on the Helix Ends tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiHelixEndCondition {
    #[default]
    Natural,
    Flat,
}

impl GuiHelixEndCondition {
    pub const ALL: [Self; 2] = [Self::Natural, Self::Flat];

    pub fn label(self) -> &'static str {
        match self {
            Self::Natural => "Natural",
            Self::Flat => "Flat",
        }
    }
}

/// One row in the variable/table-form Helical Curve parameter table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiHelicalCurveTableRow {
    pub pitch: String,
    pub revolutions: String,
    pub diameter: String,
    pub height: String,
}

impl GuiHelicalCurveTableRow {
    pub fn default_row() -> Self {
        Self {
            pitch: "10 mm".into(),
            revolutions: "1.000 ul".into(),
            diameter: "10 mm".into(),
            height: "10 mm".into(),
        }
    }
}

/// Live UI state published by `DesktopOwner` for Helical Curve authoring and selection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialHelixState {
    pub dialog_open: bool,
    pub definition: GuiHelicalCurveDefinition,
    pub pick_stage: u8,
    pub table_cell_editing: bool,
    pub selected_helix: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_helix_construction: bool,
    pub selected_helix_curvature: bool,
    pub selected_helix_axis: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_helix_diameter: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_helix: Option<(DocumentSketchId, SketchEntityId)>,
    pub diameter_annotations: Vec<([i32; 2], String, bool)>,
}

/// Draw the Type toggle (Constant vs Variable/Table) on the Helical Shape tab.
pub(super) fn draw_type_group(
    ui: &Ui,
    table_mode: &mut bool,
    table_rows: &mut Vec<GuiHelicalCurveTableRow>,
    editing_cell: &mut Option<(usize, usize)>,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::theme::property_label(ui, "Type");
    if crate::widget_abi::button(ui, "Constant##helix-type-constant", [88., 24.]) {
        *table_mode = false;
        if editing_cell.take().is_some() {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::SetHelicalCurveTableCellEditing(false),
            ));
        }
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Variable##helix-type-variable", [88., 24.]) {
        *table_mode = true;
        if table_rows.len() < 2 {
            *table_rows = vec![
                GuiHelicalCurveTableRow::default_row(),
                GuiHelicalCurveTableRow::default_row(),
            ];
        }
    }
}

/// Draw the Definition dropdown on the Helical Shape tab.
pub(super) fn draw_definition_combo(
    ui: &Ui,
    definition: &mut GuiHelicalCurveDefinition,
    height: &mut String,
    pitch: &mut String,
    revolutions: &mut String,
    taper: &mut String,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::theme::property_label(ui, "Definition");
    let _width = ui.push_item_width(-1.);
    if let Some(_combo) = ui.begin_combo("##helix-definition", definition.label()) {
        for choice in GuiHelicalCurveDefinition::ALL {
            let selected = *definition == choice;
            if ui
                .selectable_config(choice.label())
                .selected(selected)
                .build()
                && *definition != choice
            {
                *definition = choice;
                apply_definition_defaults(choice, height, pitch, revolutions, taper);
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetHelicalCurveDefinition(choice),
                ));
            }
        }
    }
}

fn apply_definition_defaults(
    choice: GuiHelicalCurveDefinition,
    height: &mut String,
    pitch: &mut String,
    revolutions: &mut String,
    taper: &mut String,
) {
    match choice {
        GuiHelicalCurveDefinition::PitchAndRevolution => {}
        GuiHelicalCurveDefinition::RevolutionAndHeight => {
            if height.trim().is_empty() {
                *height = "10 mm".into();
            }
            *pitch = "10000 mm".into();
            if revolutions.trim().is_empty() {
                *revolutions = "1.000 ul".into();
            }
            if taper.trim().is_empty() {
                *taper = "0 deg".into();
            }
        }
        GuiHelicalCurveDefinition::PitchAndHeight => {
            if height.trim().is_empty() {
                *height = "10 mm".into();
            }
        }
        GuiHelicalCurveDefinition::Spiral => {
            *pitch = "10000 mm".into();
        }
    }
}

/// Draw the table-form parameter grid with Pitch, Revolutions, Diameter, Height columns.
pub(super) fn draw_parameter_table(
    ui: &Ui,
    rows: &mut Vec<GuiHelicalCurveTableRow>,
    selected_cell: &mut Option<(usize, usize)>,
    editing_cell: &mut Option<(usize, usize)>,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(_table) = ui.begin_table_header(
        "##helix-param-table",
        [
            imgui::TableColumnSetup::new("Pitch"),
            imgui::TableColumnSetup::new("Revolutions"),
            imgui::TableColumnSetup::new("Diameter"),
            imgui::TableColumnSetup::new("Height"),
        ],
    ) {
        for (row_idx, row) in rows.iter_mut().enumerate() {
            ui.table_next_row();
            let cells: [(usize, &mut String); 4] = [
                (0, &mut row.pitch),
                (1, &mut row.revolutions),
                (2, &mut row.diameter),
                (3, &mut row.height),
            ];
            for (col_idx, value) in cells {
                ui.table_set_column_index(col_idx);
                let cell = (row_idx, col_idx);
                let is_editing = *editing_cell == Some(cell);
                if is_editing {
                    let _w = ui.push_item_width(-1.);
                    let id = format!("##helix-cell-edit-{row_idx}-{col_idx}");
                    ui.input_text(&id, value).build();
                } else {
                    let label = format!("{value}##helix-cell-{row_idx}-{col_idx}");
                    let clicked = ui
                        .selectable_config(&label)
                        .selected(*selected_cell == Some(cell))
                        .allow_double_click(true)
                        .build();
                    let dbl = ui.is_item_hovered()
                        && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
                    if dbl || (clicked && *selected_cell == Some(cell)) {
                        *selected_cell = Some(cell);
                        *editing_cell = Some(cell);
                        actions.push(GuiShellAction::SpatialSketch(
                            GuiSpatialSketchAction::SetHelicalCurveTableCellEditing(true),
                        ));
                    } else if clicked {
                        *selected_cell = Some(cell);
                    }
                    if col_idx == 0 {
                        crate::accessibility::record_list_item(
                            ui,
                            &format!("Row {}", row_idx + 1),
                            true,
                        );
                    }
                }
            }
        }
    }
    if crate::widget_abi::button(ui, "Click to add", [120., 24.]) {
        rows.push(GuiHelicalCurveTableRow::default_row());
    }
}

/// Draw the Helix Ends tab with Start and End Natural/Flat controls.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_helix_ends_tab(
    ui: &Ui,
    start_cond: &mut GuiHelixEndCondition,
    start_transition: &mut String,
    start_flat: &mut String,
    end_cond: &mut GuiHelixEndCondition,
    end_transition: &mut String,
    end_flat: &mut String,
) {
    draw_end_section(
        ui,
        "Start",
        "start",
        start_cond,
        start_transition,
        start_flat,
    );
    ui.separator();
    draw_end_section(ui, "End", "end", end_cond, end_transition, end_flat);
}

fn draw_end_section(
    ui: &Ui,
    label: &str,
    id_prefix: &str,
    cond: &mut GuiHelixEndCondition,
    transition: &mut String,
    flat: &mut String,
) {
    crate::theme::property_label(ui, label);
    let _width = ui.push_item_width(-1.);
    let combo_id = format!("##helix-{id_prefix}-cond");
    if let Some(_combo) = ui.begin_combo(&combo_id, cond.label()) {
        for choice in GuiHelixEndCondition::ALL {
            if ui
                .selectable_config(choice.label())
                .selected(*cond == choice)
                .build()
            {
                *cond = choice;
            }
        }
    }
    let disabled = ui.begin_disabled(*cond != GuiHelixEndCondition::Flat);
    draw_labeled_input(
        ui,
        "Transition Angle",
        &format!("##helix-{id_prefix}-transition"),
        transition,
    );
    draw_labeled_input(ui, "Flat Angle", &format!("##helix-{id_prefix}-flat"), flat);
    drop(disabled);
}

pub(super) fn draw_labeled_input(ui: &Ui, label: &str, id: &str, value: &mut String) {
    crate::theme::property_label(ui, label);
    let _width = ui.push_item_width(-1.);
    ui.input_text(id, value).build();
    crate::accessibility::record_input(ui, label, true);
}

/// Draw marking and context menu items for selected Helical Curve, its axis, or its diameter annotation.
pub(crate) fn draw_helix_context_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if line.helix.selected_helix_diameter.is_some() {
        let _ = crate::accessibility::menu_item(ui, "Dimension Properties");
        if crate::accessibility::menu_item(ui, "Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        return true;
    }
    if line.helix.selected_helix_axis.is_some() {
        let _ = crate::accessibility::menu_item_selected(ui, "Construction", true);
        if crate::accessibility::menu_item(ui, "Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        if crate::accessibility::menu_item(ui, "Finish 3D Sketch") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
        draw_selected_line_menu(ui, line, actions);
        return true;
    }
    if let Some((sketch, helix)) = line.helix.selected_helix {
        if crate::accessibility::menu_item(ui, "Edit Helical Curve") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::OpenEditHelicalCurve { sketch, helix },
            ));
        }
        if crate::accessibility::menu_item_selected(
            ui,
            "Construction",
            line.helix.selected_helix_construction,
        ) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleConstruction,
            ));
        }
        if crate::accessibility::menu_item(ui, "Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        if crate::accessibility::menu_item_selected(
            ui,
            "Display Curvature",
            line.helix.selected_helix_curvature,
        ) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedHelixCurvature,
            ));
        }
        draw_selected_line_menu(ui, line, actions);
        return true;
    }
    false
}

impl super::HelicalCurveDialog {
    pub(super) fn current_request(
        &self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
    ) -> Option<super::GuiHelicalCurveRequest> {
        let axis_start = self.axis_start?;
        let axis_end = self.axis_end?;
        let start_point = self.start_point.or_else(|| {
            oblikovati_model::spatial_sketch::SpatialSketchHelix::default_start_point(
                axis_start, axis_end, 1.0,
            )
        })?;
        Some(super::GuiHelicalCurveRequest {
            document,
            sketch,
            edit_helix: self.edit_helix,
            axis_start,
            axis_end,
            start_point,
            definition: self.definition,
            diameter: self.diameter.clone(),
            height: self.height.clone(),
            pitch: self.pitch.clone(),
            revolutions: self.revolutions.clone(),
            taper: self.taper.clone(),
        })
    }
}
