// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Table Layout dialog for title, text styles, heading band, direction, and wrapping.
use crate::declarative::view_models::drawing::{
    GuiDrawingGeneralTableDefinition as DrawingGeneralTableDefinition,
    GuiTableAutoWrapMode as TableAutoWrapMode, GuiTableDirection as TableDirection,
    GuiTableHeadingPlacement as TableHeadingPlacement, GuiTableWrapDirection as TableWrapDirection,
};
use crate::dockable_lifecycle::DockableState;
use crate::dockable_window::DockableWindow;
use imgui::Ui;

pub(crate) const TABLE_LAYOUT_WINDOW: &str = "Table Layout###drawing-general-table-layout";

const TEXT_STYLES: [&str; 3] = ["Note Text (ISO)", "Label Text (ISO)", "Title Text (ISO)"];

/// Draft values edited inside Table Layout.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TableLayoutDraft {
    pub title: String,
    pub show_title: bool,
    pub title_text_style: String,
    pub header_text_style: String,
    pub data_text_style: String,
    pub direction: TableDirection,
    pub heading_placement: TableHeadingPlacement,
    pub line_spacing: f32,
    pub wrap_direction: TableWrapDirection,
    pub auto_wrap_enabled: bool,
    pub auto_wrap_mode: TableAutoWrapMode,
    pub auto_wrap_count: i32,
}

impl TableLayoutDraft {
    pub(crate) fn from_table(table: &DrawingGeneralTableDefinition) -> Self {
        Self {
            title: table.title.clone(),
            show_title: table.show_title,
            title_text_style: table.title_text_style.clone(),
            header_text_style: table.header_text_style.clone(),
            data_text_style: table.data_text_style.clone(),
            direction: table.direction,
            heading_placement: table.heading_placement,
            line_spacing: table.line_spacing as f32,
            wrap_direction: table.wrap_direction,
            auto_wrap_enabled: table.auto_wrap_enabled,
            auto_wrap_mode: table.auto_wrap_mode,
            auto_wrap_count: table.auto_wrap_count as i32,
        }
    }

    pub(crate) fn apply_to(&self, table: &mut DrawingGeneralTableDefinition) -> bool {
        let mut changed = false;
        if table.title != self.title {
            table.title = self.title.clone();
            changed = true;
        }
        if table.show_title != self.show_title {
            table.show_title = self.show_title;
            changed = true;
        }
        if table.title_text_style != self.title_text_style {
            table.title_text_style = self.title_text_style.clone();
            changed = true;
        }
        if table.header_text_style != self.header_text_style {
            table.header_text_style = self.header_text_style.clone();
            changed = true;
        }
        if table.data_text_style != self.data_text_style {
            table.data_text_style = self.data_text_style.clone();
            changed = true;
        }
        if table.direction != self.direction {
            table.direction = self.direction;
            changed = true;
        }
        if table.heading_placement != self.heading_placement {
            table.heading_placement = self.heading_placement;
            changed = true;
        }
        let spacing = f64::from(self.line_spacing.clamp(0.5, 3.0));
        if (table.line_spacing - spacing).abs() > 1e-4 {
            table.line_spacing = spacing;
            changed = true;
        }
        if table.wrap_direction != self.wrap_direction {
            table.wrap_direction = self.wrap_direction;
            changed = true;
        }
        if table.auto_wrap_enabled != self.auto_wrap_enabled {
            table.auto_wrap_enabled = self.auto_wrap_enabled;
            changed = true;
        }
        if table.auto_wrap_mode != self.auto_wrap_mode {
            table.auto_wrap_mode = self.auto_wrap_mode;
            changed = true;
        }
        let count = self.auto_wrap_count.max(1) as u32;
        if table.auto_wrap_count != count {
            table.auto_wrap_count = count;
            changed = true;
        }
        changed
    }
}

/// Outcome of the Table Layout dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TableLayoutOutcome {
    Accepted(TableLayoutDraft),
    Cancelled,
}

/// Dockable Table Layout dialog.
pub(crate) struct GeneralTableLayoutDialog {
    dock_state: DockableState,
    open: bool,
    pub(crate) draft: TableLayoutDraft,
}

impl Default for GeneralTableLayoutDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            draft: TableLayoutDraft {
                title: "TABLE".into(),
                show_title: true,
                title_text_style: TEXT_STYLES[0].into(),
                header_text_style: TEXT_STYLES[0].into(),
                data_text_style: TEXT_STYLES[0].into(),
                direction: TableDirection::TopDown,
                heading_placement: TableHeadingPlacement::Top,
                line_spacing: 1.0,
                wrap_direction: TableWrapDirection::Right,
                auto_wrap_enabled: false,
                auto_wrap_mode: TableAutoWrapMode::MaximumRows,
                auto_wrap_count: 20,
            },
        }
    }
}

impl crate::dockable_window::DockableWindow for GeneralTableLayoutDialog {}
super::impl_table_subdialog!(GeneralTableLayoutDialog, TABLE_LAYOUT_WINDOW);

