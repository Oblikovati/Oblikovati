// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Column Chooser, Format Column, and Column Width dialogs for drawing general tables.
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;
use oblikovati_model::drawing::{
    DrawingGeneralTableDefinition, TableColumnDefinition, TableColumnUnitFormat,
    TableDecimalMarker, TableJustification, TableLengthUnit, TableNumberFormat, TableUnitType,
};

pub(crate) const COLUMN_CHOOSER_WINDOW: &str = "Column Chooser###drawing-general-table-columns";
pub(crate) const FORMAT_COLUMN_WINDOW: &str = "Format Column###drawing-general-table-format-col";
pub(crate) const COLUMN_WIDTH_WINDOW: &str = "Column Width###drawing-general-table-col-width";

/// Outcome of the Column Chooser dialog: ordered column IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ColumnChooserOutcome {
    Accepted(Vec<usize>),
    Cancelled,
}

/// Dockable Column Chooser dialog for reordering table columns.
#[derive(Default)]
pub(crate) struct GeneralTableColumnChooser {
    dock_state: DockableState,
    open: bool,
    pub(crate) items: Vec<(usize, String)>,
    pub(crate) selected: usize,
}

impl DockableWindow for GeneralTableColumnChooser {}

impl GeneralTableColumnChooser {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(COLUMN_CHOOSER_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open_for(&mut self, table: &DrawingGeneralTableDefinition) {
        self.items = table
            .columns
            .iter()
            .map(|col| (col.id, col.heading.clone()))
            .collect();
        self.selected = 0;
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
    }

    pub(crate) fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<ColumnChooserOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, COLUMN_CHOOSER_WINDOW, &mut keep_open)
            .size([340.0, 280.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            ui.text("Selected Columns");
            ui.child_window("##table-column-chooser-list")
                .size([210.0, 175.0])
                .border(true)
                .build(|| {
                    for (idx, (_, label)) in self.items.iter().enumerate() {
                        let shown = if label.is_empty() {
                            format!("Column {}", idx + 1)
                        } else {
                            label.clone()
                        };
                        if ui
                            .selectable_config(format!("{shown}##chooser-col-{idx}"))
                            .selected(self.selected == idx)
                            .build()
                        {
                            self.selected = idx;
                        }
                    }
                });
            ui.same_line();
            ui.group(|| {
                let can_up = self.selected > 0 && self.selected < self.items.len();
                let dis_up = ui.begin_disabled(!can_up);
                if ui.button("Move Up") && can_up {
                    self.items.swap(self.selected - 1, self.selected);
                    self.selected -= 1;
                }
                drop(dis_up);
                let can_down = self.selected + 1 < self.items.len();
                let dis_down = ui.begin_disabled(!can_down);
                if ui.button("Move Down") && can_down {
                    self.items.swap(self.selected, self.selected + 1);
                    self.selected += 1;
                }
                drop(dis_down);
            });
            ui.separator();
            if ui.button("OK") {
                let order = self.items.iter().map(|(id, _)| *id).collect();
                self.open = false;
                outcome = Some(ColumnChooserOutcome::Accepted(order));
            }
            ui.same_line();
            if ui.button("Cancel") {
                self.open = false;
                outcome = Some(ColumnChooserOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            self.open = false;
            outcome = Some(ColumnChooserOutcome::Cancelled);
        }
        outcome
    }
}

/// Outcome of the Format Column dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum FormatColumnOutcome {
    Accepted {
        column_index: usize,
        column: TableColumnDefinition,
    },
    Cancelled,
}

/// Dockable Format Column dialog.
pub(crate) struct GeneralTableFormatColumn {
    dock_state: DockableState,
    open: bool,
    pub(crate) column_index: usize,
    pub(crate) heading: String,
    pub(crate) width_mm: f32,
    pub(crate) heading_justification: TableJustification,
    pub(crate) value_justification: TableJustification,
    pub(crate) use_default_formatting: bool,
    pub(crate) unit_format: TableColumnUnitFormat,
    column_id: usize,
}

impl Default for GeneralTableFormatColumn {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            column_index: 0,
            heading: String::new(),
            width_mm: 28.0,
            heading_justification: TableJustification::Center,
            value_justification: TableJustification::Left,
            use_default_formatting: true,
            unit_format: TableColumnUnitFormat::default(),
            column_id: 0,
        }
    }
}

impl DockableWindow for GeneralTableFormatColumn {}

