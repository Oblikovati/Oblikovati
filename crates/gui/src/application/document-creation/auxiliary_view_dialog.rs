// SPDX-License-Identifier: GPL-2.0-only
//! Interactive dockable Auxiliary View workflow: parent pick -> linear edge pick -> location placement.
use super::base_view_dialog::{SCALE_PRESETS, STYLES};
use crate::declarative::view_models::drawing::format_scale;
use crate::dockable_window::DockableWindow;
use crate::{GuiAuxiliaryViewRequest, GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum AuxiliaryStage {
    #[default]
    Inactive,
    SelectParent,
    SelectEdge {
        parent_view: String,
    },
    PlaceLocation {
        parent_view: String,
        edge_start: [f64; 2],
        edge_end: [f64; 2],
        edge_dir: [f64; 2],
        edge_midpoint: [f64; 2],
        center: [f64; 2],
    },
}

#[derive(Default)]
pub(super) struct AuxiliaryViewDialog {
    drawing: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
    stage: AuxiliaryStage,
    view_name: String,
    parent_scale: f64,
    scale: f64,
    scale_text: String,
    scale_from_base: bool,
    style_from_base: bool,
    style: usize,
    show_label: bool,
    previewed: bool,
    preview_dirty: bool,
}

impl DockableWindow for AuxiliaryViewDialog {}

impl AuxiliaryViewDialog {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Auxiliary View", &self.dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        self.stage != AuxiliaryStage::Inactive
    }

    pub(super) fn stage(&self) -> &AuxiliaryStage {
        &self.stage
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.preview_dirty
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            AuxiliaryStage::Inactive => None,
            AuxiliaryStage::SelectParent => Some("Select a parent view"),
            AuxiliaryStage::SelectEdge { .. } => {
                Some("Select a linear model edge for view orientation")
            }
            AuxiliaryStage::PlaceLocation { .. } => Some("Select the view location"),
        }
    }

    pub(super) fn request(&mut self, state: &GuiCommandState) {
        self.drawing = state.document;
        self.stage = AuxiliaryStage::SelectParent;
        self.dock_state.set_open(false);
        self.preview_dirty = false;
    }

    pub(super) fn select_parent(&mut self, state: &GuiCommandState, parent_view: String) {
        let parent_scale = state
            .document
            .and_then(|id| state.drawing_documents.get(&id))
            .and_then(|drawing| {
                drawing.sheets()[drawing.active_sheet()]
                    .views
                    .iter()
                    .find(|v| v.name == parent_view)
                    .map(|v| v.scale)
            })
            .unwrap_or(1.0);
        self.drawing = state.document;
        self.view_name = next_auxiliary_name(state);
        self.parent_scale = parent_scale;
        self.scale = parent_scale;
        self.scale_text = format_scale(parent_scale);
        self.scale_from_base = true;
        self.style_from_base = true;
        self.style = 0;
        self.show_label = true;
        self.stage = AuxiliaryStage::SelectEdge { parent_view };
        self.dock_state.set_open(true);
        self.preview_dirty = false;
    }

    pub(super) fn select_edge(
        &mut self,
        state: &GuiCommandState,
        edge_start: [f64; 2],
        edge_end: [f64; 2],
    ) {
        let AuxiliaryStage::SelectEdge { parent_view } = &self.stage else {
            return;
        };
        let dx = edge_end[0] - edge_start[0];
        let dy = edge_end[1] - edge_start[1];
        let len = dx.hypot(dy);
        if !len.is_finite() || len <= 1e-6 {
            return;
        }
        let edge_dir = [dx / len, dy / len];
        let edge_midpoint = [
            0.5 * (edge_start[0] + edge_end[0]),
            0.5 * (edge_start[1] + edge_end[1]),
        ];
        let normal = [-edge_dir[1], edge_dir[0]];
        let dims = state
            .document
            .and_then(|id| state.drawing_documents.get(&id))
            .and_then(|d| d.sheets()[d.active_sheet()].dimensions_mm().ok())
            .unwrap_or([420., 297.]);
        let candidate = [
            (edge_midpoint[0] + normal[0] * 70.).clamp(30., dims[0] - 30.),
            (edge_midpoint[1] + normal[1] * 70.).clamp(30., dims[1] - 30.),
        ];
        self.stage = AuxiliaryStage::PlaceLocation {
            parent_view: parent_view.clone(),
            edge_start,
            edge_end,
            edge_dir,
            edge_midpoint,
            center: candidate,
        };
        self.preview_dirty = true;
    }

    pub(super) fn update_hover_location(&mut self, sheet_mm: [f64; 2]) {
        let AuxiliaryStage::PlaceLocation {
            edge_dir,
            edge_midpoint,
            center,
            ..
        } = &mut self.stage
        else {
            return;
        };
        let projected = aligned_center(*edge_midpoint, *edge_dir, sheet_mm);
        if (projected[0] - center[0]).hypot(projected[1] - center[1]) > 1.0 {
            *center = projected;
            self.preview_dirty = true;
        }
    }

    pub(super) fn place_at(
        &mut self,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let AuxiliaryStage::PlaceLocation {
            edge_dir,
            edge_midpoint,
            center,
            ..
        } = &mut self.stage
        else {
            return;
        };
        *center = aligned_center(*edge_midpoint, *edge_dir, sheet_mm);
        if let Some(req) = self.build_request()
            && GuiShellAction::CreateDrawingAuxiliaryView(Box::new(req.clone())).dispatchable(state)
        {
            actions.push(GuiShellAction::CreateDrawingAuxiliaryView(Box::new(req)));
            self.reset_closed();
        }
    }

    pub(super) fn cancel(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.previewed {
            actions.push(GuiShellAction::PreviewDrawingAuxiliaryView(None));
            self.previewed = false;
        }
        self.reset_closed();
    }

    fn reset_closed(&mut self) {
        self.drawing = None;
        self.stage = AuxiliaryStage::Inactive;
        self.dock_state.set_open(false);
        self.previewed = false;
        self.preview_dirty = false;
    }

    pub(super) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.is_active() {
            return;
        }
        if self.drawing != state.document
            || state.document_type != Some(oblikovati_api::types::DOCUMENT_DRAWING)
        {
            self.cancel(actions);
        }
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state, actions);
        if !self.is_active() {
            return;
        }
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            self.cancel(actions);
            return;
        }
        if matches!(self.stage, AuxiliaryStage::SelectParent) {
            return;
        }
        crate::widget_abi::fit_dialog(ui, "Auxiliary View", [20., 180.], [360., 290.]);
        let mut open = true;
        let mut edited = false;
        let mut cancelled = false;
        Self::dockable_window(ui, "Auxiliary View", &mut open).build(|| {
            crate::accessibility::record_dialog(ui, "Auxiliary View");
            if let Some(prompt) = self.status_prompt() {
                ui.text_disabled(prompt);
                ui.separator();
            }
            ui.input_text("View Identifier", &mut self.view_name)
                .build();
            crate::accessibility::record_input(ui, "View Identifier", true);
            if crate::accessibility::checkbox(
                ui,
                "Scale from Base",
                &mut self.scale_from_base,
                true,
            ) {
                if self.scale_from_base {
                    self.scale = self.parent_scale;
                    self.scale_text = format_scale(self.parent_scale);
                }
                edited = true;
            }
            let scale_enabled = !self.scale_from_base;
            let scale_disabled = ui.begin_disabled(!scale_enabled);
            ui.set_next_item_width(140.);
            if let Some(_combo) = ui.begin_combo("Scale", &self.scale_text) {
                for (label, value) in SCALE_PRESETS {
                    let picked = ui
                        .selectable_config(label)
                        .selected((self.scale - value).abs() < 1e-6)
                        .build();
                    crate::accessibility::record_list_item(ui, label, true);
                    if picked {
                        self.scale = value;
                        self.scale_text = label.into();
                        edited = true;
                    }
                }
            }
            crate::accessibility::record_list_item(ui, "Scale", scale_enabled);
            drop(scale_disabled);
            if crate::accessibility::checkbox(
                ui,
                "Toggle Label Visibility",
                &mut self.show_label,
                true,
            ) {
                edited = true;
            }
            ui.separator();
            if crate::accessibility::checkbox(
                ui,
                "Style from Base",
                &mut self.style_from_base,
                true,
            ) {
                edited = true;
            }
            ui.text("Style");
            let style_enabled = !self.style_from_base;
            let style_disabled = ui.begin_disabled(!style_enabled);
            for (idx, (label, _)) in STYLES.iter().enumerate() {
                if idx > 0 {
                    ui.same_line();
                }
                if crate::accessibility::radio_button(
                    ui,
                    label,
                    &mut self.style,
                    idx,
                    style_enabled,
                ) {
                    edited = true;
                }
            }
            drop(style_disabled);
            ui.separator();
            if crate::accessibility::button(ui, "Cancel", [80., 0.], true) {
                cancelled = true;
            }
        });
        if cancelled || !open {
            self.cancel(actions);
            return;
        }
        if edited {
            self.preview_dirty = true;
        }
        if self.preview_dirty
            && let Some(req) = self.build_request()
        {
            if GuiShellAction::PreviewDrawingAuxiliaryView(Some(Box::new(req.clone())))
                .dispatchable(state)
            {
                actions.push(GuiShellAction::PreviewDrawingAuxiliaryView(Some(Box::new(
                    req,
                ))));
                self.previewed = true;
            }
            self.preview_dirty = false;
        }
    }

    fn build_request(&self) -> Option<GuiAuxiliaryViewRequest> {
        let drawing = self.drawing?;
        let AuxiliaryStage::PlaceLocation {
            parent_view,
            edge_start,
            edge_end,
            edge_dir,
            edge_midpoint,
            center,
        } = &self.stage
        else {
            return None;
        };
        let style = if self.style_from_base {
            "fromBase".into()
        } else {
            STYLES[self.style].1.into()
        };
        Some(GuiAuxiliaryViewRequest {
            drawing,
            parent_view: parent_view.clone(),
            name: self.view_name.clone(),
            edge_start: *edge_start,
            edge_end: *edge_end,
            edge_dir: *edge_dir,
            edge_midpoint: *edge_midpoint,
            center: *center,
            scale: self.scale,
            scale_from_base: self.scale_from_base,
            style,
            show_label: self.show_label,
        })
    }
}

fn aligned_center(anchor: [f64; 2], edge_dir: [f64; 2], pointer: [f64; 2]) -> [f64; 2] {
    let normal = [-edge_dir[1], edge_dir[0]];
    let dx = pointer[0] - anchor[0];
    let dy = pointer[1] - anchor[1];
    let proj = dx * normal[0] + dy * normal[1];
    let dist = if proj.abs() < 25. {
        if proj < 0. { -25. } else { 25. }
    } else {
        proj
    };
    [anchor[0] + normal[0] * dist, anchor[1] + normal[1] * dist]
}

fn next_auxiliary_name(state: &GuiCommandState) -> String {
    let Some(drawing) = state
        .document
        .and_then(|id| state.drawing_documents.get(&id))
    else {
        return "A".into();
    };
    let views = &drawing.sheets()[drawing.active_sheet()].views;
    for letter in b'A'..=b'Z' {
        let candidate = (letter as char).to_string();
        if !views.iter().any(|v| v.name == candidate) {
            return candidate;
        }
    }
    let mut index = views.len() + 1;
    while views.iter().any(|v| v.name == format!("AUX:{index}")) {
        index += 1;
    }
    format!("AUX:{index}")
}
