// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Flatten (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformFlattenAction, GuiFreeformFlattenMode, GuiFreeformFlattenPickTarget,
    GuiFreeformFlattenState, MIN_FLATTEN_VERTICES,
};

#[derive(Default)]
pub(crate) struct FreeformFlattenDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    presets_shown: bool,
}

impl DockableWindow for FreeformFlattenDialog {}

impl FreeformFlattenDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Flatten", &self.dock)
    }

    pub(crate) fn status_prompt(&self, state: &GuiCommandState) -> Option<&'static str> {
        self.document?;
        if let Some(flatten) = state.freeform_flatten.as_ref().filter(|f| f.active) {
            Some(flatten.status_prompt())
        } else {
            Some("Select at least four vertices to flatten")
        }
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformFlatten(
            GuiFreeformFlattenAction::Open,
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::FreeformFlatten(
                GuiFreeformFlattenAction::Clear,
            ));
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
        if self.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let flatten = state.freeform_flatten.as_ref().filter(|f| f.active);
        let mode = flatten.map_or(GuiFreeformFlattenMode::AutoFit, |f| f.mode);
        let pick_target = flatten.map_or(GuiFreeformFlattenPickTarget::Vertices, |f| f.pick_target);
        let vertex_count = flatten.map_or(0, |f| f.selected_vertices.len());
        let plane_label = flatten
            .and_then(|f| f.plane.as_ref().map(|(_, label)| label.as_str()))
            .unwrap_or("Select Plane");
        let status = flatten.map_or("Select at least four vertices to flatten", |f| {
            f.status_prompt()
        });

        let height = 256.0_f32.min((area.bottom - area.top) - 12.0).max(210.0);
        widget_abi::fit_viewport_properties(ui, "Flatten", area, [276.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut committed = false;
        let mut cancelled = false;
        Self::dockable_window(ui, "Flatten", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Flatten",
                "##freeform-flatten-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            draw_vertices_selector(ui, vertex_count, pick_target, actions);
            draw_mode_section(ui, mode, actions);
            if mode == GuiFreeformFlattenMode::ParallelPlane {
                draw_plane_selector(ui, plane_label, pick_target, actions);
            }
            ui.separator();
            ui.text_wrapped(status);
            draw_footer(ui, state, &mut committed, &mut cancelled);
        });
        if committed {
            self.document = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::FreeformFlatten(
                GuiFreeformFlattenAction::Commit,
            ));
        } else if cancelled || !open {
            self.close(actions);
        }
    }
}

fn draw_vertices_selector(
    ui: &Ui,
    count: usize,
    pick_target: GuiFreeformFlattenPickTarget,
    actions: &mut Vec<GuiShellAction>,
) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let label = format!("Vertices ({count} selected)##ff-flatten-verts");
    if toggle_button(
        ui,
        &label,
        pick_target == GuiFreeformFlattenPickTarget::Vertices,
        [avail, 22.0],
    ) {
        actions.push(GuiShellAction::FreeformFlatten(
            GuiFreeformFlattenAction::SetPickTarget(GuiFreeformFlattenPickTarget::Vertices),
        ));
    }
}

fn draw_mode_section(ui: &Ui, mode: GuiFreeformFlattenMode, actions: &mut Vec<GuiShellAction>) {
    ui.text("Direction");
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
    if toggle_button(
        ui,
        "Auto Fit##ff-flatten-auto-fit",
        mode == GuiFreeformFlattenMode::AutoFit,
        [btn_w, 22.0],
    ) {
        actions.push(GuiShellAction::FreeformFlatten(
            GuiFreeformFlattenAction::SetMode(GuiFreeformFlattenMode::AutoFit),
        ));
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if toggle_button(
        ui,
        "Parallel Plane##ff-flatten-parallel-plane",
        mode == GuiFreeformFlattenMode::ParallelPlane,
        [btn_w, 22.0],
    ) {
        actions.push(GuiShellAction::FreeformFlatten(
            GuiFreeformFlattenAction::SetMode(GuiFreeformFlattenMode::ParallelPlane),
        ));
    }
}

fn draw_plane_selector(
    ui: &Ui,
    plane_label: &str,
    pick_target: GuiFreeformFlattenPickTarget,
    actions: &mut Vec<GuiShellAction>,
) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let label = format!("Plane: {plane_label}##ff-flatten-plane");
    if toggle_button(
        ui,
        &label,
        pick_target == GuiFreeformFlattenPickTarget::Plane,
        [avail, 22.0],
    ) {
        actions.push(GuiShellAction::FreeformFlatten(
            GuiFreeformFlattenAction::SetPickTarget(GuiFreeformFlattenPickTarget::Plane),
        ));
    }
}

fn draw_footer(ui: &Ui, state: &GuiCommandState, committed: &mut bool, cancelled: &mut bool) {
    ui.separator();
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let can_commit = GuiFreeformFlattenAction::Commit.enabled(state);
    {
        let _disabled = ui.begin_disabled(!can_commit);
        if widget_abi::button(ui, "OK", [btn_w, 24.0]) && can_commit {
            *committed = true;
        }
    }
    ui.same_line_with_spacing(0.0, 6.0);
    if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
        *cancelled = true;
    }
}

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = if selected {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_emits_open_and_close_emits_clear() {
        let state = GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        };
        let mut dialog = FreeformFlattenDialog::default();
        assert_eq!(dialog.status_prompt(&state), None);

        let mut actions = Vec::new();
        dialog.open(&state, &mut actions);
        assert_eq!(
            actions,
            vec![GuiShellAction::FreeformFlatten(
                GuiFreeformFlattenAction::Open
            )]
        );
        assert_eq!(
            dialog.status_prompt(&state),
            Some("Select at least four vertices to flatten")
        );

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(&state), None);
        assert_eq!(
            actions,
            vec![GuiShellAction::FreeformFlatten(
                GuiFreeformFlattenAction::Clear
            )]
        );
    }
}
