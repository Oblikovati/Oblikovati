// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Detail View creation and Detail View Properties editing dialogs.
use super::base_view_dialog::{SCALE_PRESETS, STYLES};
use crate::declarative::view_models::drawing::{
    GuiDetailCutoutShape as DetailCutoutShape, GuiDetailFenceShape as DetailFenceShape,
    format_scale, next_detail_identifier,
};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDetailPropertiesEditRequest, GuiDetailViewRequest, GuiShellAction,
};
use imgui::{Key, Ui};

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum DetailStage {
    #[default]
    Idle,
    SelectParentView,
    PickFenceCenter,
    PickFenceEndpoint {
        center_mm: [f64; 2],
    },
    PickLocation {
        center_mm: [f64; 2],
        extents_mm: [f64; 2],
    },
}

#[derive(Default)]
pub(super) struct DetailViewDialog {
    drawing: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
    props_dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) stage: DetailStage,
    parent_view: Option<String>,
    parent_center_mm: [f64; 2],
    editing_props_view: Option<String>,
    pub(super) identifier: String,
    pub(super) scale: f64,
    pub(super) scale_text: String,
    pub(super) style: usize,
    pub(super) fence_shape: DetailFenceShape,
    pub(super) cutout_shape: DetailCutoutShape,
    pub(super) attach_fence: bool,
    pub(super) full_boundary: bool,
    pub(super) connection_line: bool,
    pub(super) scale_from_base: bool,
}

impl DockableWindow for DetailViewDialog {}

