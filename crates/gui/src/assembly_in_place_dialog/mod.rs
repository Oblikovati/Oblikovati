// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Create In-Place Component dialog for assemblies.
pub(crate) mod properties_dialog;
pub(crate) mod return_menu;
mod subdialogs;
pub(crate) mod types;

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiShellAction, GuiTemplateFolder, GuiTemplateKind, GuiTemplateUnits,
};
use imgui::Ui;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_model::assembly_in_place::{
    BomStructure, InPlaceComponentKind, next_generated_name, validate_component_name,
};
pub use types::{
    GuiAssemblyInPlaceAction, GuiAssemblyInPlaceState, GuiInPlaceEditState,
    GuiOccurrencePropertiesSnapshot,
};

pub(crate) const CREATE_IN_PLACE_TITLE: &str = "Create In-Place Component";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TemplateChoice {
    pub(super) label: String,
    pub(super) display_tile: String,
    pub(super) path: String,
    pub(super) kind: InPlaceComponentKind,
    pub(super) folder: GuiTemplateFolder,
}

pub(crate) struct AssemblyInPlaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) component_name: String,
    pub(super) name_selected: bool,
    saved_file_name: String,
    saved_part_name: String,
    pub(super) templates: Vec<TemplateChoice>,
    pub(super) selected_template: usize,
    pub(super) location: String,
    pub(super) default_bom: BomStructure,
    pub(super) virtual_component: bool,
    pub(super) constrain_sketch_plane: bool,
    pub(super) open_empty_name_modal: bool,
    pub(super) empty_name_modal_open: bool,
    pub(super) open_template_browser: bool,
    pub(super) template_browser_open: bool,
    pub(super) template_browser_category: usize,
    pub(super) template_browser_selected: Option<usize>,
    pub(super) open_save_as: bool,
    pub(super) save_as_open: bool,
    pub(super) save_as_location: String,
    pub(super) save_as_filename: String,
    existing_names: Vec<String>,
}

impl Default for AssemblyInPlaceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            component_name: "Part1".to_owned(),
            name_selected: false,
            saved_file_name: "Part1".to_owned(),
            saved_part_name: "Part1".to_owned(),
            templates: Vec::new(),
            selected_template: 0,
            location: String::new(),
            default_bom: BomStructure::Normal,
            virtual_component: false,
            constrain_sketch_plane: true,
            open_empty_name_modal: false,
            empty_name_modal_open: false,
            open_template_browser: false,
            template_browser_open: false,
            template_browser_category: 0,
            template_browser_selected: None,
            open_save_as: false,
            save_as_open: false,
            save_as_location: String::new(),
            save_as_filename: String::new(),
            existing_names: Vec::new(),
        }
    }
}

impl crate::dockable_window::DockableWindow for AssemblyInPlaceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    AssemblyInPlaceDialog,
    CREATE_IN_PLACE_TITLE
);

