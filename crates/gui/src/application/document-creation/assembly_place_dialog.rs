// SPDX-License-Identifier: GPL-2.0-only
//! Place Component file chooser with model preview and representation options.
use crate::application::document_opening::FileInspections;
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog,
    dialog_buttons, file_name_field, file_type_field, full_path,
};
use crate::application::document_saving::save_as::draw_preview_image;
use crate::application::file_system::NativeFolders;
use crate::{GuiAssemblyPlacementAction, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use std::{path::Path, rc::Rc};

const FILE_CHOOSER: &str = "Place Component";
const DIALOG_SIZE: [f32; 2] = [980., 500.];
const PREVIEW_HEIGHT: f32 = 120.;
const NO_PREVIEW: &str = "No preview image";
const PRIMARY_STATE: &str = "[Primary]";
const LAST_ACTIVE_VIEW: &str = "Last Active";

pub(super) struct AssemblyPlaceDialog {
    requested: bool,
    opening: bool,
    assembly: Option<u64>,
    browser: FolderBrowser,
    types: FileTypeList,
    file_type: usize,
    file_name: String,
    file_escape: DialogEscape,
    inspections: FileInspections,
    model_state: usize,
    design_view: usize,
    associative: bool,
}
impl Default for AssemblyPlaceDialog {
    fn default() -> Self {
        Self {
            requested: false,
            opening: false,
            assembly: None,
            browser: FolderBrowser::new(Rc::new(NativeFolders)),
            types: FileTypeList::components(),
            file_type: 0,
            file_name: String::new(),
            file_escape: DialogEscape::default(),
            inspections: FileInspections::default(),
            model_state: 0,
            design_view: 0,
            associative: false,
        }
    }
}
impl AssemblyPlaceDialog {
    pub(super) fn request(&mut self) {
        self.requested = true;
    }
    pub(super) fn needs_frame(&self) -> bool {
        self.requested || self.opening || (self.assembly.is_some() && self.browser.selection_redraw)
    }
    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.requested {
            return;
        }
        if self.assembly != state.document || state.document_type != Some(DOCUMENT_ASSEMBLY) {
            self.assembly = None;
            self.opening = false;
        }
    }
    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.requested) && state.document_type == Some(DOCUMENT_ASSEMBLY) {
            self.assembly = state.document;
            self.opening = true;
            self.file_name.clear();
            self.file_type = 0;
            self.model_state = 0;
            self.design_view = 0;
            self.associative = false;
            self.browser.begin_showing();
            self.browser.refresh();
        }
        self.sync_before_docking(state);
        let Some(assembly) = self.assembly else {
            return;
        };
        if std::mem::take(&mut self.opening) {
            ui.open_popup(FILE_CHOOSER);
        }
        center_dialog(ui, DIALOG_SIZE);
        let Some(_chooser) = ui.begin_modal_popup(FILE_CHOOSER) else {
            return;
        };
        crate::accessibility::record_dialog(ui, FILE_CHOOSER);
        self.contents(ui, state, assembly, actions);
    }
    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        assembly: u64,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.columns(2, "place-component-layout", true);
        ui.set_column_width(0, BROWSER_COLUMN_WIDTH);
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, "Look in", filter) {
            if self.file_name != name {
                self.model_state = 0;
                self.design_view = 0;
                self.associative = false;
            }
            self.file_name = name;
        }
        ui.next_column();
        let path = full_path(&self.browser.folder, &self.file_name);
        self.inspections.follow(state, &mut self.browser);
        let selected = self.browser.selected_file().map(|_| path.clone());
        let wanted = selected
            .into_iter()
            .chain(self.browser.listed_for_pictures(filter));
        self.inspections.ask_next(wanted, actions);
        self.preview_box(ui, &path);
        self.options_pane(ui, &path);
        ui.columns(1, "place-component-layout-end", false);
        ui.separator();
        let entered = file_name_field(ui, &mut self.file_name);
        crate::accessibility::record_input(ui, "File name", true);
        file_type_field(ui, &self.types, &mut self.file_type);
        let requested_open = match self.browser.take_request() {
            FileRequest::Open(name) => {
                self.file_name = name;
                true
            }
            FileRequest::None | FileRequest::Properties(_) => false,
        };
        let can_open = !self.file_name.trim().is_empty();
        let end = if requested_open {
            Some(DialogEnd::Accepted)
        } else {
            dialog_buttons(ui, "Open", can_open, entered, &mut self.file_escape)
        };
        if end == Some(DialogEnd::Accepted) && can_open {
            let chosen_path = full_path(&self.browser.folder, &self.file_name);
            let stem = component_name_stem(&self.file_name);
            actions.push(GuiShellAction::AssemblyPlacement(
                GuiAssemblyPlacementAction::Start {
                    assembly,
                    path: Some(chosen_path),
                    source: None,
                    name_stem: stem,
                    associative: self.associative,
                },
            ));
            self.assembly = None;
            ui.close_current_popup();
        } else if end == Some(DialogEnd::Cancelled) {
            self.assembly = None;
            ui.close_current_popup();
        }
    }
    fn preview_box(&self, ui: &Ui, path: &str) {
        ui.child_window("##place-preview")
            .size([0., PREVIEW_HEIGHT])
            .border(true)
            .build(|| {
                let placeholder =
                    self.browser.highlighted_folder().is_some() || self.file_name.trim().is_empty();
                match self.inspections.picture_of(path).filter(|_| !placeholder) {
                    Some(image) => draw_preview_image(ui, image),
                    None => ui.text_disabled(NO_PREVIEW),
                }
            });
    }
    fn options_pane(&mut self, ui: &Ui, path: &str) {
        ui.spacing();
        ui.text("Options");
        let states = [PRIMARY_STATE];
        let state_shown = states
            .get(self.model_state)
            .copied()
            .unwrap_or(PRIMARY_STATE);
        let state_label = format!("Model State: {state_shown}");
        if let Some(row) =
            crate::widget_abi::popup_choice(ui, &state_label, "##place-model-state", &states)
        {
            self.model_state = row;
        }
        crate::accessibility::record_button(ui, &state_label, true);
        let inspected = self.inspections.of(path);
        let views = inspected.map_or(&[][..], |file| file.design_views.as_slice());
        let mut view_rows = vec![LAST_ACTIVE_VIEW, PRIMARY_STATE];
        view_rows.extend(views.iter().map(String::as_str));
        let view_shown = view_rows
            .get(self.design_view)
            .copied()
            .unwrap_or(LAST_ACTIVE_VIEW);
        let view_label = format!("Design View: {view_shown}");
        if let Some(row) =
            crate::widget_abi::popup_choice(ui, &view_label, "##place-design-view", &view_rows)
        {
            self.design_view = row;
        }
        crate::accessibility::record_button(ui, &view_label, true);
        crate::accessibility::checkbox(ui, "Associative", &mut self.associative, true);
    }
}

pub(crate) fn component_name_stem(file_name: &str) -> String {
    let trimmed = file_name.trim();
    Path::new(trimmed)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or(trimmed)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_name_stem_strips_extension() {
        assert_eq!(
            component_name_stem("LayoutComponent.opd"),
            "LayoutComponent"
        );
        assert_eq!(component_name_stem("sub-assembly.oad"), "sub-assembly");
        assert_eq!(component_name_stem("PlainPart"), "PlainPart");
    }

    #[test]
    fn pre_dock_sync_does_not_consume_a_new_request() {
        let mut dialog = AssemblyPlaceDialog::default();
        dialog.request();
        dialog.sync_before_docking(&GuiCommandState::default());
        assert!(dialog.requested);
    }

    #[test]
    fn document_change_closes_file_chooser() {
        let mut dialog = AssemblyPlaceDialog {
            assembly: Some(3),
            ..Default::default()
        };
        dialog.sync_before_docking(&GuiCommandState::default());
        assert!(dialog.assembly.is_none());
    }
}
