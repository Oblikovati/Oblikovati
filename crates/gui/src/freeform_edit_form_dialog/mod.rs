// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Edit Form dialog for the Part Freeform environment (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformEditFormAction, GuiFreeformEditFormFilter, GuiFreeformEditFormSoftFalloff,
    GuiFreeformEditFormSoftType, GuiFreeformEditFormSpace, GuiFreeformEditFormState,
    GuiFreeformEditFormTransformMode,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum EditFormDisplay {
    #[default]
    Smooth,
    Box,
}

impl EditFormDisplay {
    pub(super) const ALL: [Self; 2] = [Self::Smooth, Self::Box];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Box => "Box",
        }
    }
}

pub(crate) struct FreeformEditFormDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) selected_entities: usize,
    pub(super) filter: GuiFreeformEditFormFilter,
    pub(super) transform_mode: GuiFreeformEditFormTransformMode,
    pub(super) space: GuiFreeformEditFormSpace,
    pub(super) select_loop: bool,
    pub(super) display: EditFormDisplay,
    pub(super) soft_modification: bool,
    pub(super) soft_type: GuiFreeformEditFormSoftType,
    pub(super) soft_falloff: GuiFreeformEditFormSoftFalloff,
    pub(super) soft_radius_text: String,
    pub(super) soft_length_count: u32,
    pub(super) soft_width_count: u32,
    pub(super) soft_grow_count: u32,
    pub(super) soft_gradient: f32,
    pub(super) locate_active: bool,
    pub(super) extrude_enabled: bool,
    presets_shown: bool,
}

impl Default for FreeformEditFormDialog {
    fn default() -> Self {
        Self {
            dock: crate::dockable_lifecycle::DockableState::default(),
            document: None,
            selected_entities: 0,
            filter: GuiFreeformEditFormFilter::All,
            transform_mode: GuiFreeformEditFormTransformMode::All,
            space: GuiFreeformEditFormSpace::World,
            select_loop: false,
            display: EditFormDisplay::Smooth,
            soft_modification: false,
            soft_type: GuiFreeformEditFormSoftType::Circular,
            soft_falloff: GuiFreeformEditFormSoftFalloff::Smooth,
            soft_radius_text: "10,000 mm".to_string(),
            soft_length_count: 1,
            soft_width_count: 1,
            soft_grow_count: 1,
            soft_gradient: 0.5,
            locate_active: false,
            extrude_enabled: false,
            presets_shown: false,
        }
    }
}

impl DockableWindow for FreeformEditFormDialog {}

impl FreeformEditFormDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Edit Form", &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.filter.prompt())
    }

    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        if self.document.is_none() {
            return;
        }
        if let Some(ef) = state.freeform_edit_form.as_ref().filter(|ef| ef.active) {
            self.selected_entities = ef.selected_entity_count;
            self.filter = ef.filter;
            self.transform_mode = ef.transform_mode;
            self.space = ef.space;
        }
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.selected_entities = 0;
        self.filter = GuiFreeformEditFormFilter::All;
        self.transform_mode = GuiFreeformEditFormTransformMode::All;
        self.space = GuiFreeformEditFormSpace::World;
        self.select_loop = false;
        self.display = EditFormDisplay::Smooth;
        self.soft_modification = false;
        self.soft_type = GuiFreeformEditFormSoftType::Circular;
        self.soft_falloff = GuiFreeformEditFormSoftFalloff::Smooth;
        self.soft_radius_text = "10,000 mm".to_string();
        self.soft_length_count = 1;
        self.soft_width_count = 1;
        self.soft_grow_count = 1;
        self.soft_gradient = 0.5;
        self.locate_active = false;
        self.extrude_enabled = false;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::OpenEditForm));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::CloseEditForm));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if state.document != self.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let target_height: f32 = if self.soft_modification { 520.0 } else { 370.0 };
        let height = target_height
            .min((area.bottom - area.top) - 12.0)
            .max(240.0);
        widget_abi::fit_viewport_properties(ui, "Edit Form", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut keep_open = true;
        let mut ok_clicked = false;
        let mut cancel_clicked = false;
        Self::dockable_window(ui, "Edit Form", &mut keep_open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Edit Form",
                "##freeform-edit-form-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_body(ui, actions);
            ui.separator();
            let (ok, cancel) = self.draw_footer(ui);
            ok_clicked = ok;
            cancel_clicked = cancel;
        });
        if ok_clicked {
            widget_abi::release_keyboard_focus(ui);
            self.document = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::EditForm(
                GuiFreeformEditFormAction::Commit,
            )));
        } else if cancel_clicked || !keep_open {
            widget_abi::release_keyboard_focus(ui);
            self.close(actions);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            certified_part_feature_available: true,
            authoring: GuiAuthoringContext::Freeform,
            ..GuiCommandState::default()
        }
    }

    #[test]
    fn select_through_and_edit_form_require_freeform_authoring_context() {
        let mut state = GuiCommandState {
            document: Some(1),
            certified_part_feature_available: true,
            authoring: GuiAuthoringContext::Part,
            ..GuiCommandState::default()
        };
        assert!(!GuiFreeformAction::ToggleSelectThrough.enabled(&state));
        assert!(!GuiFreeformAction::OpenEditForm.enabled(&state));
        assert!(GuiFreeformAction::CloseEditForm.enabled(&state));

        state.authoring = GuiAuthoringContext::Freeform;
        assert!(GuiFreeformAction::ToggleSelectThrough.enabled(&state));
        assert!(GuiFreeformAction::OpenEditForm.enabled(&state));
        assert!(GuiFreeformAction::CloseEditForm.enabled(&state));
    }

    #[test]
    fn edit_form_defaults_and_filter_prompts_match_spec() {
        let mut dialog = FreeformEditFormDialog::default();
        let state = freeform_state();
        let mut actions = Vec::new();

        dialog.open(&state, &mut actions);
        assert_eq!(dialog.filter, GuiFreeformEditFormFilter::All);
        assert_eq!(dialog.transform_mode, GuiFreeformEditFormTransformMode::All);
        assert_eq!(dialog.space, GuiFreeformEditFormSpace::World);
        assert_eq!(dialog.status_prompt(), Some("Select All"));

        dialog.filter = GuiFreeformEditFormFilter::Face;
        assert_eq!(dialog.status_prompt(), Some("Select Face"));
        dialog.filter = GuiFreeformEditFormFilter::Point;
        assert_eq!(dialog.status_prompt(), Some("Select Point"));
        dialog.filter = GuiFreeformEditFormFilter::Edge;
        assert_eq!(dialog.status_prompt(), Some("Select Edge"));

        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(), None);
    }

    #[test]
    fn edit_form_commit_action_requires_selected_entity() {
        let mut state = freeform_state();
        let commit = GuiFreeformAction::EditForm(GuiFreeformEditFormAction::Commit);
        assert!(!commit.enabled(&state));

        state.freeform_edit_form = Some(GuiFreeformEditFormState {
            active: true,
            selected_entity_count: 1,
            manipulator_visible: true,
            ..Default::default()
        });
        assert!(commit.enabled(&state));
    }
}
