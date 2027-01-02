// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::application::document_opening::OpenDialog;
use crate::application::document_saving::{
    close_prompt::{CloseOutcome, ClosePrompt},
    first_saves::FirstSaves,
    folder_browser::DialogEnd,
    save_as::SaveAsDialog,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};
#[path = "files/menu_art.rs"]
mod menu_art;
#[path = "files/new_menu.rs"]
mod new_menu;
#[path = "files/recent_menu.rs"]
mod recent_menu;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use recent_menu::RecentMenu;

const NOT_AVAILABLE: &str = "This command is not available in this build.";
const SAVE_AS_COMMANDS: [(&str, &str); 3] = [
    (
        "Save Copy As",
        "Save a copy under a new name; the original file remains open.",
    ),
    (
        "Save Copy As Template",
        "Save a copy to the template folder.",
    ),
    (
        "Pack and Go",
        "Gather this file and what it references into one folder.",
    ),
];
const FILE_MENU_WIDTH: f32 = 560.;
#[derive(Default)]
pub(crate) struct GuiDocumentFiles {
    pub(crate) templates: crate::application::document_creation::TemplateChooser,
    recent_menu: RecentMenu,
    open: OpenDialog,
    save_as: SaveAsDialog,
    close_prompt: ClosePrompt,
    first_saves: FirstSaves,
    menu_requested: bool,
    options_requested: bool,
    check_updates_requested: bool,
    properties_requested: bool,
    /// Home covers the active document, so commands about that document have nothing to act on.
    pub home_in_front: bool,
}
impl GuiDocumentFiles {
    pub(crate) fn register_dockables(
        &mut self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.templates.register_dockables(registry)?;
        self.open.register_dockables(registry)
    }
    pub(crate) fn request_application_close(&mut self) {
        self.close_prompt.request_application_exit();
    }
    pub(crate) fn request_save_exit_environment(&mut self, document: u64) {
        self.close_prompt.request_save_exit_environment(document);
    }
    pub(crate) fn request_save_path(
        &mut self,
        document: u64,
        name: &str,
        kind: Option<oblikovati_api::types::DocumentType>,
    ) -> Result<(), String> {
        if document == 0 {
            return Err(format!(
                "save dialog document {document}: expected a nonzero document identity"
            ));
        }
        self.save_as.request(document, name, kind, false);
        Ok(())
    }
    pub(crate) fn menu(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        show_key_tip: bool,
        icons: &GuiRibbonIcons,
    ) {
        if std::mem::take(&mut self.menu_requested) {
            ui.open_popup("File");
        }
        if let Some(_menu) = open_file_menu(ui) {
            self.draw_file_menu_body(ui, state, actions, icons);
        }
        if show_key_tip {
            crate::ribbon_key_tips::badge(ui, "F");
        }
    }