impl GeneralTableFormatColumn {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(FORMAT_COLUMN_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open_for(&mut self, column_index: usize, col: &TableColumnDefinition) {
        self.column_index = column_index;
        self.column_id = col.id;
        self.heading = col.heading.clone();
        self.width_mm = col.width_mm as f32;
        self.heading_justification = col.heading_justification;
        self.value_justification = col.value_justification;
        self.use_default_formatting = col.use_default_formatting;
        self.unit_format = col.unit_format.clone();
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
    }

    pub(crate) fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<FormatColumnOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, FORMAT_COLUMN_WINDOW, &mut keep_open)
            .size([430.0, 440.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            ui.set_next_item_width(220.0);
            ui.input_text("Heading", &mut self.heading).build();
            ui.set_next_item_width(120.0);
            ui.input_float("Width (mm)", &mut self.width_mm).build();
            self.width_mm = self.width_mm.clamp(8.0, 200.0);
            justification_combo(ui, "Heading Justification", &mut self.heading_justification);
            justification_combo(ui, "Value Justification", &mut self.value_justification);

            ui.separator();
            if ui.radio_button_bool("Use Default Formatting", self.use_default_formatting) {
                self.use_default_formatting = true;
            }
            if ui.radio_button_bool("Apply Units Formatting", !self.use_default_formatting) {
                self.use_default_formatting = false;
            }

            let units_dis = ui.begin_disabled(self.use_default_formatting);
            self.draw_unit_controls(ui);
            drop(units_dis);

            ui.separator();
            if ui.button("OK") {
                let col = TableColumnDefinition {
                    id: self.column_id,
                    heading: self.heading.clone(),
                    width_mm: f64::from(self.width_mm.clamp(8.0, 200.0)),
                    heading_justification: self.heading_justification,
                    value_justification: self.value_justification,
                    use_default_formatting: self.use_default_formatting,
                    unit_format: self.unit_format.clone(),
                };
                self.open = false;
                outcome = Some(FormatColumnOutcome::Accepted {
                    column_index: self.column_index,
                    column: col,
                });
            }
            ui.same_line();
            if ui.button("Cancel") {
                self.open = false;
                outcome = Some(FormatColumnOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            self.open = false;
            outcome = Some(FormatColumnOutcome::Cancelled);
        }
        outcome
    }

    fn draw_unit_controls(&mut self, ui: &Ui) {
        ui.set_next_item_width(190.0);
        if let Some(_combo) = ui.begin_combo("Unit Type", self.unit_format.unit_type.label()) {
            for ut in TableUnitType::ALL {
                if ui
                    .selectable_config(ut.label())
                    .selected(self.unit_format.unit_type == ut)
                    .build()
                {
                    self.unit_format.unit_type = ut;
                    if !self.unit_format.format_enabled() {
                        self.unit_format.set_format(TableNumberFormat::Decimal);
                    }
                }
            }
        }
        let fmt_dis = ui.begin_disabled(!self.unit_format.format_enabled());
        ui.set_next_item_width(190.0);
        if let Some(_combo) = ui.begin_combo("Format", self.unit_format.format.label()) {
            for fmt in TableNumberFormat::ALL {
                if ui
                    .selectable_config(fmt.label())
                    .selected(self.unit_format.format == fmt)
                    .build()
                {
                    self.unit_format.set_format(fmt);
                }
            }
        }
        drop(fmt_dis);

        let precisions: &[&str] = if self.unit_format.format.is_fractional() {
            &TableColumnUnitFormat::FRACTIONAL_PRECISIONS
        } else {
            &TableColumnUnitFormat::DECIMAL_PRECISIONS
        };
        ui.set_next_item_width(190.0);
        if let Some(_combo) = ui.begin_combo("Precision", self.unit_format.precision.as_str()) {
            for &prec in precisions {
                if ui
                    .selectable_config(prec)
                    .selected(self.unit_format.precision == prec)
                    .build()
                {
                    self.unit_format.precision = prec.to_owned();
                }
            }
        }

        ui.set_next_item_width(190.0);
        if let Some(_combo) = ui.begin_combo("Units", self.unit_format.units.label()) {
            for unit in TableLengthUnit::ALL {
                if ui
                    .selectable_config(unit.label())
                    .selected(self.unit_format.units == unit)
                    .build()
                {
                    self.unit_format.set_units(unit);
                }
            }
        }

        ui.set_next_item_width(190.0);
        if let Some(_combo) =
            ui.begin_combo("Decimal Marker", self.unit_format.decimal_marker.label())
        {
            for marker in TableDecimalMarker::ALL {
                if ui
                    .selectable_config(marker.label())
                    .selected(self.unit_format.decimal_marker == marker)
                    .build()
                {
                    self.unit_format.decimal_marker = marker;
                }
            }
        }

        ui.checkbox("Unit String", &mut self.unit_format.unit_string);

        let frac_dis = ui.begin_disabled(!self.unit_format.fractional_scale_enabled());
        let mut scale = self.unit_format.fractional_text_scale as f32;
        ui.set_next_item_width(120.0);
        if ui.input_float("Fractional Text Scale", &mut scale).build() {
            self.unit_format.fractional_text_scale = f64::from(scale.clamp(0.25, 2.0));
        }
        drop(frac_dis);
    }
}

fn justification_combo(ui: &Ui, label: &str, value: &mut TableJustification) {
    ui.set_next_item_width(160.0);
    if let Some(_combo) = ui.begin_combo(label, value.label()) {
        for choice in TableJustification::ALL {
            if ui
                .selectable_config(choice.label())
                .selected(*value == choice)
                .build()
            {
                *value = choice;
            }
        }
    }
}

/// Dockable Column Width dialog.
#[derive(Default)]
pub(crate) struct GeneralTableColumnWidth {
    dock_state: DockableState,
    open: bool,
    pub(crate) column_index: usize,
    pub(crate) width_mm: f32,
}

impl DockableWindow for GeneralTableColumnWidth {}

impl GeneralTableColumnWidth {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(COLUMN_WIDTH_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open_for(&mut self, column_index: usize, width_mm: f64) {
        self.column_index = column_index;
        self.width_mm = width_mm as f32;
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
    }

    pub(crate) fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<(usize, f64)> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut accepted = None;
        let _token = Self::dockable_window(ui, COLUMN_WIDTH_WINDOW, &mut keep_open)
            .size([260.0, 130.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            ui.set_next_item_width(120.0);
            ui.input_float("Width (mm)", &mut self.width_mm).build();
            self.width_mm = self.width_mm.clamp(8.0, 200.0);
            ui.separator();
            if ui.button("OK") {
                self.open = false;
                accepted = Some((self.column_index, f64::from(self.width_mm)));
            }
            ui.same_line();
            if ui.button("Cancel") {
                self.open = false;
            }
        }
        if !keep_open {
            self.open = false;
        }
        accepted
    }
}
