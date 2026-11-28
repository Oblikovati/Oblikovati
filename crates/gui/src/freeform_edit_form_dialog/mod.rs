// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Edit Form dialog for the Part Freeform environment (#3918).
mod controls;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum EditFormFilter {
    #[default]
    All,
    Point,
    Edge,
    Face,
}

impl EditFormFilter {
    pub(super) const ALL: [Self; 4] = [Self::All, Self::Point, Self::Edge, Self::Face];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Point => "Point",
            Self::Edge => "Edge",
            Self::Face => "Face",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum EditFormTransformMode {
    #[default]
    All,
    Translation,
    Rotation,
    Scale,
}

impl EditFormTransformMode {
    pub(super) const ALL: [Self; 4] = [Self::All, Self::Translation, Self::Rotation, Self::Scale];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Translation => "Translation",
            Self::Rotation => "Rotation",
            Self::Scale => "Scale",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum EditFormSpace {
    #[default]
    World,
    View,
    Local,
}

impl EditFormSpace {
    pub(super) const ALL: [Self; 3] = [Self::World, Self::View, Self::Local];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::World => "World",
            Self::View => "View",
            Self::Local => "Local",
        }
    }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SoftModType {
    #[default]
    Circular,
    Rectangle,
    Grow,
}

impl SoftModType {
    pub(super) const ALL: [Self; 3] = [Self::Circular, Self::Rectangle, Self::Grow];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Circular => "Circular",
            Self::Rectangle => "Rectangle",
            Self::Grow => "Grow",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SoftModFalloff {
    #[default]
    Smooth,
    Linear,
    Sphere,
}

impl SoftModFalloff {
    pub(super) const ALL: [Self; 3] = [Self::Smooth, Self::Linear, Self::Sphere];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Linear => "Linear",
            Self::Sphere => "Sphere",
        }
    }
}

#[derive(Default)]
pub(crate) struct FreeformEditFormDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) selected_entities: usize,
    pub(super) filter: EditFormFilter,
    pub(super) transform_mode: EditFormTransformMode,
    pub(super) space: EditFormSpace,
    pub(super) select_loop: bool,
    pub(super) display: EditFormDisplay,
    pub(super) soft_modification: bool,
    pub(super) soft_type: SoftModType,
    pub(super) soft_falloff: SoftModFalloff,
    pub(super) locate_active: bool,
    pub(super) extrude_enabled: bool,
    presets_shown: bool,
}

impl DockableWindow for FreeformEditFormDialog {}

impl FreeformEditFormDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Edit Form", &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.selected_entities = 0;
        self.filter = EditFormFilter::All;
        self.transform_mode = EditFormTransformMode::All;
        self.space = EditFormSpace::World;
        self.select_loop = false;
        self.display = EditFormDisplay::Smooth;
        self.soft_modification = false;
        self.soft_type = SoftModType::Circular;
        self.soft_falloff = SoftModFalloff::Smooth;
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
        let height = 430.0_f32.min((area.bottom - area.top) - 12.0).max(240.0);
        widget_abi::fit_viewport_properties(ui, "Edit Form", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut keep_open = true;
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
            self.draw_body(ui);
            ui.separator();
            cancel_clicked = self.draw_footer(ui);
        });
        if cancel_clicked || !keep_open {
            widget_abi::release_keyboard_focus(ui);
            self.close(actions);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction};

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
}
