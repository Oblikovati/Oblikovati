// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Assembly Bill of Materials window and its supporting dialogs.
mod action_modals;
mod export_modals;
mod modals;
mod table;

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_model::assembly_bom::{
    BomColumnId, BomCustomPropertyColumn, BomExportOptions, BomRow, BomSortSpec,
    BomSourceComponent, BomViewTab, PartsOnlyViewProperties, StructuredViewProperties,
    build_model_data_rows, build_parts_only_rows, build_structured_rows, sort_rows,
};
use std::collections::BTreeMap;

pub(crate) const BOM_WINDOW_TITLE: &str = "Bill of Materials";

pub(crate) struct AssemblyBomDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    source_components: Vec<BomSourceComponent>,
    pub(super) active_tab: BomViewTab,
    pub(super) structured_enabled: bool,
    pub(super) parts_only_enabled: bool,
    pub(super) structured_props: StructuredViewProperties,
    pub(super) parts_only_props: PartsOnlyViewProperties,
    pub(super) model_data_rows: Vec<BomRow>,
    pub(super) structured_rows: Vec<BomRow>,
    pub(super) parts_only_rows: Vec<BomRow>,
    pub(super) selected_cell: Option<(usize, BomColumnId)>,
    pub(super) formula_bar_text: String,
    pub(super) column_widths: BTreeMap<BomColumnId, f32>,
    pub(super) best_fit_all: bool,
    pub(super) sort_spec: BomSortSpec,
    pub(super) custom_columns: Vec<BomCustomPropertyColumn>,
    pub(super) context_column: Option<BomColumnId>,
    pub(super) export_options_saved: BomExportOptions,
    modals: modals::BomModals,
    export_modals: export_modals::BomExportModals,
}

impl Default for AssemblyBomDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            source_components: Vec::new(),
            active_tab: BomViewTab::ModelData,
            structured_enabled: false,
            parts_only_enabled: false,
            structured_props: StructuredViewProperties::default(),
            parts_only_props: PartsOnlyViewProperties::default(),
            model_data_rows: Vec::new(),
            structured_rows: Vec::new(),
            parts_only_rows: Vec::new(),
            selected_cell: None,
            formula_bar_text: String::new(),
            column_widths: BTreeMap::new(),
            best_fit_all: true,
            sort_spec: BomSortSpec::default(),
            custom_columns: Vec::new(),
            context_column: None,
            export_options_saved: BomExportOptions::default(),
            modals: modals::BomModals::default(),
            export_modals: export_modals::BomExportModals::default(),
        }
    }
}

impl crate::dockable_window::DockableWindow for AssemblyBomDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    AssemblyBomDialog,
    BOM_WINDOW_TITLE
);

