// SPDX-License-Identifier: GPL-2.0-only
//! Modal dialog for Edit Sheet properties (size, dimensions, orientation, title-block corner, count/print flags).
use super::size_catalog::{MM_PER_INCH, SizeChoice, format_dimension};
use crate::{GuiCommandState, GuiDrawingSheetAction, GuiDrawingSheetEditRequest, GuiShellAction};
use imgui::Ui;
use oblikovati_api::types::{
    BOTTOM_LEFT_TITLE_BLOCK, BOTTOM_RIGHT_TITLE_BLOCK, SHEET_LANDSCAPE, SHEET_PORTRAIT,
    SheetOrientation, TOP_LEFT_TITLE_BLOCK, TOP_RIGHT_TITLE_BLOCK, TitleBlockLocation,
};

const TITLE: &str = "Edit Sheet###drawing-edit-sheet";

pub(crate) struct EditSheetDialog {
    opening: bool,
    open: bool,
    sheet_index: usize,
    name: String,
    size_choice: SizeChoice,
    orientation: SheetOrientation,
    height_text: String,
    width_text: String,
    revision: String,
    text_property_source: usize,
    title_block_at: TitleBlockLocation,
    exclude_from_count: bool,
    exclude_from_printing: bool,
}

impl Default for EditSheetDialog {
    fn default() -> Self {
        Self {
            opening: false,
            open: false,
            sheet_index: 0,
            name: String::new(),
            size_choice: SizeChoice::A3,
            orientation: SHEET_LANDSCAPE,
            height_text: "297".into(),
            width_text: "420".into(),
            revision: String::new(),
            text_property_source: 0,
            title_block_at: BOTTOM_RIGHT_TITLE_BLOCK,
            exclude_from_count: false,
            exclude_from_printing: false,
        }
    }
}

impl EditSheetDialog {
    pub(crate) fn open(&mut self, state: &GuiCommandState, sheet_index: usize) {
        let Some(doc) = state
            .document
            .and_then(|id| state.drawing_documents.get(&id))
        else {
            return;
        };
        let Some(sheet) = doc.sheets().get(sheet_index) else {
            return;
        };
        self.sheet_index = sheet_index;
        self.name = sheet.name.clone();
        self.size_choice = SizeChoice::from_sheet(sheet);
        self.orientation = sheet.orientation;
        let [w_mm, h_mm] = sheet.dimensions_mm().unwrap_or([420.0, 297.0]);
        let (w_disp, h_disp) = if let Some([pw, ph]) = self.size_choice.portrait_native() {
            if self.orientation == SHEET_LANDSCAPE {
                (ph, pw)
            } else {
                (pw, ph)
            }
        } else if self.size_choice.is_inch() {
            (w_mm / MM_PER_INCH, h_mm / MM_PER_INCH)
        } else {
            (w_mm, h_mm)
        };
        self.width_text = format_dimension(w_disp);
        self.height_text = format_dimension(h_disp);
        self.revision = sheet.revision.clone();
        self.title_block_at = sheet.title_block_at;
        self.exclude_from_count = sheet.exclude_from_count;
        self.exclude_from_printing = sheet.exclude_from_printing;
        self.opening = true;
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open || self.opening
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.opening
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let opening = std::mem::take(&mut self.opening);
        self.open = super::run_sheet_modal(ui, TITLE, [560., 430.], opening, |open| {
            self.open = true;
            ui.columns(2, "edit-sheet-columns", false);
            ui.set_column_width(0, 260.0);
            self.draw_format_column(ui);
            ui.next_column();
            self.draw_options_column(ui);
            ui.columns(1, "", false);

            ui.separator();
            self.draw_buttons(ui, state, actions);
            *open = self.open;
        });
    }

