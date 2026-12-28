// SPDX-License-Identifier: GPL-2.0-only
mod chooser_modal;
mod kind_selection;
mod template_catalog;
mod template_material;
mod template_navigation;
pub(crate) mod template_previews;
mod template_sort;
mod template_tiles;
#[path = "templates.rs"]
pub(crate) mod templates;
#[path = "workspaces.rs"]
pub(crate) mod workspaces;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use template_catalog::TemplateChoice;
use template_sort::{TemplateSort, size_heading};
use templates::{
    GuiDocumentTemplate, GuiTemplateFolder as TemplateFolder, GuiTemplateKind, GuiTemplateUnits,
    TEMPLATE_GROUPS,
};

#[derive(Default)]
pub(crate) struct TemplateChooser {
    requested: bool,
    folder: TemplateFolder,
    /// Folders left behind, most recent last, and those Back has passed through.
    folders_behind: Vec<TemplateFolder>,
    folders_ahead: Vec<TemplateFolder>,
    /// Kept between openings: reopening after Cancel shows the same choice.
    selected: Option<TemplateChoice>,
    remembered_project_template: Option<std::path::PathBuf>,
    project_context_seen: bool,
    active_project_location: Option<String>,
    project_template_revision: u64,
    /// A drawing template offers previews, and one must be accepted before it can be created.
    sheet_accepted: bool,
    view: TemplateView,
    ungrouped: bool,
    sort: TemplateSort,
    gallery_keyboard: bool,
    gallery_scroll_target: Option<template_navigation::GalleryScrollTarget>,
    gallery_scroll_frames: u8,
    gallery_scroll_y: Option<f32>,
    /// Folder row highlighted by keyboard navigation in the tree.
    folder_focus: Option<TemplateFolder>,
    /// A double click on a tile asks for what Create does.
    create_requested: bool,
}
fn size_text(bytes: Option<u64>) -> String {
    bytes.map_or_else(|| "-".to_string(), |bytes| format!("{bytes} B"))
}
/// How the gallery shows its tiles; a size is a row height until tiles have icons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TemplateView {
    ExtraLargeIcons,
    MediumIcons,
    SmallIcons,
    #[default]
    List,
    Details,
}
impl TemplateView {
    const ALL: [Self; 5] = [
        Self::ExtraLargeIcons,
        Self::MediumIcons,
        Self::SmallIcons,
        Self::List,
        Self::Details,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::ExtraLargeIcons => "Extra Large Icons",
            Self::MediumIcons => "Medium Icons",
            Self::SmallIcons => "Small Icons",
            Self::List => "List",
            Self::Details => "Details",
        }
    }
}
impl TemplateChooser {
    pub(crate) fn register_dockables(
        &mut self,
        _registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        Ok(())
    }
    fn details_layout(&self, ui: &Ui, state: &GuiCommandState) -> DetailsLayout {
        let mut widths = [
            ui.calc_text_size("Name v")[0],
            ui.calc_text_size("Size v")[0],
            ui.calc_text_size("Type")[0],
        ];
        let kinds = TEMPLATE_GROUPS
            .iter()
            .flat_map(|(_, kinds)| kinds.iter().copied())
            .collect::<Vec<_>>();
        for entry in self.catalog(state, &kinds) {
            widths[0] = widths[0].max(ui.calc_text_size(entry.title())[0]);
            widths[1] = widths[1].max(ui.calc_text_size(size_text(entry.bytes(state)))[0]);
            widths[2] = widths[2].max(ui.calc_text_size(entry.type_label())[0]);
        }
        let style = ui.clone_style();
        DetailsLayout::new(widths, style.indent_spacing, style.item_spacing[0])
    }
    fn contents(&mut self, ui: &Ui, state: &GuiCommandState, icons: &crate::icons::GuiRibbonIcons) {
        let gallery_width = gallery_column_width(ui.content_region_avail()[0]);
        ui.columns(3, "template-layout", true);
        ui.set_column_width(0, FOLDER_COLUMN_WIDTH);
        ui.set_column_width(1, gallery_width);
        ui.plain_text("Template folders");
        self.folders(ui);
        ui.next_column();
        self.navigation_bar(ui);
        self.gallery_panel(ui, state, icons);
        ui.next_column();
        self.details(ui, state);
        ui.columns(1, "template-layout-end", false);
    }
    fn gallery_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        let layout = self.details_layout(ui, state);
        let mut flags = imgui::WindowFlags::empty();
        flags.set(
            imgui::WindowFlags::HORIZONTAL_SCROLLBAR,
            self.view != TemplateView::List,
        );
        let width = self.gallery_width(ui, state, icons, layout);
        let size = [0., GALLERY_HEIGHT];
        let region = crate::widget_abi::child_region(ui, "##template-gallery", size, width, flags);
        if region.visible {
            self.gallery(ui, state, layout, icons);
        }
    }
    fn folders(&mut self, ui: &Ui) {
        self.navigate_folders(ui);
        let highlighted = self.folder_focus.unwrap_or(self.folder);
        for folder in TemplateFolder::ALL {
            let shown = highlighted == folder;
            if crate::widget_abi::dialog_selectable(ui, folder.label(), shown) {
                self.go_to(folder);
                self.folder_focus = Some(folder);
                self.gallery_keyboard = false;
            }
            crate::accessibility::record_last_item_checked(
                ui,
                crate::GuiAccessibleRole::ListItem,
                folder.label(),
                true,
                Some(shown),
            );
        }
    }
    /// Choosing a folder starts a new path: what Back had passed through is gone.
    fn go_to(&mut self, folder: TemplateFolder) {
        self.folder_focus = None;
        if folder != self.folder {
            self.folders_behind.push(self.folder);
            self.folders_ahead.clear();
            self.folder = folder;
        }
    }
    fn back(&mut self) {
        if let Some(folder) = self.folders_behind.pop() {
            self.folders_ahead.push(self.folder);
            self.folder = folder;
            self.folder_focus = None;
        }
    }
    fn forward(&mut self) {
        if let Some(folder) = self.folders_ahead.pop() {
            self.folders_behind.push(self.folder);
            self.folder = folder;
            self.folder_focus = None;
        }
    }
    fn navigation_bar(&mut self, ui: &Ui) {
        let _pad = ui.push_style_var(imgui::StyleVar::FramePadding([5., 4.]));
        if crate::widget_abi::button(ui, "Back", [0.; 2]) {
            self.back();
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Forward", [0.; 2]) {
            self.forward();
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Home", [0.; 2]) {
            self.go_to(TemplateFolder::Root);
        }
        ui.same_line();
        self.display_menu(ui);
    }
    fn display_menu(&mut self, ui: &Ui) {
        if crate::widget_abi::button(ui, "Display", [0.; 2]) {
            ui.open_popup(DISPLAY_MENU);
        }
        let Some(_menu) = ui.popup_menu(DISPLAY_MENU) else {
            return;
        };
        for view in TemplateView::ALL {
            if menu_toggle(ui, view.label(), self.view == view) {
                self.view = view;
            }
        }
        ui.separator();
        if menu_toggle(ui, "Grouped by Type", !self.ungrouped) {
            self.ungrouped = !self.ungrouped;
        }
    }
    fn gallery(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        layout: DetailsLayout,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        self.navigate_gallery(ui, state);
        if self.view == TemplateView::Details {
            self.details_header(ui, layout);
        }
        if self.ungrouped {
            return self.tiles(ui, state, &all_template_kinds(), layout, icons);
        }
        self.grouped_tiles(ui, state, layout, icons);
    }
    fn grouped_tiles(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        layout: DetailsLayout,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        for (group, kinds) in TEMPLATE_GROUPS {
            let open = ui.tree_node_config(group).default_open(true).push();
            crate::accessibility::record_tree_item(ui, group, true);
            if open.is_some() {
                self.tiles(ui, state, kinds, layout, icons);
            }
        }
    }
    fn details_header(&mut self, ui: &Ui, layout: DetailsLayout) {
        let name_w = ui.calc_text_size("Name v")[0];
        if crate::widget_abi::gallery_selectable(ui, self.sort.name_heading(), false, name_w, false)
        {
            self.sort = self.sort.toggle_name();
        }
        ui.same_line_with_pos(layout.size);
        let size_w = ui.calc_text_size("Size v")[0];
        if crate::widget_abi::gallery_selectable(ui, size_heading(self.sort), false, size_w, false)
        {
            self.sort = self.sort.toggle_size();
        }
        ui.same_line_with_pos(layout.type_column);
        ui.plain_text("Type");
        ui.separator();
    }
    fn tiles(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        kinds: &[GuiTemplateKind],
        layout: DetailsLayout,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        let entries = self.catalog(state, kinds);
        let width = self.tile_width(ui, icons, &entries);
        for (index, entry) in entries.into_iter().enumerate() {
            if index > 0 && self.view.is_icon_view() {
                ui.same_line();
            }
            self.tile(ui, state, entry, layout, icons, width);
        }
    }
    fn tile(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        template: TemplateChoice,
        layout: DetailsLayout,
        icons: &crate::icons::GuiRibbonIcons,
        width: f32,
    ) {
        if self.selected.as_ref() == Some(&template) && self.gallery_scroll_target.is_some() {
            ui.set_keyboard_focus_here();
        }
        if self.tile_row(ui, state, &template, layout, icons, width) {
            self.select_clicked_tile(template);
        }
    }
    fn select_clicked_tile(&mut self, template: TemplateChoice) {
        if self.selected.as_ref() != Some(&template) {
            self.selected = Some(template);
            self.sheet_accepted = false;
        }
        self.folder_focus = None;
        self.gallery_keyboard = true;
    }
    fn tile_row(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        template: &TemplateChoice,
        layout: DetailsLayout,
        icons: &crate::icons::GuiRibbonIcons,
        width: f32,
    ) -> bool {
        let _file = match template {
            TemplateChoice::Project(entry) => Some(ui.push_id(entry.path.to_string_lossy())),
            TemplateChoice::BuiltIn(_) => None,
        };
        let chosen = self.draw_tile_control(ui, template, icons, width);
        let secondary = self.finish_tile_row(ui, state, template, layout);
        chosen || secondary
    }
    fn draw_tile_control(
        &self,
        ui: &Ui,
        template: &TemplateChoice,
        icons: &crate::icons::GuiRibbonIcons,
        width: f32,
    ) -> bool {
        let selected = self.selected.as_ref() == Some(template);
        let chosen = if self.view.is_icon_view() {
            self.icon_tile(ui, icons, template, width, selected)
        } else {
            crate::widget_abi::gallery_selectable(ui, &template.title(), selected, 0., true)
        };
        let label = template.accessible_label();
        let role = crate::GuiAccessibleRole::CheckBox;
        let checked = Some(selected || chosen);
        crate::accessibility::record_last_item_checked(ui, role, &label, true, checked);
        chosen
    }
    fn finish_tile_row(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        template: &TemplateChoice,
        layout: DetailsLayout,
    ) -> bool {
        let secondary = ui.is_item_clicked_with_button(imgui::MouseButton::Right);
        self.remember_selected_tile_y(ui, template);
        self.scroll_selected_tile(ui, template);
        self.create_requested |=
            ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
        if self.view == TemplateView::Details {
            ui.same_line_with_pos(layout.size);
            ui.muted_text(size_text(template.bytes(state)));
            ui.same_line_with_pos(layout.type_column);
            ui.muted_text(template.type_label());
        }
        secondary
    }
    fn details(&mut self, ui: &Ui, state: &GuiCommandState) {
        ui.plain_text("Template details");
        if let Some(cause) = &state.template_size_issue {
            ui.plain_text_wrapped(format!("Template sizes unavailable: {cause}"));
        }
        if let Some(cause) = &state.project_template_issue {
            ui.plain_text_wrapped(cause);
        }
        let Some(selected) = self.selected.as_ref() else {
            return ui.plain_text_wrapped("Select a template.");
        };
        draw_selected_template_details(ui, state, selected, &mut self.sheet_accepted);
    }
    fn can_create(&self, state: &GuiCommandState) -> bool {
        let accepted = self.selected.as_ref().is_some_and(|template| {
            template.kind() != GuiTemplateKind::Drawing || self.sheet_accepted
        });
        accepted && !state.transaction_open
    }
    fn buttons(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        ui.separator();
        let keys_are_ours = !crate::widget_abi::nested_popup_open(ui);
        self.draw_create_button(ui, state, keys_are_ours, actions);
        ui.same_line();
        let cancel_btn = crate::widget_abi::button(ui, "Cancel", [0.; 2]);
        crate::accessibility::record_button(ui, "Cancel", true);
        if cancel_btn || (keys_are_ours && ui.is_key_pressed(imgui::Key::Escape)) {
            ui.close_current_popup();
        }
        draw_projects_button(ui, state, actions);
        draw_active_project_label(ui, state);
    }
    fn draw_create_button(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        keys_are_ours: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let can_create = self.can_create(state);
        let disabled = ui.begin_disabled(!can_create);
        let pressed = crate::widget_abi::button(ui, "Create", [0.; 2]);
        crate::accessibility::record_button(ui, "Create", can_create);
        drop(disabled);
        let entered = keys_are_ours && ui.is_key_pressed_no_repeat(imgui::Key::Enter);
        let fire = can_create && (pressed || entered || std::mem::take(&mut self.create_requested));
        if fire && let Some(template) = self.selected.as_ref() {
            actions.push(template.create_action());
            ui.close_current_popup();
        }
    }
}
fn menu_toggle(ui: &Ui, label: &str, selected: bool) -> bool {
    ui.menu_row_config(label).selected(selected).build()
}
fn all_template_kinds() -> Vec<GuiTemplateKind> {
    TEMPLATE_GROUPS
        .iter()
        .flat_map(|(_, k)| k.iter().copied())
        .collect()
}
fn draw_projects_button(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let enabled = !state.transaction_open;
    ui.same_line();
    let disabled = ui.begin_disabled(!enabled);
    let pressed = crate::widget_abi::button(ui, "Projects", [0.; 2]);
    crate::accessibility::record_button(ui, "Projects", enabled);
    drop(disabled);
    if pressed && enabled {
        actions.push(crate::ShellPanelKind::Projects.open_action());
    }
}
fn draw_active_project_label(ui: &Ui, state: &GuiCommandState) {
    let Some(active) = state.projects.iter().find(|project| project.active) else {
        return;
    };
    ui.same_line();
    ui.plain_text(format!("Project File: {}", active.name));
    let role = crate::GuiAccessibleRole::StaticText;
    crate::declarative::accessible_values::record_last_value(
        ui,
        role,
        "Project File",
        &active.name,
        true,
    );
}
const GALLERY_HEIGHT: f32 = 280.;
const FOLDER_COLUMN_WIDTH: f32 = 130.;
const GALLERY_COLUMN_WIDTH: f32 = 400.;
fn gallery_column_width(available: f32) -> f32 {
    ((available - FOLDER_COLUMN_WIDTH).max(0.) * 0.65).min(GALLERY_COLUMN_WIDTH)
}
#[derive(Clone, Copy)]
struct DetailsLayout {
    size: f32,
    type_column: f32,
    width: f32,
}
impl DetailsLayout {
    fn new(widths: [f32; 3], indent: f32, gap: f32) -> Self {
        let size = indent + widths[0] + gap;
        let type_column = size + widths[1] + gap;
        Self {
            size,
            type_column,
            width: type_column + widths[2] + gap,
        }
    }
}
fn draw_selected_template_details(
    ui: &Ui,
    state: &GuiCommandState,
    selected: &TemplateChoice,
    sheet_accepted: &mut bool,
) {
    ui.plain_text_wrapped(selected.title());
    let doc_type = format!("Document type: {}", selected.type_label());
    let role = crate::GuiAccessibleRole::StaticText;
    ui.plain_text(&doc_type);
    crate::accessibility::record_last_item(ui, role, &doc_type, true);
    let units = selected.unit_label();
    ui.plain_text(&units);
    crate::accessibility::record_last_item(ui, role, &units, true);
    template_material::material_detail(ui, state, selected);
    if selected.kind() == GuiTemplateKind::Drawing {
        template_previews::show(ui, selected, sheet_accepted);
    }
}

const DISPLAY_MENU: &str = "##template-display";
#[cfg(test)]
mod tests;