impl DetailViewDialog {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Detail View", &self.dock_state)?;
        registry.register::<Self>("Detail View Properties", &self.props_dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        self.stage != DetailStage::Idle
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active() || self.editing_props_view.is_some()
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            DetailStage::Idle => None,
            DetailStage::SelectParentView => Some("Select a view to create a detail view"),
            DetailStage::PickFenceCenter => Some("Click fence center on the parent view"),
            DetailStage::PickFenceEndpoint { .. } => Some("Click fence endpoint"),
            DetailStage::PickLocation { .. } => Some("Click location for detail view"),
        }
    }

    pub(super) fn preview_fence(&self) -> Option<([f64; 2], [f64; 2], DetailFenceShape, &str)> {
        match self.stage {
            DetailStage::PickLocation {
                center_mm,
                extents_mm,
            } => Some((center_mm, extents_mm, self.fence_shape, &self.identifier)),
            _ => None,
        }
    }

    pub(super) fn start(&mut self, state: &GuiCommandState) {
        self.editing_props_view = None;
        self.props_dock_state.set_open(false);
        self.drawing = state.document;
        self.parent_view = None;
        self.stage = DetailStage::SelectParentView;
        self.dock_state.set_open(false);
    }

    pub(super) fn select_parent(&mut self, state: &GuiCommandState, parent_name: &str) {
        let Some((drawing_id, _, sheet, parent)) =
            super::base_view_tabs::active_sheet_view(state, parent_name)
        else {
            return;
        };
        self.drawing = Some(drawing_id);
        self.parent_view = Some(parent.name.clone());
        self.parent_center_mm = [parent.center_x_mm, parent.center_y_mm];
        self.identifier = next_detail_identifier(
            sheet
                .views
                .iter()
                .filter_map(|v| v.detail.as_ref().map(|d| d.identifier.as_str())),
        );
        self.scale = (parent.scale * 2.0).max(1e-4);
        self.scale_text = format_scale(self.scale);
        self.style = super::base_view_tabs::style_index(parent.style);
        self.fence_shape = DetailFenceShape::Circular;
        self.cutout_shape = DetailCutoutShape::Smooth;
        self.attach_fence = false;
        self.full_boundary = false;
        self.connection_line = false;
        self.scale_from_base = false;
        self.stage = DetailStage::PickFenceCenter;
        self.dock_state.set_open(true);
    }

    pub(super) fn open_edit_properties(&mut self, state: &GuiCommandState, view_name: &str) {
        let Some((drawing_id, _, _, view)) =
            super::base_view_tabs::active_sheet_view(state, view_name)
        else {
            return;
        };
        let Some(spec) = view.detail.as_ref() else {
            return;
        };
        self.cancel();
        self.drawing = Some(drawing_id);
        self.editing_props_view = Some(view.name.clone());
        self.fence_shape = spec.fence_shape;
        self.cutout_shape = spec.cutout_shape;
        self.attach_fence = spec.attach_fence;
        self.full_boundary = spec.full_boundary;
        self.connection_line = spec.connection_line;
        self.props_dock_state.set_open(true);
    }

    pub(super) fn handle_sheet_click(
        &mut self,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage {
            DetailStage::PickFenceCenter => {
                self.stage = DetailStage::PickFenceEndpoint {
                    center_mm: sheet_mm,
                };
            }
            DetailStage::PickFenceEndpoint { center_mm } => {
                let dx = (sheet_mm[0] - center_mm[0]).abs();
                let dy = (sheet_mm[1] - center_mm[1]).abs();
                let extents_mm = match self.fence_shape {
                    DetailFenceShape::Circular => {
                        let r = dx.hypot(dy).max(4.0);
                        [r, r]
                    }
                    DetailFenceShape::Rectangular => [dx.max(4.0), dy.max(4.0)],
                };
                self.stage = DetailStage::PickLocation {
                    center_mm,
                    extents_mm,
                };
            }
            DetailStage::PickLocation {
                center_mm,
                extents_mm,
            } => {
                self.commit_create(center_mm, extents_mm, sheet_mm, state, actions);
            }
            DetailStage::Idle | DetailStage::SelectParentView => {}
        }
    }

    fn commit_create(
        &mut self,
        fence_center_sheet_mm: [f64; 2],
        extents_mm: [f64; 2],
        location_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (Some(drawing), Some(parent_view)) = (self.drawing, self.parent_view.clone()) else {
            self.cancel();
            return;
        };
        let fence_center_mm = [
            fence_center_sheet_mm[0] - self.parent_center_mm[0],
            fence_center_sheet_mm[1] - self.parent_center_mm[1],
        ];
        let request = GuiDetailViewRequest {
            drawing,
            parent_view,
            identifier: if self.identifier.trim().is_empty() {
                "A".into()
            } else {
                self.identifier.trim().to_owned()
            },
            scale: self.scale,
            style: STYLES[self.style].1.into(),
            fence_shape: self.fence_shape,
            cutout_shape: self.cutout_shape,
            fence_center_mm,
            fence_extents_mm: extents_mm,
            center: location_mm,
            attach_fence: self.attach_fence,
            full_boundary: self.full_boundary && self.cutout_shape == DetailCutoutShape::Smooth,
            connection_line: self.connection_line
                && self.full_boundary
                && self.cutout_shape == DetailCutoutShape::Smooth,
            scale_from_base: self.scale_from_base,
        };
        let action = GuiShellAction::CreateDrawingDetailView(Box::new(request));
        if action.dispatchable(state) {
            actions.push(action);
        }
        self.cancel();
    }

    pub(super) fn cancel(&mut self) {
        self.stage = DetailStage::Idle;
        self.parent_view = None;
        self.dock_state.set_open(false);
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.drawing != state.document
            || state.document_type != Some(oblikovati_api::types::DOCUMENT_DRAWING)
        {
            self.cancel();
            self.editing_props_view = None;
            self.props_dock_state.set_open(false);
        }
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state);
        self.draw_create_dialog(ui);
        self.draw_properties_dialog(ui, state, actions);
    }

    fn draw_create_dialog(&mut self, ui: &Ui) {
        if !matches!(
            self.stage,
            DetailStage::PickFenceCenter
                | DetailStage::PickFenceEndpoint { .. }
                | DetailStage::PickLocation { .. }
        ) {
            return;
        }
        crate::widget_abi::fit_dialog(ui, "Detail View", [20., 180.], [360., 360.]);
        let mut open = true;
        let mut cancelled = false;
        Self::dockable_window(ui, "Detail View", &mut open).build(|| {
            crate::accessibility::record_dialog(ui, "Detail View");
            ui.input_text("View Identifier", &mut self.identifier)
                .build();
            crate::accessibility::record_input(ui, "View Identifier", true);
            self.scale_combo(ui);
            ui.text("Style");
            for (idx, (label, _)) in STYLES.iter().enumerate() {
                if idx > 0 {
                    ui.same_line();
                }
                crate::accessibility::radio_button(ui, label, &mut self.style, idx, true);
            }
            ui.separator();
            self.fence_and_cutout_controls(ui);
            ui.separator();
            if crate::accessibility::button(ui, "Cancel", [80., 0.], true)
                || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape))
            {
                cancelled = true;
            }
        });
        if !open || cancelled {
            self.cancel();
        }
    }

    fn draw_properties_dialog(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(view_name) = self.editing_props_view.clone() else {
            return;
        };
        let Some(drawing) = self.drawing else {
            self.editing_props_view = None;
            self.props_dock_state.set_open(false);
            return;
        };
        crate::widget_abi::fit_dialog(ui, "Detail View Properties", [20., 180.], [340., 260.]);
        let mut open = true;
        let mut confirm = false;
        let mut cancelled = false;
        Self::dockable_window(ui, "Detail View Properties", &mut open).build(|| {
            crate::accessibility::record_dialog(ui, "Detail View Properties");
            self.fence_and_cutout_controls(ui);
            ui.separator();
            if crate::accessibility::button(ui, "OK", [80., 0.], true)
                || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Enter))
            {
                confirm = true;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [80., 0.], true)
                || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape))
            {
                cancelled = true;
            }
        });
        if confirm {
            let action =
                GuiShellAction::EditDrawingDetailProperties(GuiDetailPropertiesEditRequest {
                    drawing,
                    view_name,
                    fence_shape: self.fence_shape,
                    cutout_shape: self.cutout_shape,
                    attach_fence: self.attach_fence,
                    full_boundary: self.full_boundary
                        && self.cutout_shape == DetailCutoutShape::Smooth,
                    connection_line: self.connection_line
                        && self.full_boundary
                        && self.cutout_shape == DetailCutoutShape::Smooth,
                });
            if action.dispatchable(state) {
                actions.push(action);
            }
            self.editing_props_view = None;
            self.props_dock_state.set_open(false);
        } else if !open || cancelled {
            self.editing_props_view = None;
            self.props_dock_state.set_open(false);
        }
    }

    fn scale_combo(&mut self, ui: &Ui) {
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
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Scale", true);
    }

    fn fence_and_cutout_controls(&mut self, ui: &Ui) {
        ui.text("Fence Shape");
        let mut fence_idx = usize::from(self.fence_shape == DetailFenceShape::Rectangular);
        if crate::accessibility::radio_button(ui, "Circular", &mut fence_idx, 0, true) {
            self.fence_shape = DetailFenceShape::Circular;
        }
        ui.same_line();
        if crate::accessibility::radio_button(ui, "Rectangular", &mut fence_idx, 1, true) {
            self.fence_shape = DetailFenceShape::Rectangular;
        }

        ui.text("Cutout Shape");
        let mut cutout_idx = usize::from(self.cutout_shape == DetailCutoutShape::Smooth);
        if crate::accessibility::radio_button(ui, "Irregular", &mut cutout_idx, 0, true) {
            self.cutout_shape = DetailCutoutShape::Irregular;
            self.full_boundary = false;
            self.connection_line = false;
        }
        ui.same_line();
        if crate::accessibility::radio_button(ui, "Smooth", &mut cutout_idx, 1, true) {
            self.cutout_shape = DetailCutoutShape::Smooth;
        }

        ui.separator();
        crate::accessibility::checkbox(ui, "Attach Fence", &mut self.attach_fence, true);

        let smooth = self.cutout_shape == DetailCutoutShape::Smooth;
        let full_disabled = ui.begin_disabled(!smooth);
        if crate::accessibility::checkbox(
            ui,
            "Display Full Detail Boundary",
            &mut self.full_boundary,
            smooth,
        ) && !self.full_boundary
        {
            self.connection_line = false;
        }
        drop(full_disabled);

        let conn_enabled = smooth && self.full_boundary;
        let conn_disabled = ui.begin_disabled(!conn_enabled);
        crate::accessibility::checkbox(
            ui,
            "Display Connection Line",
            &mut self.connection_line,
            conn_enabled,
        );
        drop(conn_disabled);
    }
}