impl AssemblyInPlaceDialog {
    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        let Some(doc) = state.document else {
            return;
        };
        if state.document_type != Some(DOCUMENT_ASSEMBLY) {
            return;
        }
        let changed_doc = self.document != Some(doc);
        if changed_doc {
            self.document = Some(doc);
            self.constrain_sketch_plane = true;
        }
        self.refresh_templates(state);
        self.existing_names = state
            .browser
            .as_ref()
            .map(|b| b.occurrences.iter().map(|o| o.name.clone()).collect())
            .unwrap_or_default();
        self.virtual_component = false;
        self.default_bom = BomStructure::Normal;
        self.selected_template = self.default_part_template_index();
        let part_name = self.generate_name(InPlaceComponentKind::Part.name_prefix());
        self.component_name = part_name.clone();
        self.saved_file_name = part_name.clone();
        self.saved_part_name = part_name;
        self.name_selected = true;
        if self.location.is_empty() {
            self.location = default_location(state);
        }
        self.empty_name_modal_open = false;
        self.template_browser_open = false;
        self.save_as_open = false;
        self.dock.set_open(true);
    }

    pub(crate) fn close(&mut self) {
        self.dock.set_open(false);
        self.empty_name_modal_open = false;
        self.template_browser_open = false;
        self.save_as_open = false;
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state
            .assembly_in_place
            .as_ref()
            .is_some_and(|s| s.picking_base_plane)
            && ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            actions.push(GuiShellAction::AssemblyInPlace(
                GuiAssemblyInPlaceAction::CancelBasePlane,
            ));
        }
        if !self.dock.is_open() {
            return;
        }
        if self.document != state.document || state.document_type != Some(DOCUMENT_ASSEMBLY) {
            self.close();
            return;
        }
        let mut open = true;
        let mut close_now = false;
        let size = [560., 310.];
        let origin = [
            area.left + ((area.right - area.left) - size[0]).max(24.) * 0.5,
            area.top + 32.,
        ];
        Self::fit_dockable(ui, CREATE_IN_PLACE_TITLE, origin, size);
        if let Some(_win) = Self::dockable_window(ui, CREATE_IN_PLACE_TITLE, &mut open).begin() {
            crate::accessibility::record_dialog(ui, CREATE_IN_PLACE_TITLE);
            self.draw_body(ui, actions, &mut close_now);
            subdialogs::draw_modals(ui, self);
        }
        if !open || close_now {
            self.close();
        }
    }

    fn draw_body(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>, close_now: &mut bool) {
        ui.text("New Component Name");
        ui.same_line_with_pos(300.);
        ui.text("Template");

        ui.set_next_item_width(270.);
        if self.name_selected {
            ui.set_keyboard_focus_here();
            self.name_selected = false;
        }
        ui.input_text("##in-place-component-name", &mut self.component_name)
            .auto_select_all(true)
            .build();
        let name_label = format!("New Component Name: {}", self.component_name);
        crate::accessibility::record_input(ui, &name_label, true);

        ui.same_line_with_pos(300.);
        let file_en = !self.virtual_component;
        let file_controls_disabled = ui.begin_disabled(!file_en);
        let current_template = self
            .templates
            .get(self.selected_template)
            .map(|t| t.label.as_str())
            .unwrap_or("Standard (mm).opd");
        ui.set_next_item_width(205.);
        if let Some(_combo) = ui.begin_combo("##in-place-template", current_template) {
            let count = self.templates.len();
            for index in 0..count {
                let selected = index == self.selected_template;
                let label = self.templates[index].label.clone();
                let chosen = ui.selectable_config(&label).selected(selected).build();
                crate::accessibility::record_list_item(ui, &label, file_en);
                if chosen && !selected {
                    self.apply_template_selection(index);
                }
            }
        } else {
            crate::accessibility::record_list_item(ui, current_template, file_en);
        }
        crate::accessibility::record_list_item(ui, "Template", file_en);
        ui.same_line();
        let browse_tpl = ui.button("...##in-place-template-browse");
        crate::accessibility::record_button(ui, "Browse Template", file_en);
        if browse_tpl {
            self.template_browser_category = 0;
            self.template_browser_selected = None;
            self.open_template_browser = true;
            self.template_browser_open = true;
        }

        ui.spacing();
        ui.text("New File Location");
        ui.set_next_item_width(495.);
        ui.input_text("##in-place-file-location", &mut self.location)
            .build();
        crate::accessibility::record_input(ui, "New File Location", file_en);
        ui.same_line();
        let browse_loc = ui.button("...##in-place-location-browse");
        crate::accessibility::record_button(ui, "Browse Location", file_en);
        if browse_loc {
            self.save_as_location = self.location.clone();
            self.save_as_filename = self.component_name.clone();
            self.open_save_as = true;
            self.save_as_open = true;
        }
        drop(file_controls_disabled);

        ui.spacing();
        ui.text("Default BOM Structure");
        ui.set_next_item_width(210.);
        let bom_label = self.default_bom.label();
        if let Some(_combo) = ui.begin_combo("##in-place-bom-structure", bom_label) {
            for choice in BomStructure::ALL {
                let selected = choice == self.default_bom;
                let chosen = ui
                    .selectable_config(choice.label())
                    .selected(selected)
                    .build();
                crate::accessibility::record_list_item(ui, choice.label(), true);
                if chosen {
                    self.default_bom = choice;
                }
            }
        } else {
            crate::accessibility::record_list_item(ui, bom_label, true);
        }
        crate::accessibility::record_list_item(ui, "Default BOM Structure", true);
        ui.same_line_with_pos(240.);
        let mut virt = self.virtual_component;
        if crate::accessibility::checkbox(ui, "Virtual Component", &mut virt, true) {
            self.toggle_virtual_mode(virt);
        }

        ui.spacing();
        let plane_en =
            !self.virtual_component && self.selected_template_kind().supports_plane_constraint();
        let _plane_guard = ui.begin_disabled(!plane_en);
        let _ = crate::accessibility::checkbox(
            ui,
            "Constrain sketch plane to selected face or plane",
            &mut self.constrain_sketch_plane,
            plane_en,
        );
        drop(_plane_guard);

        ui.separator();
        let _ = ui.button_with_size("Help", [64., 0.]);
        crate::accessibility::record_button(ui, "Help", true);
        ui.same_line_with_pos(365.);
        let ok = ui.button_with_size("OK", [84., 0.]);
        crate::accessibility::record_button(ui, "OK", true);
        if ok && self.try_confirm(actions) {
            *close_now = true;
        }
        ui.same_line();
        let cancel = ui.button_with_size("Cancel", [84., 0.]);
        crate::accessibility::record_button(ui, "Cancel", true);
        if cancel {
            *close_now = true;
        }
    }

    fn toggle_virtual_mode(&mut self, enable_virtual: bool) {
        self.virtual_component = enable_virtual;
        if enable_virtual {
            self.saved_file_name = self.component_name.clone();
            self.component_name = self.generate_name("Component");
            self.name_selected = true;
        } else {
            self.component_name = if self.saved_file_name.is_empty() {
                self.generate_name(self.selected_template_kind().name_prefix())
            } else {
                self.saved_file_name.clone()
            };
            self.name_selected = true;
        }
    }

    pub(super) fn apply_template_selection(&mut self, index: usize) {
        let prev_kind = self.selected_template_kind();
        let Some(next) = self.templates.get(index) else {
            return;
        };
        let next_kind = next.kind;
        self.selected_template = index;
        if self.virtual_component || prev_kind == next_kind {
            return;
        }
        if prev_kind != InPlaceComponentKind::Assembly
            && next_kind == InPlaceComponentKind::Assembly
        {
            self.saved_part_name = self.component_name.clone();
            self.component_name = self.generate_name("Assembly");
            self.saved_file_name = self.component_name.clone();
            self.default_bom = BomStructure::Normal;
            self.name_selected = true;
        } else if prev_kind == InPlaceComponentKind::Assembly
            && next_kind != InPlaceComponentKind::Assembly
        {
            self.component_name = if self.saved_part_name.is_empty() {
                self.generate_name("Part")
            } else {
                self.saved_part_name.clone()
            };
            self.saved_file_name = self.component_name.clone();
            self.name_selected = true;
        }
    }

    fn try_confirm(&mut self, actions: &mut Vec<GuiShellAction>) -> bool {
        let Ok(clean_name) = validate_component_name(&self.component_name) else {
            self.open_empty_name_modal = true;
            self.empty_name_modal_open = true;
            return false;
        };
        let clean = clean_name.to_owned();
        if self.virtual_component {
            actions.push(GuiShellAction::AssemblyInPlace(
                GuiAssemblyInPlaceAction::CreateVirtual {
                    name: clean,
                    default_bom: self.default_bom.label().to_owned(),
                },
            ));
            return true;
        }
        let template_path = self
            .templates
            .get(self.selected_template)
            .map(|t| t.path.clone())
            .unwrap_or_default();
        let template_kind = self.selected_template_kind();
        let constrain = template_kind.supports_plane_constraint() && self.constrain_sketch_plane;
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::StartFileBacked {
                name: clean,
                template_path,
                template_kind,
                location: self.location.clone(),
                default_bom: self.default_bom.label().to_owned(),
                constrain_to_plane: constrain,
            },
        ));
        true
    }

    pub(super) fn selected_template_kind(&self) -> InPlaceComponentKind {
        self.templates
            .get(self.selected_template)
            .map(|t| t.kind)
            .unwrap_or(InPlaceComponentKind::Part)
    }

    fn generate_name(&self, prefix: &str) -> String {
        let refs: Vec<&str> = self.existing_names.iter().map(String::as_str).collect();
        next_generated_name(prefix, &refs)
    }

    fn default_part_template_index(&self) -> usize {
        self.templates
            .iter()
            .position(|t| {
                t.kind == InPlaceComponentKind::Part
                    && t.folder == GuiTemplateFolder::Units(GuiTemplateUnits::Metric)
                    && t.display_tile.contains("Standard (mm)")
            })
            .or_else(|| {
                self.templates
                    .iter()
                    .position(|t| t.kind == InPlaceComponentKind::Part)
            })
            .unwrap_or(0)
    }

    fn refresh_templates(&mut self, state: &GuiCommandState) {
        let mut choices = Vec::new();
        for tpl in state.project_templates.iter() {
            let kind = match tpl.kind {
                GuiTemplateKind::Part => InPlaceComponentKind::Part,
                GuiTemplateKind::SheetMetal => InPlaceComponentKind::SheetMetal,
                GuiTemplateKind::Assembly => InPlaceComponentKind::Assembly,
                _ => continue,
            };
            let prefix = match tpl.folder {
                GuiTemplateFolder::Root => "",
                GuiTemplateFolder::Units(GuiTemplateUnits::Metric) => "Metric/",
                GuiTemplateFolder::Units(GuiTemplateUnits::Inch) => "English/",
            };
            let ext = kind.extension();
            choices.push(TemplateChoice {
                label: format!("{prefix}{}.{ext}", tpl.title),
                display_tile: tpl.title.clone(),
                path: tpl.path.to_string_lossy().into_owned(),
                kind,
                folder: tpl.folder,
            });
        }
        if choices.is_empty() {
            let part_tpl = subdialogs::fallback_template_path("Standard.opd");
            let sm_tpl = subdialogs::fallback_sheet_metal_template_path(&part_tpl);
            let asm_tpl = subdialogs::fallback_template_path("Standard.oad");
            choices.push(TemplateChoice {
                label: "Metric/Standard (mm).opd".to_owned(),
                display_tile: "Standard (mm)".to_owned(),
                path: part_tpl,
                kind: InPlaceComponentKind::Part,
                folder: GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
            });
            choices.push(TemplateChoice {
                label: "Metric/Sheet Metal (mm).opd".to_owned(),
                display_tile: "Sheet Metal (mm)".to_owned(),
                path: sm_tpl,
                kind: InPlaceComponentKind::SheetMetal,
                folder: GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
            });
            choices.push(TemplateChoice {
                label: "Metric/Standard Assembly.oad".to_owned(),
                display_tile: "Standard Assembly".to_owned(),
                path: asm_tpl,
                kind: InPlaceComponentKind::Assembly,
                folder: GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
            });
        }
        self.templates = choices;
    }
}

fn default_location(state: &GuiCommandState) -> String {
    state
        .browser
        .as_ref()
        .and_then(|b| b.path.as_deref())
        .and_then(|p| std::path::Path::new(p).parent())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Forward an Assembly Origin plane click when Create In-Place Component awaits a base plane.
pub(crate) fn forward_origin_pick(
    state: &GuiCommandState,
    is_plane: bool,
    label: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    if state
        .assembly_in_place
        .as_ref()
        .is_some_and(|s| s.picking_base_plane)
        && is_plane
    {
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::PickBasePlane {
                plane_label: label.to_owned(),
            },
        ));
    }
}
