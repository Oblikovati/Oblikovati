// SPDX-License-Identifier: GPL-2.0-only
//! The Create In-Place Component window (#4433). The host opens and closes it; the values stay here
//! until OK.

mod draft;
mod location_chooser;
mod template_browser;
#[cfg(test)]
mod tests;
pub mod types;

use crate::accessibility::{checkbox, record_button, record_input};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use draft::ComponentDraft;
use imgui::Ui;
use oblikovati_api::types::{
    BOM_INSEPARABLE, BOM_NORMAL, BOM_PHANTOM, BOM_PURCHASED, BOM_REFERENCE, BOMStructure,
};
use types::GuiComponentCreationAction as Action;

const WINDOW: &str = "Create In-Place Component";
const NAME_MESSAGE: &str = "Component Name";
const EMPTY_NAME: &str = "The new file name cannot be empty.";
const NAME_HELP: &str =
    "Type a name in New Component Name. The component and its file get this name.";
const WINDOW_HELP: &str = "OK asks for a face or a plane, and then puts the new component there. \
                           A virtual component has no file and no geometry.";
const POSITION: [f32; 2] = [360., 160.];
const SIZE: [f32; 2] = [560., 330.];
const NAME_WIDTH: f32 = 250.;
const SECOND_COLUMN: f32 = 280.;
const BROWSE_WIDTH: f32 = 34.;
const STRUCTURES: [(BOMStructure, &str); 5] = [
    (BOM_NORMAL, "Normal"),
    (BOM_INSEPARABLE, "Inseparable"),
    (BOM_PURCHASED, "Purchased"),
    (BOM_PHANTOM, "Phantom"),
    (BOM_REFERENCE, "Reference"),
];

#[derive(Default)]
pub(crate) struct ComponentCreationUi {
    dock: DockableState,
    draft: ComponentDraft,
    templates: template_browser::TemplateBrowser,
    chooser: location_chooser::LocationChooser,
    open_name_message: bool,
    show_help: bool,
}

impl DockableWindow for ComponentCreationUi {}