impl GeneralTableLayoutDialog {
    pub(crate) fn open_for(&mut self, table: &DrawingGeneralTableDefinition) {
        self.draft = TableLayoutDraft::from_table(table);
        self.open = true;
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<TableLayoutOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, TABLE_LAYOUT_WINDOW, &mut keep_open)
            .size([420.0, 510.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, TABLE_LAYOUT_WINDOW);
            crate::accessibility::checkbox(ui, "Title", &mut self.draft.show_title, true);
            ui.same_line();
            let title_enabled = self.draft.show_title;
            let title_dis = ui.begin_disabled(!title_enabled);
            ui.set_next_item_width(280.0);
            ui.input_text("##table-layout-title-text", &mut self.draft.title)
                .build();
            crate::accessibility::record_input(ui, "Title Text", title_enabled);
            drop(title_dis);

            ui.separator();
            ui.text("Text Styles");
            style_combo(ui, "Title Style", &mut self.draft.title_text_style);
            style_combo(ui, "Column Header Style", &mut self.draft.header_text_style);
            style_combo(ui, "Data Style", &mut self.draft.data_text_style);

            ui.separator();
            ui.text("Direction & Heading");
            ui.set_next_item_width(180.0);
            if let Some(_combo) = ui.begin_combo("Direction", self.draft.direction.label()) {
                for dir in TableDirection::ALL {
                    let picked = ui
                        .selectable_config(dir.label())
                        .selected(self.draft.direction == dir)
                        .build();
                    crate::accessibility::record_list_item(ui, dir.label(), true);
                    if picked {
                        self.draft.direction = dir;
                    }
                }
            }
            crate::accessibility::record_list_item(ui, "Direction", true);
            draw_heading_picker(ui, &mut self.draft.heading_placement);
            ui.set_next_item_width(120.0);
            ui.input_float("Line Spacing", &mut self.draft.line_spacing)
                .build();
            crate::accessibility::record_input(ui, "Line Spacing", true);
            self.draft.line_spacing = self.draft.line_spacing.clamp(0.5, 3.0);

            ui.separator();
            ui.text("Table Wrapping");
            if crate::accessibility::radio_button_bool(
                ui,
                "Wrap Left",
                self.draft.wrap_direction == TableWrapDirection::Left,
                true,
            ) {
                self.draft.wrap_direction = TableWrapDirection::Left;
            }
            ui.same_line();
            if crate::accessibility::radio_button_bool(
                ui,
                "Wrap Right",
                self.draft.wrap_direction == TableWrapDirection::Right,
                true,
            ) {
                self.draft.wrap_direction = TableWrapDirection::Right;
            }
            crate::accessibility::checkbox(
                ui,
                "Enable Automatic Wrap",
                &mut self.draft.auto_wrap_enabled,
                true,
            );
            let wrap_enabled = self.draft.auto_wrap_enabled;
            let wrap_dis = ui.begin_disabled(!wrap_enabled);
            if crate::accessibility::radio_button_bool(
                ui,
                "Maximum Rows",
                self.draft.auto_wrap_mode == TableAutoWrapMode::MaximumRows,
                wrap_enabled,
            ) {
                self.draft.auto_wrap_mode = TableAutoWrapMode::MaximumRows;
            }
            ui.same_line();
            if crate::accessibility::radio_button_bool(
                ui,
                "Number of Sections",
                self.draft.auto_wrap_mode == TableAutoWrapMode::NumberOfSections,
                wrap_enabled,
            ) {
                self.draft.auto_wrap_mode = TableAutoWrapMode::NumberOfSections;
            }
            ui.set_next_item_width(100.0);
            ui.input_int("Wrap Count", &mut self.draft.auto_wrap_count)
                .build();
            crate::accessibility::record_input(ui, "Wrap Count", wrap_enabled);
            self.draft.auto_wrap_count = self.draft.auto_wrap_count.clamp(1, 200);
            drop(wrap_dis);

            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                self.open = false;
                outcome = Some(TableLayoutOutcome::Accepted(self.draft.clone()));
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
                outcome = Some(TableLayoutOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            self.open = false;
            outcome = Some(TableLayoutOutcome::Cancelled);
        }
        outcome
    }
}

fn style_combo(ui: &Ui, label: &str, current: &mut String) {
    ui.set_next_item_width(200.0);
    if let Some(_combo) = ui.begin_combo(label, current.as_str()) {
        for style in TEXT_STYLES {
            let picked = ui
                .selectable_config(style)
                .selected(current.as_str() == style)
                .build();
            crate::accessibility::record_list_item(ui, style, true);
            if picked {
                *current = style.to_owned();
            }
        }
    }
    crate::accessibility::record_list_item(ui, label, true);
}

fn draw_heading_picker(ui: &Ui, placement: &mut TableHeadingPlacement) {
    ui.set_next_item_width(180.0);
    if let Some(_combo) = ui.begin_combo("Heading", placement.label()) {
        for choice in TableHeadingPlacement::ALL {
            let selected = *placement == choice;
            let picked = ui
                .selectable_config(format!("      {}", choice.label()))
                .selected(selected)
                .build();
            crate::accessibility::record_list_item(ui, choice.label(), true);
            if picked {
                *placement = choice;
            }
            let min = ui.item_rect_min();
            draw_heading_band_icon(ui, [min[0] + 2.0, min[1] + 1.0], choice);
        }
    }
    crate::accessibility::record_list_item(ui, "Heading", true);
}

fn draw_heading_band_icon(ui: &Ui, origin: [f32; 2], choice: TableHeadingPlacement) {
    let list = ui.get_window_draw_list();
    let w = 16.0;
    let h = 14.0;
    let p0 = origin;
    let p1 = [origin[0] + w, origin[1] + h];
    list.add_rect(p0, p1, [0.75, 0.78, 0.85, 1.0]).build();
    match choice {
        TableHeadingPlacement::Top => {
            list.add_rect(p0, [p1[0], p0[1] + 4.5], [0.22, 0.52, 0.88, 1.0])
                .filled(true)
                .build();
        }
        TableHeadingPlacement::Bottom => {
            list.add_rect([p0[0], p1[1] - 4.5], p1, [0.22, 0.52, 0.88, 1.0])
                .filled(true)
                .build();
        }
        TableHeadingPlacement::None => {}
    }
}
