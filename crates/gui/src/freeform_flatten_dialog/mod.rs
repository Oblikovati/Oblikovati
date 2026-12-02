// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Flatten (#3918).
pub mod types;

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

impl crate::dockable_window::DockableWindow for FreeformFlattenDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformFlattenDialog,
    "Flatten"
);

impl FreeformFlattenDialog {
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

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        ctx: crate::feature_properties::PanelCtx<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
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
        let can_commit = GuiFreeformFlattenAction::Commit.enabled(state);
        crate::feature_properties::freeform::run_simple_freeform_panel::<Self>(
            ui,
            state,
            ctx,
            "Flatten",
            "##freeform-flatten-adv",
            (276.0, 256.0, 210.0),
            &mut self.dock,
            &mut self.document,
            &mut self.presets_shown,
            actions,
            GuiShellAction::FreeformFlatten(GuiFreeformFlattenAction::Commit),
            GuiShellAction::FreeformFlatten(GuiFreeformFlattenAction::Clear),
            |ui, actions| {
                draw_vertices_selector(ui, vertex_count, pick_target, actions);
                draw_mode_section(ui, mode, actions);
                if mode == GuiFreeformFlattenMode::ParallelPlane {
                    draw_plane_selector(ui, plane_label, pick_target, actions);
                }
                ui.separator();
                ui.text_wrapped(status);
                can_commit
            },
        );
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

use crate::feature_properties::freeform::toggle_button;

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformFlattenDialog,
    GuiShellAction::FreeformFlatten(GuiFreeformFlattenAction::Clear,)
);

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
