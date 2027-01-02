// SPDX-License-Identifier: GPL-2.0-only
//! The Place Component window: it chooses the file of a component (#4433). The host opens and
//! closes it, and it also owns the placement that follows.

use crate::accessible_controls::AccessibleControls;
use crate::application::document_opening::FileInspections;
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog,
    dialog_buttons, file_name_field, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use crate::declarative::preview_picture::draw_preview_image;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use std::rc::Rc;

const WINDOW: &str = "Place Component";
const SIZE: [f32; 2] = [980., 520.];
const PREVIEW_HEIGHT: f32 = 160.;
/// The API places the active state of a file, thus each list has one entry.
const MODEL_STATES: [&str; 1] = ["[Primary]"];
const DESIGN_VIEWS: [&str; 1] = ["Last Active"];

/// What the user does with the Place Component command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiPlacementAction {
    /// Place the component of this file.
    File(String),
    /// Turn the component by 90 degrees about X (0), Y (1), or Z (2) of the assembly.
    Turn(u8),
    /// Place one component at the origin of the assembly, and ground it.
    GroundAtOrigin,
    /// End the command; the placed components stay.
    End,
}

#[derive(Default)]
pub(crate) struct PlaceComponentUi {
    chooser: Option<Chooser>,
}

struct Chooser {
    browser: FolderBrowser,
    types: FileTypeList,
    file_type: usize,
    name: String,
    escape: DialogEscape,
    inspections: FileInspections,
}

impl PlaceComponentUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !state.choosing_component {
            self.chooser = None;
            return;
        }
        self.ensure_chooser_open(ui);
        center_dialog(ui, SIZE);
        if let Some(_window) = ui.modal_dialog(WINDOW) {
            let answer = self
                .chooser
                .as_mut()
                .and_then(|c| c.contents(ui, state, actions));
            actions.extend(answer.map(GuiShellAction::Placement));
        }
    }

    fn ensure_chooser_open(&mut self, ui: &Ui) {
        if self.chooser.is_none() {
            self.chooser = Some(Chooser::new());
            ui.open_popup(WINDOW);
        }
    }
}

impl Chooser {
    fn new() -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.refresh();
        Self {
            browser,
            types: FileTypeList::components(),
            file_type: 0,
            name: String::new(),
            escape: DialogEscape::default(),
            inspections: FileInspections::default(),
        }
    }

    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<GuiPlacementAction> {
        self.draw_columns(ui, state, actions);
        ui.separator();
        let entered = file_name_field(ui, &mut self.name);
        file_type_field(ui, &self.types, &mut self.file_type);
        if let FileRequest::Open(name) = self.browser.take_request() {
            return Some(self.file(&name));
        }
        let can_open = !self.name.trim().is_empty();
        match dialog_buttons(ui, "Open", can_open, entered, &mut self.escape)? {
            DialogEnd::Accepted => Some(self.file(&self.name)),
            DialogEnd::Cancelled => Some(GuiPlacementAction::End),
        }
    }

    fn draw_columns(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.columns(2, "place-component-layout", true);
        ui.set_column_width(0, BROWSER_COLUMN_WIDTH);
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, "Look in", filter) {
            self.name = name;
        }
        ui.next_column();
        self.preview(ui, state, actions);
        options(ui);
        ui.columns(1, "place-component-layout-end", false);
    }

    fn file(&self, name: &str) -> GuiPlacementAction {
        GuiPlacementAction::File(full_path(&self.browser.folder, name))
    }

    /// The picture that the file has in it.
    fn preview(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.inspections.follow(state, &mut self.browser);
        let path = full_path(&self.browser.folder, self.name.trim());
        let filter = self.types.filter(self.file_type);
        let listed = self.browser.listed_for_pictures(filter);
        let chosen = std::path::Path::new(&path).is_file().then(|| path.clone());
        self.inspections
            .ask_next(chosen.into_iter().chain(listed), actions);
        draw_preview_box(ui, self.inspections.picture_of(&path));
    }
}

fn draw_preview_box(ui: &Ui, picture: Option<&crate::GuiPreviewImage>) {
    ui.child_window("##place-preview")
        .size([0., PREVIEW_HEIGHT])
        .border(true)
        .build(|| match picture {
            Some(image) => {
                draw_preview_image(ui, image);
                let role = crate::GuiAccessibleRole::StaticText;
                crate::accessibility::record_last_item(ui, role, "Component preview", true);
            }
            None => ui.plain_text("No preview image"),
        });
}

fn options(ui: &Ui) {
    for (label, id, rows) in [
        ("Model State", "##place-model-state", &MODEL_STATES),
        ("Design View", "##place-design-view", &DESIGN_VIEWS),
    ] {
        let shown = format!("{label}: {}", rows[0]);
        let _ = crate::widget_abi::popup_choice(ui, &shown, id, rows);
    }
    // This version cannot follow a derived document of the component.
    let _disabled = ui.begin_disabled(true);
    crate::accessibility::checkbox(ui, "Associative", &mut false, false);
}
