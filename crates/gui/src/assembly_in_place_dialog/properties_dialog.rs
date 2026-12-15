// SPDX-License-Identifier: GPL-2.0-only
//! Tabbed Occurrence Properties dockable window (Summary, Project, Status, Custom, Occurrence, Physical).
use super::types::{GuiAssemblyInPlaceAction, GuiOccurrencePropertiesSnapshot};
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::DockableWindow;
use crate::{GuiBrowserChoice, GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(crate) const OCCURRENCE_PROPERTIES_TITLE: &str = "Occurrence Properties";

#[derive(Default)]
pub(crate) struct OccurrencePropertiesDialog {
    dock: crate::dockable_lifecycle::DockableState,
    snapshot: Option<GuiOccurrencePropertiesSnapshot>,
}

impl DockableWindow for OccurrencePropertiesDialog {}

impl OccurrencePropertiesDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(OCCURRENCE_PROPERTIES_TITLE, &self.dock)
    }

    pub(crate) fn close(&mut self) {
        self.dock.set_open(false);
        self.snapshot = None;
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let next = state
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.occurrence_properties.clone());
        match next {
            Some(snapshot) => {
                self.snapshot = Some(snapshot);
                self.dock.set_open(true);
            }
            None => {
                if self.dock.is_open() {
                    self.close();
                }
                return;
            }
        }
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        let mut open = true;
        let mut close_clicked = false;
        let size = [480., 360.];
        let origin = [
            area.left + ((area.right - area.left) - size[0]).max(24.) * 0.5,
            area.top + 36.,
        ];
        Self::fit_dockable(ui, OCCURRENCE_PROPERTIES_TITLE, origin, size);
        if let Some(_win) =
            Self::dockable_window(ui, OCCURRENCE_PROPERTIES_TITLE, &mut open).begin()
        {
            crate::accessibility::record_dialog(ui, OCCURRENCE_PROPERTIES_TITLE);
            if let Some(_tabs) = ui.tab_bar("##occurrence-props-tabs") {
                if let Some(_tab) = ui.tab_item("Summary") {
                    ui.text(format!("Title: {}", snapshot.part_number));
                    ui.text("Author: ");
                }
                if let Some(_tab) = ui.tab_item("Project") {
                    ui.text("Part Number:");
                    ui.same_line();
                    let mut pn = snapshot.part_number.clone();
                    ui.set_next_item_width(260.);
                    ui.input_text("##occ-prop-part-number", &mut pn)
                        .read_only(true)
                        .build();
                    crate::accessibility::record_input(ui, "Part Number", true);
                }
                if let Some(_tab) = ui.tab_item("Status") {
                    ui.text("Design State: Work In Progress");
                }
                if let Some(_tab) = ui.tab_item("Custom") {
                    ui.text_disabled("No custom properties defined.");
                }
                if let Some(_tab) = ui.tab_item("Occurrence") {
                    draw_occurrence_tab(ui, state, &snapshot, actions);
                }
                if let Some(_tab) = ui.tab_item("Physical") {
                    draw_physical_tab(ui, &snapshot);
                }
            }
            ui.separator();
            let close_btn = ui.button_with_size("Close", [80., 0.]);
            crate::accessibility::record_button(ui, "Close", true);
            if close_btn {
                close_clicked = true;
            }
        }
        if !open || close_clicked {
            self.close();
            actions.push(GuiShellAction::AssemblyInPlace(
                GuiAssemblyInPlaceAction::CloseOccurrenceProperties,
            ));
        }
    }
}

fn draw_occurrence_tab(
    ui: &Ui,
    state: &GuiCommandState,
    snapshot: &GuiOccurrencePropertiesSnapshot,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text(format!("Name: {}", snapshot.name));
    ui.text(format!("BOM Structure: {}", snapshot.bom_structure_display));
    ui.separator();
    let mut suppressed = snapshot.suppressed;
    if crate::accessibility::checkbox(ui, "Suppress", &mut suppressed, true) {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: GuiBrowserChoice::SetOccurrenceSuppressed {
                path: snapshot.path.clone(),
                suppressed,
            },
        });
    }
    let non_virtual = !snapshot.virtual_;
    let disabled = ui.begin_disabled(!non_virtual);
    let mut visible = true;
    let _ = crate::accessibility::checkbox(ui, "Visible", &mut visible, non_virtual);
    let mut enabled = true;
    let _ = crate::accessibility::checkbox(ui, "Enabled", &mut enabled, non_virtual);
    let mut grounded = false;
    let _ = crate::accessibility::checkbox(ui, "Grounded", &mut grounded, non_virtual);
    ui.text("Appearance:");
    ui.same_line();
    let mut appearance = "As Material".to_owned();
    ui.set_next_item_width(180.);
    ui.input_text("##occ-prop-appearance", &mut appearance)
        .read_only(true)
        .build();
    crate::accessibility::record_input(ui, "Appearance", non_virtual);
    ui.text("Offset from Parent Assembly Origin:");
    for label in ["X", "Y", "Z", "Rx", "Ry", "Rz"] {
        let mut zero = "0.000".to_owned();
        ui.text(format!("{label}:"));
        ui.same_line();
        ui.set_next_item_width(90.);
        ui.input_text(format!("##occ-offset-{label}"), &mut zero)
            .read_only(true)
            .build();
        crate::accessibility::record_input(ui, label, non_virtual);
    }
    drop(disabled);
}

fn draw_physical_tab(ui: &Ui, snapshot: &GuiOccurrencePropertiesSnapshot) {
    ui.text(format!("Material: {}", snapshot.material));
    ui.separator();
    ui.text(format!("Mass: {}", snapshot.mass));
    ui.text(format!("Area: {}", snapshot.area));
    ui.text(format!("Volume: {}", snapshot.volume));
    ui.separator();
    ui.text("Center of Gravity:");
    ui.text(format!("X: {}", snapshot.center_of_gravity[0]));
    ui.text(format!("Y: {}", snapshot.center_of_gravity[1]));
    ui.text(format!("Z: {}", snapshot.center_of_gravity[2]));
    ui.separator();
    ui.text("Principal Moments:");
    ui.text(format!("Ixx: {}", snapshot.principal_moments[0]));
    ui.text(format!("Iyy: {}", snapshot.principal_moments[1]));
    ui.text(format!("Izz: {}", snapshot.principal_moments[2]));
}
