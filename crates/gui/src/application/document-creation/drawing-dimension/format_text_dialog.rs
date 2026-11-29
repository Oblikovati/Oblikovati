// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Format Text dialog for editing a drawing dimension member's text template.
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::drawing::DrawingDimensionDefinition;

pub(crate) const DIM_FORMAT_TEXT_WINDOW: &str = "Format Text###drawing-dim-format-text";
const WINDOW_WIDTH: f32 = 420.0;
const WINDOW_HEIGHT: f32 = 310.0;
const PRESETS: [&str; 1] = ["No Preset"];
const FONTS: [&str; 3] = ["ISOPEUR", "Arial", "Tahoma"];
const SIZES: [&str; 4] = ["2.5 mm", "3.5 mm", "5.0 mm", "7.0 mm"];
const PROP_TYPES: [&str; 2] = ["Dimension Properties", "Sheet Properties"];
const PROP_NAMES: [&str; 3] = ["VALUE", "SCALE", "SHEET"];

/// Owns the dockable Format Text editor opened from a baseline dimension set member's Text action.
pub(crate) struct DimensionFormatTextDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    working: Option<DrawingDimensionDefinition>,
    preset: usize,
    font: usize,
    size: usize,
    bold: bool,
    italic: bool,
    underline: bool,
    prop_type: usize,
    prop_name: usize,
}

impl Default for DimensionFormatTextDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            working: None,
            preset: 0,
            font: 0,
            size: 1,
            bold: false,
            italic: false,
            underline: false,
            prop_type: 0,
            prop_name: 0,
        }
    }
}

impl DockableWindow for DimensionFormatTextDialog {}

impl DimensionFormatTextDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DIM_FORMAT_TEXT_WINDOW, &self.dock_state)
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

    pub(crate) fn open_for(&mut self, document: u64, mut dimension: DrawingDimensionDefinition) {
        if dimension.text_template.is_empty() {
            dimension.text_template = "<<>>".into();
        }
        self.document = Some(document);
        self.working = Some(dimension);
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.working = None;
        self.document = None;
    }

    pub(crate) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) -> bool {
        if !self.is_open() {
            return false;
        }
        let Some(doc_id) = self.document else {
            return false;
        };
        let mut keep_open = true;
        let mut closed = false;
        let _token = Self::dockable_window(ui, DIM_FORMAT_TEXT_WINDOW, &mut keep_open)
            .size(
                [WINDOW_WIDTH, WINDOW_HEIGHT],
                imgui::Condition::FirstUseEver,
            )
            .begin();
        if let Some(_win) = _token {
            ui.set_next_item_width(150.0);
            ui.combo_simple_string("Preset", &mut self.preset, &PRESETS);
            ui.separator();
            ui.set_next_item_width(120.0);
            ui.combo_simple_string("Font", &mut self.font, &FONTS);
            ui.same_line();
            ui.set_next_item_width(85.0);
            ui.combo_simple_string("Size", &mut self.size, &SIZES);
            ui.checkbox("Bold", &mut self.bold);
            ui.same_line();
            ui.checkbox("Italic", &mut self.italic);
            ui.same_line();
            ui.checkbox("Underline", &mut self.underline);
            ui.separator();
            ui.set_next_item_width(150.0);
            ui.combo_simple_string("Type", &mut self.prop_type, &PROP_TYPES);
            ui.same_line();
            ui.set_next_item_width(95.0);
            ui.combo_simple_string("Property", &mut self.prop_name, &PROP_NAMES);
            ui.same_line();
            if ui.button("Add Parameter")
                && let Some(dim) = self.working.as_mut()
            {
                let token = PROP_NAMES[self.prop_name];
                dim.text_template.push_str(&format!("<{token}>"));
            }
            ui.separator();
            if let Some(dim) = self.working.as_mut() {
                ui.input_text_multiline(
                    "##dim-format-text-body",
                    &mut dim.text_template,
                    [396.0, 92.0],
                )
                .build();
            }
            ui.separator();
            if ui.button("OK") {
                if let Some(dim) = self.working.clone() {
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::Update {
                            drawing: doc_id,
                            dimension: Box::new(dim),
                        },
                    ));
                }
                self.close();
                closed = true;
            }
            ui.same_line();
            if ui.button("Cancel")
                || (!ui.io().want_capture_keyboard && ui.is_key_pressed(imgui::Key::Escape))
            {
                self.close();
                closed = true;
            }
        }
        if !keep_open && self.open {
            self.close();
            closed = true;
        }
        closed
    }
}