    fn draw_format_column(&mut self, ui: &Ui) {
        ui.text("Format");
        ui.separator();

        ui.text("Name");
        ui.set_next_item_width(-1.0);
        ui.input_text("##edit-sheet-name", &mut self.name).build();
        crate::accessibility::record_input(ui, "Name", true);

        ui.text("Size");
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo_with_flags(
            "##edit-sheet-size",
            self.size_choice.label(),
            imgui::ComboBoxFlags::HEIGHT_LARGEST,
        ) {
            for &choice in SizeChoice::ALL {
                let selected = choice == self.size_choice;
                let picked = ui
                    .selectable_config(choice.label())
                    .selected(selected)
                    .build();
                crate::accessibility::record_list_item(ui, choice.label(), true);
                if picked {
                    self.select_size(choice);
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Size", true);

        let dims_disabled = !self.size_choice.is_custom();
        ui.text("Height");
        let guard = ui.begin_disabled(dims_disabled);
        ui.set_next_item_width(-1.0);
        ui.input_text("##edit-sheet-height", &mut self.height_text)
            .build();
        let height_label = format!("Height: {}", self.height_text);
        crate::accessibility::record_input(ui, &height_label, !dims_disabled);
        drop(guard);

        ui.text("Width");
        let guard = ui.begin_disabled(dims_disabled);
        ui.set_next_item_width(-1.0);
        ui.input_text("##edit-sheet-width", &mut self.width_text)
            .build();
        let width_label = format!("Width: {}", self.width_text);
        crate::accessibility::record_input(ui, &width_label, !dims_disabled);
        drop(guard);

        ui.text("Revision");
        ui.set_next_item_width(-1.0);
        ui.input_text("##edit-sheet-revision", &mut self.revision)
            .build();
        crate::accessibility::record_input(ui, "Revision", true);
    }

    fn draw_options_column(&mut self, ui: &Ui) {
        const SOURCES: &[&str] = &["Model", "Drawing"];
        ui.text("Text Property Source");
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo(
            "##edit-sheet-text-source",
            SOURCES[self.text_property_source],
        ) {
            for (idx, label) in SOURCES.iter().enumerate() {
                let picked = ui
                    .selectable_config(*label)
                    .selected(idx == self.text_property_source)
                    .build();
                crate::accessibility::record_list_item(ui, label, true);
                if picked {
                    self.text_property_source = idx;
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Text Property Source", true);

        ui.spacing();
        ui.text("Orientation");
        self.draw_orientation_diagram(ui);

        if crate::accessibility::radio_button_bool(
            ui,
            "Portrait",
            self.orientation == SHEET_PORTRAIT,
            true,
        ) && self.orientation != SHEET_PORTRAIT
        {
            self.set_orientation(SHEET_PORTRAIT);
        }
        ui.same_line();
        if crate::accessibility::radio_button_bool(
            ui,
            "Landscape",
            self.orientation == SHEET_LANDSCAPE,
            true,
        ) && self.orientation != SHEET_LANDSCAPE
        {
            self.set_orientation(SHEET_LANDSCAPE);
        }

        ui.spacing();
        crate::accessibility::checkbox(
            ui,
            "Exclude from count",
            &mut self.exclude_from_count,
            true,
        );
        crate::accessibility::checkbox(
            ui,
            "Exclude from printing",
            &mut self.exclude_from_printing,
            true,
        );
    }

    fn draw_orientation_diagram(&mut self, ui: &Ui) {
        if crate::accessibility::radio_button_bool(
            ui,
            "Upper Left",
            self.title_block_at == TOP_LEFT_TITLE_BLOCK,
            true,
        ) {
            self.title_block_at = TOP_LEFT_TITLE_BLOCK;
        }
        ui.same_line_with_pos(150.0);
        if crate::accessibility::radio_button_bool(
            ui,
            "Upper Right",
            self.title_block_at == TOP_RIGHT_TITLE_BLOCK,
            true,
        ) {
            self.title_block_at = TOP_RIGHT_TITLE_BLOCK;
        }

        let origin = ui.cursor_screen_pos();
        let box_size = [120.0_f32, 72.0_f32];
        let sheet_size = if self.orientation == SHEET_PORTRAIT {
            [44.0_f32, 60.0_f32]
        } else {
            [68.0_f32, 46.0_f32]
        };
        let min = [
            origin[0] + (box_size[0] - sheet_size[0]) * 0.5 + 40.0,
            origin[1] + (box_size[1] - sheet_size[1]) * 0.5,
        ];
        let max = [min[0] + sheet_size[0], min[1] + sheet_size[1]];
        let list = ui.get_window_draw_list();
        list.add_rect(min, max, [0.95, 0.96, 0.98, 1.0])
            .filled(true)
            .build();
        list.add_rect(min, max, [0.15, 0.18, 0.22, 1.0])
            .thickness(1.5)
            .build();
        let tb_w = 18.0_f32;
        let tb_h = 10.0_f32;
        let tb_left = matches!(
            self.title_block_at,
            TOP_LEFT_TITLE_BLOCK | BOTTOM_LEFT_TITLE_BLOCK
        );
        let tb_top = matches!(
            self.title_block_at,
            TOP_LEFT_TITLE_BLOCK | TOP_RIGHT_TITLE_BLOCK
        );
        let tb_min = [
            if tb_left {
                min[0] + 2.0
            } else {
                max[0] - tb_w - 2.0
            },
            if tb_top {
                min[1] + 2.0
            } else {
                max[1] - tb_h - 2.0
            },
        ];
        let tb_max = [tb_min[0] + tb_w, tb_min[1] + tb_h];
        list.add_rect(tb_min, tb_max, [0.16, 0.45, 0.78, 0.9])
            .filled(true)
            .build();
        list.add_text(
            [tb_min[0] + 2.0, tb_min[1] - 1.0],
            [1.0, 1.0, 1.0, 1.0],
            "TB",
        );
        ui.dummy([box_size[0] + 80.0, box_size[1]]);

        if crate::accessibility::radio_button_bool(
            ui,
            "Lower Left",
            self.title_block_at == BOTTOM_LEFT_TITLE_BLOCK,
            true,
        ) {
            self.title_block_at = BOTTOM_LEFT_TITLE_BLOCK;
        }
        ui.same_line_with_pos(150.0);
        if crate::accessibility::radio_button_bool(
            ui,
            "Lower Right",
            self.title_block_at == BOTTOM_RIGHT_TITLE_BLOCK,
            true,
        ) {
            self.title_block_at = BOTTOM_RIGHT_TITLE_BLOCK;
        }
    }

    fn draw_buttons(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let parsed = self.parsed_mm_dimensions();
        let can_ok = !self.name.trim().is_empty() && parsed.is_some() && state.document.is_some();
        let mut open = self.open;
        super::draw_sheet_modal_footer(ui, can_ok, &mut open, || {
            if let (Some(drawing), Some([width_mm, height_mm])) = (state.document, parsed) {
                let (size, size_preset) = self.size_choice.to_model();
                actions.push(GuiShellAction::DrawingSheet(
                    GuiDrawingSheetAction::EditSheet(Box::new(GuiDrawingSheetEditRequest {
                        drawing,
                        sheet_index: self.sheet_index,
                        name: self.name.trim().to_owned(),
                        size,
                        size_preset: size_preset.to_owned(),
                        orientation: self.orientation,
                        width_mm,
                        height_mm,
                        revision: self.revision.clone(),
                        title_block_at: self.title_block_at,
                        exclude_from_count: self.exclude_from_count,
                        exclude_from_printing: self.exclude_from_printing,
                    })),
                ));
            }
        });
        self.open = open;
    }

    fn select_size(&mut self, next: SizeChoice) {
        let prev_mm = self.parsed_mm_dimensions();
        self.size_choice = next;
        if let Some([pw, ph]) = next.portrait_native() {
            let (w, h) = if self.orientation == SHEET_LANDSCAPE {
                (ph, pw)
            } else {
                (pw, ph)
            };
            self.width_text = format_dimension(w);
            self.height_text = format_dimension(h);
        } else if let Some([w_mm, h_mm]) = prev_mm {
            let (w, h) = if next.is_inch() {
                (w_mm / MM_PER_INCH, h_mm / MM_PER_INCH)
            } else {
                (w_mm, h_mm)
            };
            self.width_text = format_dimension(w);
            self.height_text = format_dimension(h);
        }
    }

    fn set_orientation(&mut self, next: SheetOrientation) {
        self.orientation = next;
        if let Some([pw, ph]) = self.size_choice.portrait_native() {
            let (w, h) = if next == SHEET_LANDSCAPE {
                (ph, pw)
            } else {
                (pw, ph)
            };
            self.width_text = format_dimension(w);
            self.height_text = format_dimension(h);
        } else {
            std::mem::swap(&mut self.width_text, &mut self.height_text);
        }
    }

    fn parsed_mm_dimensions(&self) -> Option<[f64; 2]> {
        let width: f64 = self.width_text.trim().parse().ok()?;
        let height: f64 = self.height_text.trim().parse().ok()?;
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return None;
        }
        if self.size_choice.is_inch() {
            Some([width * MM_PER_INCH, height * MM_PER_INCH])
        } else {
            Some([width, height])
        }
    }
}