    fn draw_file_menu_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
    ) {
        menu_art::shadow(ui);
        ui.columns(2, "file-menu-layout", false);
        ui.set_column_width(0, 200.);
        self.file_commands(ui, state, actions, icons);
        ui.next_column();
        ui.muted_text("Recent documents");
        self.recent_menu.rows(ui, state, actions, icons);
        ui.columns(1, "file-menu-layout-end", false);
        ui.separator();
        self.draw_file_menu_footer(ui, actions, icons);
        crate::widget_abi::dummy(ui, [FILE_MENU_WIDTH, 0.]);
    }

    fn draw_file_menu_footer(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
    ) {
        menu_art::command(ui, icons, IconGlyph::Preferences, true, || {
            self.options_requested |= ui.menu_row(menu_art::label("Options..."));
        });
        menu_art::command(ui, icons, IconGlyph::Preferences, true, || {
            self.check_updates_requested |= ui.menu_row(menu_art::label("Check for Updates..."));
        });
        menu_art::command(ui, icons, IconGlyph::WindowClose, true, || {
            if ui.menu_row(menu_art::label("Exit")) {
                actions.push(GuiShellAction::Exit);
            }
        });
    }

    fn file_commands(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
    ) {
        let idle = !state.transaction_open;
        let document = state.document.is_some();
        self.file_open_save_commands(ui, state, actions, icons, (idle, idle && document));
        draw_unavailable_file_commands(ui, icons);
        self.file_document_commands(ui, state, icons, document);
    }

    fn file_open_save_commands(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
        (idle, opened): (bool, bool),
    ) {
        use menu_art::command;
        command(ui, icons, IconGlyph::NewPart, idle, || {
            self.new_menu_item(ui, state)
        });
        command(ui, icons, IconGlyph::Open, idle, || {
            self.open_menu_item(ui, state)
        });
        self.file_save_close_commands(ui, state, actions, icons, opened);
    }

    fn file_save_close_commands(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
        opened: bool,
    ) {
        use menu_art::command;
        command(ui, icons, IconGlyph::Save, opened, || {
            file_save_item(ui, state, actions)
        });
        let save_as = opened && !self.home_in_front;
        command(ui, icons, IconGlyph::Save, save_as, || {
            self.save_as_menu_item(ui, state)
        });
        command(ui, icons, IconGlyph::WindowClose, opened, || {
            file_close_item(ui, state, actions)
        });
    }

    fn file_document_commands(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        icons: &GuiRibbonIcons,
        document: bool,
    ) {
        let props = document && !self.home_in_front;
        menu_art::command(ui, icons, IconGlyph::TemplateDocument, props, || {
            self.document_properties_item(ui, state);
        });
        menu_art::command(ui, icons, IconGlyph::Print, false, || {
            unavailable_file_item(ui, &menu_art::label("Print"), NOT_AVAILABLE);
        });
    }
    fn document_properties_item(&mut self, ui: &Ui, state: &GuiCommandState) {
        self.properties_requested |= ui
            .menu_row_config(menu_art::label("Document Properties"))
            .enabled(state.document.is_some() && !self.home_in_front)
            .build();
    }
    /// Request the File menu from a keyboard shortcut; example: `files.request_menu()`.
    pub(crate) fn request_menu(&mut self) {
        self.menu_requested = true;
    }
    /// Open the new-document chooser; example: from the Quick Access Toolbar.
    pub(crate) fn request_new(&mut self) {
        self.templates.request();
    }
    /// Open the Open dialog; example: from the Quick Access Toolbar.
    pub(crate) fn request_open(&mut self) {
        self.open.request();
    }
    /// Consume the File menu's request; example: `files.take_options_request()`.
    pub(crate) fn take_options_request(&mut self) -> bool {
        std::mem::take(&mut self.options_requested)
    }
    /// Consume the File menu's software update request.
    pub(crate) fn take_check_updates_request(&mut self) -> bool {
        std::mem::take(&mut self.check_updates_requested)
    }
    /// Consume the File menu's request; example: `files.take_properties_request()`.
    pub(crate) fn take_properties_request(&mut self) -> bool {
        std::mem::take(&mut self.properties_requested)
    }
    /// Show a captured window picture in Save As.
    pub(crate) fn receive_window_preview(&mut self, image: crate::GuiPreviewImage) {
        self.save_as.receive_window_preview(image);
    }
    pub(crate) fn receive_isometric_preview(
        &mut self,
        document: u64,
        image: crate::GuiPreviewImage,
    ) {
        self.save_as.receive_isometric_preview(document, image);
    }
    pub(crate) fn reject_isometric_preview(&mut self, document: u64, cause: String) {
        self.save_as.reject_isometric_preview(document, cause);
    }
    fn open_menu_item(&mut self, ui: &Ui, state: &GuiCommandState) {
        if ui
            .menu_row_config(menu_art::label("Open..."))
            .enabled(!state.transaction_open)
            .build()
        {
            self.open.request();
        }
    }
    /// Save As opens beside the menu with its related commands; only Save As itself is available.
    fn save_as_menu_item(&mut self, ui: &Ui, state: &GuiCommandState) {
        let enabled = state.document.is_some() && !state.transaction_open && !self.home_in_front;
        let Some(_menu) = ui.sub_menu_enabled(menu_art::label("Save As"), enabled) else {
            return;
        };
        let chosen = ui.menu_row("Save As...");
        ui.muted_text("Save under a new name and keep working on the new file.");
        if let Some(document) = state.document.filter(|_| chosen) {
            self.save_as
                .request(document, active_name(state), state.document_type, false);
        }
        for (label, description) in SAVE_AS_COMMANDS {
            unavailable_file_item(ui, label, NOT_AVAILABLE);
            ui.muted_text(description);
        }
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.open.validate()?;
        self.save_as.validate()
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        self.templates.panel(ui, state, actions, icons);
        self.open.panel(ui, state, actions);
    }
    pub(crate) fn answer_close_prompt(&mut self, choice: crate::GuiClosePromptChoice) {
        self.close_prompt.answer_accessibly(choice);
    }
    pub(crate) fn focus_close_prompt(&mut self, choice: crate::GuiClosePromptChoice) {
        self.close_prompt.focus_accessibly(choice);
    }
    pub(crate) fn close_prompt_semantics(&self) -> Option<crate::GuiClosePrompt> {
        self.close_prompt.semantics()
    }
    /// Route this frame's closes, then draw the prompts and Save As. Runs after every control has
    /// drawn, and answered closes join `actions` after the routing so no answer is asked twice.
    /// Example: `files.closing_panel(ui, &state, &mut actions)` at the end of the frame.
    pub(crate) fn closing_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let busy = self.save_as.is_open() || self.first_saves.is_waiting();
        let exit_saves = self
            .close_prompt
            .advance_application_exit(state, actions, busy);
        self.first_saves.extend(exit_saves);
        let routed = self.close_prompt.intercept(state, actions);
        self.apply_close_outcome(routed, actions);
        let answered = self.close_prompt.panel(ui, state);
        self.apply_close_outcome(answered, actions);
        self.next_first_save(state, actions);
        self.finish_save_as_panel(ui, state, actions);
    }

    fn finish_save_as_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.save_as.panel(ui, state, actions) {
            Some(DialogEnd::Cancelled) => {
                self.first_saves.cancel();
                self.close_prompt.cancel_application_exit();
            }
            Some(DialogEnd::Accepted) => self.close_prompt.resume_application_exit(),
            None => {}
        }
    }
    fn apply_close_outcome(&mut self, outcome: CloseOutcome, actions: &mut Vec<GuiShellAction>) {
        actions.extend(outcome.actions);
        self.first_saves.extend(outcome.first_saves);
    }
    fn next_first_save(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if self.save_as.is_open() {
            return;
        }
        if let Some(document) = self.first_saves.next(state, actions) {
            self.save_as.request(
                document,
                document_name(state, document),
                state.document_type,
                true,
            );
        }
    }
    /// A dialog must open or a held close must continue; GUI frames otherwise wait for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.close_prompt.needs_frame()
            || self.first_saves.is_waiting()
            || self.save_as.is_opening()
            || self.open.is_opening()
            || self.templates.needs_frame()
    }
}
fn document_name(state: &GuiCommandState, document: u64) -> &str {
    state
        .documents
        .iter()
        .find(|row| row.id == document)
        .map_or("Part", |row| row.name.as_str())
}
fn active_name(state: &GuiCommandState) -> &str {
    state
        .document
        .map_or("Part", |document| document_name(state, document))
}
fn unavailable_file_item(ui: &Ui, label: &str, reason: &str) {
    ui.menu_row_config(label).enabled(false).build();
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text(reason);
    }
}
fn file_save_item(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let can_save = state.document.is_some() && !state.transaction_open;
    if ui
        .menu_row_config(menu_art::label("Save"))
        .enabled(can_save)
        .build()
    {
        actions.push(GuiShellAction::Save);
    }
}
fn file_close_item(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let chosen = ui
        .menu_row_config(menu_art::label("Close"))
        .enabled(state.document.is_some() && !state.transaction_open)
        .build();
    if let Some(id) = state.document.filter(|_| chosen) {
        actions.push(GuiShellAction::CloseDocument(
            oblikovati_api::wire::CloseDocumentArgs { id, force: false },
        ));
    }
}
fn open_file_menu(ui: &Ui) -> Option<imgui::MenuToken<'_>> {
    let [fill, _, _, text] = crate::theme::brand_action_colors(ui);
    let _selected = ui.push_style_color(StyleColor::Header, fill);
    let open = crate::widget_abi::popup_is_open(ui, c"File");
    let _hovered = open.then(|| ui.push_style_color(StyleColor::HeaderHovered, fill));
    let _text = open.then(|| ui.push_style_color(StyleColor::Text, text));
    let padding = ui.clone_style().window_padding[0];
    let size = [FILE_MENU_WIDTH + 2. * padding, 0.];
    crate::widget_abi::window_size(ui, size, imgui::Condition::Appearing);
    ui.menu_tab("File")
}
fn draw_unavailable_file_commands(ui: &Ui, icons: &GuiRibbonIcons) {
    for (label, glyph) in [
        ("Export", IconGlyph::Save),
        ("Share", IconGlyph::Copy),
        ("Manage", IconGlyph::Preferences),
    ] {
        menu_art::command(ui, icons, glyph, false, || {
            unavailable_file_item(ui, &menu_art::label(label), NOT_AVAILABLE)
        });
    }
}
#[cfg(test)]
#[path = "files/tests.rs"]
mod tests;
