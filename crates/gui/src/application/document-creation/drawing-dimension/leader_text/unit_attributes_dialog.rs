// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Edit Unit Attributes dialog for inspecting and overriding leader note unit settings.
use crate::declarative::view_models::drawing::GuiDrawingLeaderTextDefinition as DrawingLeaderTextDefinition;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const LEADER_UNIT_ATTRIBUTES_WINDOW: &str =
    "Edit Unit Attributes###drawing-leader-unit-attributes";

const LINEAR_UNITS: [&str; 5] = ["mm", "cm", "m", "in", "ft"];
const DECIMAL_MARKERS: [&str; 2] = ["Period", "Comma"];
const DISPLAY_STYLES: [&str; 3] = ["[Primary]", "Primary [Alternate]", "Primary / Alternate"];
const PRECISIONS: [&str; 5] = ["0", "0.1", "0.12", "0.123", "0.1234"];

/// Dockable Edit Unit Attributes dialog for a placed drawing leader note.
#[derive(Default)]
pub(crate) struct LeaderUnitAttributesDialog {
    dock_state: DockableState,
    pub(crate) open: bool,
    document: Option<u64>,
    standard_name: String,
    working: Option<DrawingLeaderTextDefinition>,
}

impl DockableWindow for LeaderUnitAttributesDialog {}

impl LeaderUnitAttributesDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(LEADER_UNIT_ATTRIBUTES_WINDOW, &self.dock_state)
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

    pub(crate) fn open_for(
        &mut self,
        document: u64,
        standard_name: &str,
        leader: DrawingLeaderTextDefinition,
    ) {
        self.document = Some(document);
        self.standard_name = if standard_name.trim().is_empty() {
            "Default Standard (ISO)".into()
        } else {
            standard_name.to_owned()
        };
        self.working = Some(leader);
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.working = None;
    }

    pub(crate) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !self.is_open() {
            return;
        }
        let Some(doc_id) = self.document else {
            return;
        };
        let mut keep_open = true;
        let mut commit = false;
        let mut cancel = false;
        if let Some(_win) = Self::dockable_window(ui, LEADER_UNIT_ATTRIBUTES_WINDOW, &mut keep_open)
            .size([470.0, 430.0], imgui::Condition::FirstUseEver)
            .begin()
            && let Some(leader) = self.working.as_mut()
        {
            let attrs = &mut leader.unit_attributes;
            ui.text(format!("Standard: {}", self.standard_name));
            ui.checkbox("Use Standards Notation", &mut attrs.use_standards_notation);
            ui.separator();

            let primary_disabled = ui.begin_disabled(attrs.use_standards_notation);
            ui.text("Primary Units");
            combo_str(
                ui,
                "Linear##primary",
                &mut attrs.primary_linear_units,
                &LINEAR_UNITS,
            );
            combo_str(
                ui,
                "Decimal##primary",
                &mut attrs.primary_decimal_marker,
                &DECIMAL_MARKERS,
            );
            ui.checkbox("Unit String##primary", &mut attrs.primary_unit_string);
            ui.same_line();
            ui.checkbox("Leading Zeros##primary", &mut attrs.primary_leading_zeros);
            ui.same_line();
            ui.checkbox("Trailing Zeros##primary", &mut attrs.primary_trailing_zeros);
            ui.separator();
            ui.checkbox("Alternate Units", &mut attrs.alternate_units_enabled);
            drop(primary_disabled);

            let alt_disabled =
                ui.begin_disabled(attrs.use_standards_notation || !attrs.alternate_units_enabled);
            combo_str(
                ui,
                "Linear##alt",
                &mut attrs.alternate_linear_units,
                &LINEAR_UNITS,
            );
            combo_str(
                ui,
                "Decimal##alt",
                &mut attrs.alternate_decimal_marker,
                &DECIMAL_MARKERS,
            );
            ui.checkbox("Unit String##alt", &mut attrs.alternate_unit_string);
            ui.same_line();
            ui.checkbox("Leading Zeros##alt", &mut attrs.alternate_leading_zeros);
            ui.same_line();
            ui.checkbox("Trailing Zeros##alt", &mut attrs.alternate_trailing_zeros);
            combo_str(
                ui,
                "Display Style",
                &mut attrs.alternate_display_style,
                &DISPLAY_STYLES,
            );
            let mut prec = usize::from(attrs.alternate_precision).min(PRECISIONS.len() - 1);
            ui.set_next_item_width(140.0);
            if ui.combo_simple_string("Precision", &mut prec, &PRECISIONS) {
                attrs.alternate_precision = prec as u8;
            }
            drop(alt_disabled);

            ui.separator();
            if ui.button("OK") {
                commit = true;
            }
            ui.same_line();
            if ui.button("Cancel")
                || (!ui.io().want_capture_keyboard && ui.is_key_pressed(imgui::Key::Escape))
            {
                cancel = true;
            }
        }
        if commit {
            if let Some(committed) = self.working.clone() {
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateLeaderText {
                        drawing: doc_id,
                        leader_text: Box::new(committed),
                    },
                ));
            }
            self.close();
        } else if cancel || !keep_open {
            self.close();
        }
    }
}

fn combo_str(ui: &Ui, label: &str, value: &mut String, choices: &[&str]) {
    let mut index = choices
        .iter()
        .position(|c| *c == value.as_str())
        .unwrap_or(0);
    ui.set_next_item_width(140.0);
    if ui.combo_simple_string(label, &mut index, choices) {
        *value = choices[index].to_owned();
    }
}