impl AssemblyBomDialog {
    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        let Some(document) = state.document else {
            return;
        };
        if state.document_type != Some(DOCUMENT_ASSEMBLY) {
            return;
        }
        let changed_doc = self.document != Some(document);
        self.document = Some(document);
        if changed_doc {
            self.column_widths.clear();
            self.best_fit_all = true;
        }
        if changed_doc || self.source_components != state.assembly_bom_components {
            self.source_components = state.assembly_bom_components.clone();
            self.rebuild_all_views();
        }
        self.dock.set_open(true);
    }

    pub(crate) fn close(&mut self) {
        self.dock.set_open(false);
        self.modals.clear();
        self.export_modals.clear();
    }

    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        if !self.dock.is_open() {
            return;
        }
        if self.document != state.document || state.document_type != Some(DOCUMENT_ASSEMBLY) {
            self.close();
            return;
        }
        if self.source_components != state.assembly_bom_components {
            self.source_components = state.assembly_bom_components.clone();
            self.rebuild_all_views();
        }
    }

    pub(super) fn rebuild_all_views(&mut self) {
        self.model_data_rows = build_model_data_rows(&self.source_components);
        self.structured_rows =
            build_structured_rows(&self.source_components, &self.structured_props);
        self.parts_only_rows =
            build_parts_only_rows(&self.source_components, &self.parts_only_props);
        self.apply_sort_to_active();
        self.sync_formula_bar();
    }

    pub(super) fn rebuild_structured(&mut self) {
        self.structured_rows =
            build_structured_rows(&self.source_components, &self.structured_props);
        if self.active_tab == BomViewTab::Structured {
            sort_rows(&mut self.structured_rows, &self.sort_spec);
        }
    }

    pub(super) fn apply_sort_to_active(&mut self) {
        let spec = self.sort_spec.clone();
        sort_rows(self.active_rows_mut(), &spec);
        self.sync_formula_bar();
    }

    pub(super) fn active_columns(&self) -> Vec<BomColumnId> {
        let mut columns = match self.active_tab {
            BomViewTab::ModelData => BomColumnId::model_data_columns(),
            BomViewTab::Structured | BomViewTab::PartsOnly => BomColumnId::numbered_view_columns(),
        };
        for custom in &self.custom_columns {
            if !custom.name.trim().is_empty() {
                columns.push(BomColumnId::Custom(custom.name.clone()));
            }
        }
        columns
    }

    pub(super) fn is_active_view_enabled(&self) -> bool {
        match self.active_tab {
            BomViewTab::ModelData => true,
            BomViewTab::Structured => self.structured_enabled,
            BomViewTab::PartsOnly => self.parts_only_enabled,
        }
    }

    pub(super) fn active_rows(&self) -> &[BomRow] {
        match self.active_tab {
            BomViewTab::ModelData => &self.model_data_rows,
            BomViewTab::Structured => &self.structured_rows,
            BomViewTab::PartsOnly => &self.parts_only_rows,
        }
    }

    pub(super) fn active_rows_mut(&mut self) -> &mut Vec<BomRow> {
        match self.active_tab {
            BomViewTab::ModelData => &mut self.model_data_rows,
            BomViewTab::Structured => &mut self.structured_rows,
            BomViewTab::PartsOnly => &mut self.parts_only_rows,
        }
    }

    pub(super) fn sync_formula_bar(&mut self) {
        let Some((row_index, column)) = &self.selected_cell else {
            return;
        };
        if !self.is_active_view_enabled() {
            self.formula_bar_text.clear();
            return;
        }
        if let Some(row) = self.active_rows().get(*row_index) {
            self.formula_bar_text = row.cell_text(column);
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        _actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state);
        if !self.dock.is_open() {
            return;
        }
        let mut open = true;
        let mut close_requested = false;
        let size = [820., 440.];
        let origin = [
            area.left + ((area.right - area.left) - size[0]).max(24.) * 0.5,
            area.top + 24.,
        ];
        Self::fit_dockable(ui, BOM_WINDOW_TITLE, origin, size);
        if let Some(_window) = Self::dockable_window(ui, BOM_WINDOW_TITLE, &mut open).begin() {
            crate::accessibility::record_dialog(ui, BOM_WINDOW_TITLE);
            self.draw_toolbar(ui);
            ui.separator();
            self.draw_formula_bar(ui);
            ui.separator();
            self.draw_view_tabs(ui);
            let footer_height = 38.;
            let avail_h = (ui.content_region_avail()[1] - footer_height).max(110.);
            table::draw_table(ui, self, avail_h);
            ui.separator();
            close_requested = self.draw_footer(ui);
            modals::draw_modals(ui, self);
            export_modals::draw_export_modals(ui, self);
        }
        if !open || close_requested {
            self.close();
        }
    }

    fn draw_toolbar(&mut self, ui: &Ui) {
        let can_export = self.structured_enabled || self.parts_only_enabled;
        let export_disabled = ui.begin_disabled(!can_export);
        let export_clicked = ui.button("Export Bill of Materials");
        crate::accessibility::record_button(ui, "Export Bill of Materials", can_export);
        if export_clicked {
            self.export_modals.open_export_bom(
                self.active_tab,
                self.structured_enabled,
                self.parts_only_enabled,
                self.structured_props.level,
            );
        }
        drop(export_disabled);
        ui.same_line();
        let can_renumber = matches!(
            self.active_tab,
            BomViewTab::Structured | BomViewTab::PartsOnly
        ) && self.is_active_view_enabled();
        let renumber_disabled = ui.begin_disabled(!can_renumber);
        let renum_clicked = ui.button("Item Renumber");
        crate::accessibility::record_button(ui, "Item Renumber", can_renumber);
        if renum_clicked {
            self.modals.open_renumber();
        }
        drop(renumber_disabled);
        ui.same_line();
        let can_sort = self.is_active_view_enabled();
        let sort_disabled = ui.begin_disabled(!can_sort);
        let sort_clicked = ui.button("Sort");
        crate::accessibility::record_button(ui, "Sort", can_sort);
        if sort_clicked {
            self.modals.open_sort(&self.sort_spec);
        }
        drop(sort_disabled);
        ui.same_line();
        let custom_clicked = ui.button("Add Custom Property Columns");
        crate::accessibility::record_button(ui, "Add Custom Property Columns", true);
        if custom_clicked {
            self.modals.open_custom_props(&self.custom_columns);
        }
    }

    fn draw_formula_bar(&mut self, ui: &Ui) {
        ui.text("Cell Value:");
        crate::accessibility::record_list_item(ui, "Cell Value:", true);
        ui.same_line();
        let width = ui.content_region_avail()[0].max(160.);
        ui.set_next_item_width(width);
        ui.input_text("##bom-selected-cell-value", &mut self.formula_bar_text)
            .read_only(true)
            .build();
        crate::accessibility::record_input(ui, "Cell Value", true);
    }

    fn draw_view_tabs(&mut self, ui: &Ui) {
        let model_active = self.active_tab == BomViewTab::ModelData;
        if tab_button(ui, "Model Data", model_active) {
            self.active_tab = BomViewTab::ModelData;
            self.sync_formula_bar();
        }
        ui.same_line();
        let structured_label = if self.structured_enabled {
            "Structured"
        } else {
            "Structured (Disabled)"
        };
        if tab_button(
            ui,
            structured_label,
            self.active_tab == BomViewTab::Structured,
        ) {
            self.active_tab = BomViewTab::Structured;
            self.sync_formula_bar();
        }
        if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
            ui.open_popup("##bom-structured-tab-menu");
        }
        if let Some(_popup) = ui.begin_popup("##bom-structured-tab-menu") {
            if crate::accessibility::menu_item_selected(
                ui,
                "Enable BOM View",
                self.structured_enabled,
            ) {
                self.structured_enabled = true;
                self.rebuild_structured();
            }
            if crate::accessibility::menu_item_selected(
                ui,
                "Disable BOM View",
                !self.structured_enabled,
            ) {
                self.structured_enabled = false;
                self.sync_formula_bar();
            }
            if crate::accessibility::menu_item(ui, "View Properties") {
                self.modals.open_structured_props(&self.structured_props);
            }
        }
        ui.same_line();
        let parts_only_label = if self.parts_only_enabled {
            "Parts Only"
        } else {
            "Parts Only (Disabled)"
        };
        if tab_button(
            ui,
            parts_only_label,
            self.active_tab == BomViewTab::PartsOnly,
        ) {
            self.active_tab = BomViewTab::PartsOnly;
            self.sync_formula_bar();
        }
        if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
            ui.open_popup("##bom-parts-only-tab-menu");
        }
        if let Some(_popup) = ui.begin_popup("##bom-parts-only-tab-menu") {
            if crate::accessibility::menu_item_selected(
                ui,
                "Enable BOM View",
                self.parts_only_enabled,
            ) {
                self.parts_only_enabled = true;
            }
            if crate::accessibility::menu_item_selected(
                ui,
                "Disable BOM View",
                !self.parts_only_enabled,
            ) {
                self.parts_only_enabled = false;
                self.sync_formula_bar();
            }
            if crate::accessibility::menu_item(ui, "View Properties") {
                self.modals.open_parts_only_props(&self.parts_only_props);
            }
        }
    }

    fn draw_footer(&mut self, ui: &Ui) -> bool {
        let _ = ui.button("Help");
        crate::accessibility::record_button(ui, "Help", true);
        ui.same_line();
        let imp = ui.button("Import");
        crate::accessibility::record_button(ui, "Import", true);
        if imp {
            self.modals.open_import_customization();
        }
        ui.same_line();
        let exp = ui.button("Export");
        crate::accessibility::record_button(ui, "Export", true);
        if exp {
            self.modals.open_export_customization();
        }
        ui.same_line();
        let done = ui.button("Done");
        crate::accessibility::record_button(ui, "Done", true);
        done
    }
}

fn tab_button(ui: &Ui, label: &str, active: bool) -> bool {
    let style = active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::TabActive),
        )
    });
    let clicked = ui.button(label);
    crate::accessibility::record_button(ui, label, true);
    drop(style);
    clicked
}
