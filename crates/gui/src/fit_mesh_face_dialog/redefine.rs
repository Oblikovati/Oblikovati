// SPDX-License-Identifier: GPL-2.0-only
//! Secondary Properties panel for Redefine on a fitted Surface feature (#3918).
use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Transient draft state for the Redefine Properties panel opened from a Surface context menu.
pub(super) struct RedefineSurfacePanel {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    feature: Option<FeatureId>,
    selected_bodies: Vec<String>,
    delete_original: bool,
    presets_shown: bool,
}

impl Default for RedefineSurfacePanel {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            feature: None,
            selected_bodies: Vec::new(),
            delete_original: true,
            presets_shown: false,
        }
    }
}

impl DockableWindow for RedefineSurfacePanel {}

impl RedefineSurfacePanel {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Redefine", &self.dock)
    }

    pub(super) fn open(&mut self, state: &GuiCommandState, feature: FeatureId) {
        self.document = state.document;
        self.feature = Some(feature);
        self.selected_bodies.clear();
        self.delete_original = true;
        self.dock.set_open(self.document.is_some());
    }

    pub(super) fn close(&mut self) {
        self.document = None;
        self.feature = None;
        self.selected_bodies.clear();
        self.dock.set_open(false);
    }

    pub(super) fn synchronize(&mut self, state: &GuiCommandState) {
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close();
        }
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        icons: &GuiRibbonIcons,
    ) {
        self.synchronize(state);
        if self.document.is_none() {
            return;
        }
        let height = 240.0_f32.min((area.bottom - area.top) - 24.0).max(180.0);
        widget_abi::fit_viewport_properties(ui, "Redefine", area, [280.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Redefine", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let _ = draw_properties_header(
                ui,
                icons,
                "Redefine",
                "##redefine-surface-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            crate::theme::property_label(ui, "Bodies");
            let caption = match self.selected_bodies.len() {
                0 => "Select Bodies##redefine-bodies-pill".to_string(),
                1 => "1 Body##redefine-bodies-pill".to_string(),
                n => format!("{n} Bodies##redefine-bodies-pill"),
            };
            let bg = widget_abi::push_style_color(
                ui,
                imgui::StyleColor::Button,
                [0.24, 0.44, 0.78, 1.0],
            );
            let _ =
                widget_abi::button(ui, &caption, [ui.content_region_avail()[0].max(80.0), 22.0]);
            drop(bg);
            ui.spacing();
            ui.checkbox("Delete Original", &mut self.delete_original);
            ui.separator();
            let can_accept = !self.selected_bodies.is_empty();
            if crate::theme::property_accept(ui, can_accept) && can_accept {
                self.close();
            }
            ui.same_line_with_spacing(0.0, 6.0);
            if crate::theme::property_cancel(ui) || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
            {
                self.close();
            }
        });
        if !open {
            self.close();
        }
    }
}