impl ComponentCreationUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.component_creation.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(open) = &state.component_creation else {
            return;
        };
        if self.draft.request != open.request {
            self.draft = ComponentDraft::new(open, &state.project_templates);
            self.show_help = false;
        }
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut keep_open, mut answer) = (true, None);
        Self::dockable_window(ui, WINDOW, &mut keep_open)
            .build(|| answer = self.contents(ui, open.refusal.as_deref()));
        let closed = (!keep_open).then_some(Action::Cancel);
        actions.extend(answer.or(closed).map(GuiShellAction::ComponentCreation));
    }

    fn contents(&mut self, ui: &Ui, refusal: Option<&str>) -> Option<Action> {
        self.name_row(ui);
        self.location_row(ui);
        self.structure_row(ui);
        self.plane_option(ui);
        let help = self.show_help.then_some(WINDOW_HELP);
        for text in refusal.into_iter().chain(help) {
            ui.plain_text_wrapped(text);
        }
        ui.separator();
        let answer = self.buttons(ui);
        self.name_message(ui);
        self.templates.draw(ui, &mut self.draft);
        self.chooser.draw(ui, &mut self.draft);
        answer
    }

    fn name_row(&mut self, ui: &Ui) {
        ui.plain_text("New Component Name");
        ui.same_line_with_pos(SECOND_COLUMN);
        ui.disabled(self.draft.is_virtual, || ui.plain_text("Template"));
        ui.set_next_item_width(NAME_WIDTH);
        if std::mem::take(&mut self.draft.select_name) {
            ui.set_keyboard_focus_here();
        }
        ui.input_text("##component-name", &mut self.draft.name)
            .auto_select_all(true)
            .build();
        record_input(ui, "New Component Name", &self.draft.name, true);
        ui.same_line_with_pos(SECOND_COLUMN);
        self.template_choice(ui);
    }

    fn template_choice(&mut self, ui: &Ui) {
        let enabled = !self.draft.is_virtual;
        let _disabled = ui.begin_disabled(!enabled);
        let label = |it: &types::GuiComponentTemplate| it.label();
        let present = self.draft.template().map(label).unwrap_or_default();
        ui.set_next_item_width(-(BROWSE_WIDTH + 8.));
        let list = ui.drop_list("##component-template", &present);
        if let Some(_list) = list.name(format!("Template: {present}")).open() {
            self.template_rows(ui);
        }
        ui.same_line();
        if ui.button_with_size("...##component-templates", [BROWSE_WIDTH, 0.]) {
            self.templates.open();
        }
        record_button(ui, "Browse Templates", enabled);
    }

    fn template_rows(&mut self, ui: &Ui) {
        let labels: Vec<_> = self.draft.templates.iter().map(|it| it.label()).collect();
        for (index, label) in labels.iter().enumerate() {
            let is_present = index == self.draft.template_index();
            if ui.choice_row_config(label).selected(is_present).build() {
                self.draft.choose_template(index);
            }
        }
    }

    fn location_row(&mut self, ui: &Ui) {
        let enabled = !self.draft.is_virtual;
        let _disabled = ui.begin_disabled(!enabled);
        ui.plain_text("New File Location");
        ui.set_next_item_width(-(BROWSE_WIDTH + 8.));
        ui.input_text("##component-location", &mut self.draft.location)
            .build();
        record_input(ui, "New File Location", &self.draft.location, enabled);
        ui.same_line();
        if ui.button_with_size("...##component-folder", [BROWSE_WIDTH, 0.]) {
            self.chooser.open(&self.draft);
        }
        record_button(ui, "Browse Location", enabled);
    }

    fn structure_row(&mut self, ui: &Ui) {
        ui.plain_text("Default BOM Structure");
        ui.set_next_item_width(NAME_WIDTH);
        let present = self.present_structure_label();
        let name = format!("Default BOM Structure: {present}");
        if let Some(_list) = ui
            .drop_list("##component-structure", present)
            .name(name)
            .open()
        {
            self.structure_choices(ui);
        }
        ui.same_line_with_pos(SECOND_COLUMN);
        let mut is_virtual = self.draft.is_virtual;
        if ui.check_row("Virtual Component", &mut is_virtual) {
            self.draft.set_virtual(is_virtual);
        }
    }

    fn present_structure_label(&self) -> &'static str {
        STRUCTURES
            .iter()
            .find_map(|(s, l)| (*s == self.draft.structure).then_some(*l))
            .unwrap_or("")
    }

    fn structure_choices(&mut self, ui: &Ui) {
        for (structure, label) in STRUCTURES {
            let is_present = structure == self.draft.structure;
            if ui.choice_row_config(label).selected(is_present).build() {
                self.draft.structure = structure;
            }
        }
    }

    fn plane_option(&mut self, ui: &Ui) {
        let enabled = self.draft.takes_plane_option();
        let _disabled = ui.begin_disabled(!enabled);
        let label = "Constrain sketch plane to selected face or plane";
        checkbox(ui, label, &mut self.draft.constrain, enabled);
    }

    fn buttons(&mut self, ui: &Ui) -> Option<Action> {
        self.show_help ^= button(ui, "Help");
        ui.same_line();
        let accepted = button(ui, "OK");
        ui.same_line();
        if button(ui, "Cancel") {
            return Some(Action::Cancel);
        }
        if !accepted {
            return None;
        }
        let component = self.draft.component();
        self.open_name_message = component.is_none();
        component.map(Action::Create)
    }

    fn name_message(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.open_name_message) {
            self.show_help = false;
            ui.open_popup(NAME_MESSAGE);
        }
        let popup = ui.modal_popup_config(NAME_MESSAGE);
        let Some(_message) = popup.always_auto_resize(true).begin_popup() else {
            return;
        };
        crate::accessibility::record_dialog(ui, NAME_MESSAGE);
        ui.plain_text(EMPTY_NAME);
        if self.show_help {
            ui.plain_text(NAME_HELP);
        }
        self.name_message_buttons(ui);
    }

    fn name_message_buttons(&mut self, ui: &Ui) {
        if button(ui, "OK") {
            self.show_help = false;
            ui.close_current_popup();
        }
        ui.same_line();
        self.show_help |= button(ui, "Help");
    }
}

fn button(ui: &Ui, label: &str) -> bool {
    let pressed = ui.button_with_size(label, [84., 0.]);
    record_button(ui, label, true);
    pressed
}
