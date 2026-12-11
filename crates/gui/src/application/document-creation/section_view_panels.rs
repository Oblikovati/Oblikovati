// SPDX-License-Identifier: GPL-2.0-only
//! ImGui panel renderers for Section View creation, properties, arrowhead, and sketch dialogs.
use super::super::base_view_dialog::{SCALE_PRESETS, STYLES};
use super::{ArrowheadEnd, SectionStage, SectionViewDialog, empty_props_edit, parse_positive_mm};
use crate::declarative::view_models::drawing::{
    DEFAULT_SECTION_DEPTH_MM, GuiSectionArrowheadStyle as SectionArrowheadStyle,
    GuiSectionCutEdges as SectionCutEdges, GuiSectionDepthMode as SectionDepthMode,
    GuiSectionMethod as SectionMethod, format_scale,
};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDrawingSectionAction, GuiDrawingSectionPropertiesEditRequest,
    GuiShellAction,
};
use imgui::{Key, Ui};

const LINE_MENU_POPUP: &str = "##drawing-section-line-create-menu";
const DEPTH_MODES: [(&str, SectionDepthMode); 2] = [
    ("Full", SectionDepthMode::Full),
    ("Distance", SectionDepthMode::Distance),
];
const METHODS: [(&str, SectionMethod); 2] = [
    ("Projected", SectionMethod::Projected),
    ("Aligned", SectionMethod::Aligned),
];
const CUT_EDGES: [(&str, SectionCutEdges); 2] = [
    ("Smooth", SectionCutEdges::Smooth),
    ("Jagged", SectionCutEdges::Jagged),
];

impl SectionViewDialog {
    pub(super) fn draw_line_menu_popup(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.pending_line_menu) {
            ui.open_popup(LINE_MENU_POPUP);
        }
        let Some(_popup) = ui.begin_popup(LINE_MENU_POPUP) else {
            return;
        };
        if ui.menu_item("Continue")
            && let SectionStage::DrawCuttingLine { points_mm } = self.stage.clone()
            && points_mm.len() >= 2
        {
            let preview_center_mm = [self.parent_center_mm[0] + 100.0, self.parent_center_mm[1]];
            self.stage = SectionStage::PickLocation {
                points_mm,
                preview_center_mm,
            };
            self.dock_state.set_open(true);
            self.preview_dirty = true;
        }
        if ui.menu_item("Cancel") {
            self.cancel(actions);
        }
    }

    pub(super) fn draw_create_dialog(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !matches!(self.stage, SectionStage::PickLocation { .. }) {
            return;
        }
        crate::widget_abi::fit_dialog(ui, "Section View", [20., 140.], [370., 520.]);
        let mut open = true;
        let mut cancelled = false;
        let mut changed = false;
        Self::dockable_window(ui, "Section View", &mut open).build(|| {
            ui.input_text("View Identifier", &mut self.identifier)
                .build();
            if ui.checkbox("Scale from Base", &mut self.scale_from_base) {
                if self.scale_from_base {
                    self.scale = self.parent_scale;
                    self.scale_text = format_scale(self.scale);
                }
                changed = true;
            }
            let scale_disabled = ui.begin_disabled(self.scale_from_base);
            changed |= self.scale_combo(ui);
            drop(scale_disabled);
            if ui.checkbox("Style from Base", &mut self.style_from_base) {
                changed = true;
            }
            ui.text("Style");
            let style_disabled = ui.begin_disabled(self.style_from_base);
            for (idx, (label, _)) in STYLES.iter().enumerate() {
                if idx > 0 {
                    ui.same_line();
                }
                if ui.radio_button(label, &mut self.style, idx) {
                    changed = true;
                }
            }
            drop(style_disabled);
            ui.checkbox("Toggle Label Visibility", &mut self.show_label);
            ui.separator();
            changed |= self.section_option_controls(ui, true);
            ui.separator();
            if crate::widget_abi::button(ui, "Cancel", [80., 0.])
                || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape))
            {
                cancelled = true;
            }
        });
        if changed {
            self.preview_dirty = true;
        }
        if !open || cancelled {
            self.cancel(actions);
        }
    }

    pub(super) fn draw_properties_dialog(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(view_name) = self.editing_props_view.clone() else {
            return;
        };
        crate::widget_abi::fit_dialog(ui, "Edit Section Properties", [40., 200.], [350., 280.]);
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        Self::dockable_window(ui, "Edit Section Properties", &mut open).build(|| {
            self.section_option_controls(ui, false);
            ui.separator();
            if crate::widget_abi::button(ui, "OK", [80., 0.]) {
                confirm = true;
            }
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel", [80., 0.])
                || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape))
            {
                cancel = true;
            }
        });
        if confirm && let Some(drawing) = self.drawing {
            let distance = parse_positive_mm(&self.depth_text).unwrap_or(DEFAULT_SECTION_DEPTH_MM);
            let req = GuiDrawingSectionPropertiesEditRequest {
                drawing,
                view_name,
                reversed: None,
                show_entire_line: None,
                depth_mode: Some(self.depth_mode),
                depth_distance_mm: Some(distance),
                include_slice: Some(self.include_slice),
                slice_whole_part: Some(self.include_slice && self.slice_whole_part),
                method: Some(self.method),
                cut_edges: Some(self.cut_edges),
                view_projection: None,
                first_arrowhead: None,
                second_arrowhead: None,
                line_points_mm: None,
            };
            let action =
                GuiShellAction::DrawingSection(GuiDrawingSectionAction::EditProperties(req));
            if action.dispatchable(state) {
                actions.push(action);
            }
        }
        if confirm || cancel || !open {
            self.editing_props_view = None;
            self.props_dock_state.set_open(false);
        }
    }

    pub(super) fn draw_arrowhead_dialog(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some((view_name, end)) = self.editing_arrowhead.clone() else {
            return;
        };
        crate::widget_abi::fit_dialog(ui, "Change Arrowhead", [60., 210.], [240., 260.]);
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        Self::dockable_window(ui, "Change Arrowhead", &mut open).build(|| {
            ui.text("Arrowhead Style");
            for style in SectionArrowheadStyle::ALL {
                let selected = self.arrowhead_choice == style;
                if ui
                    .selectable_config(style.label())
                    .selected(selected)
                    .build()
                {
                    self.arrowhead_choice = style;
                }
            }
            ui.separator();
            if crate::widget_abi::button(ui, "OK", [80., 0.]) {
                confirm = true;
            }
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel", [80., 0.])
                || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape))
            {
                cancel = true;
            }
        });
        if confirm && let Some(drawing) = self.drawing {
            let mut req = empty_props_edit(drawing, view_name);
            match end {
                ArrowheadEnd::First => req.first_arrowhead = Some(self.arrowhead_choice),
                ArrowheadEnd::Second => req.second_arrowhead = Some(self.arrowhead_choice),
            }
            let action =
                GuiShellAction::DrawingSection(GuiDrawingSectionAction::EditProperties(req));
            if action.dispatchable(state) {
                actions.push(action);
            }
        }
        if confirm || cancel || !open {
            self.editing_arrowhead = None;
            self.arrowhead_dock_state.set_open(false);
        }
    }

    pub(super) fn draw_sketch_dialog(&mut self, ui: &Ui) {
        let Some((_, sketch_name, _)) = self.editing_sketch.clone() else {
            return;
        };
        crate::widget_abi::fit_dialog(ui, "Drawing Sketch", [20., 180.], [260., 140.]);
        let mut open = true;
        let mut finish = false;
        Self::dockable_window(ui, "Drawing Sketch", &mut open).build(|| {
            ui.text(format!("Cutting Line Sketch: {sketch_name}"));
            ui.separator();
            if crate::widget_abi::button(ui, "Finish Sketch", [130., 0.]) {
                finish = true;
            }
        });
        if finish || !open {
            self.editing_sketch = None;
            self.sketch_dock_state.set_open(false);
        }
    }

    fn section_option_controls(&mut self, ui: &Ui, include_projection: bool) -> bool {
        let mut changed = false;
        let mut depth_idx = DEPTH_MODES
            .iter()
            .position(|(_, m)| *m == self.depth_mode)
            .unwrap_or(0);
        let depth_labels = DEPTH_MODES.map(|(l, _)| l);
        if ui.combo_simple_string("Section Depth", &mut depth_idx, &depth_labels) {
            self.depth_mode = DEPTH_MODES[depth_idx].1;
            changed = true;
        }
        let dist_disabled = ui.begin_disabled(self.depth_mode == SectionDepthMode::Full);
        if ui.input_text("Distance", &mut self.depth_text).build() {
            changed = true;
        }
        drop(dist_disabled);
        if ui.checkbox("Include Slice", &mut self.include_slice) {
            if !self.include_slice {
                self.slice_whole_part = false;
            }
            changed = true;
        }
        let slice_disabled = ui.begin_disabled(!self.include_slice);
        if ui.checkbox("Slice The Whole Part", &mut self.slice_whole_part) {
            changed = true;
        }
        drop(slice_disabled);
        let mut method_idx = METHODS
            .iter()
            .position(|(_, m)| *m == self.method)
            .unwrap_or(0);
        let method_labels = METHODS.map(|(l, _)| l);
        if ui.combo_simple_string("Method", &mut method_idx, &method_labels) {
            self.method = METHODS[method_idx].1;
            changed = true;
        }
        let mut cut_idx = CUT_EDGES
            .iter()
            .position(|(_, c)| *c == self.cut_edges)
            .unwrap_or(0);
        let cut_labels = CUT_EDGES.map(|(l, _)| l);
        if ui.combo_simple_string("Cut Edges", &mut cut_idx, &cut_labels) {
            self.cut_edges = CUT_EDGES[cut_idx].1;
            changed = true;
        }
        if include_projection {
            let mut proj_idx = METHODS
                .iter()
                .position(|(_, m)| *m == self.view_projection)
                .unwrap_or(0);
            if ui.combo_simple_string("View Projection", &mut proj_idx, &method_labels) {
                self.view_projection = METHODS[proj_idx].1;
                changed = true;
            }
        }
        changed
    }

    fn scale_combo(&mut self, ui: &Ui) -> bool {
        let mut changed = false;
        let mut preset = SCALE_PRESETS
            .iter()
            .position(|(_, value)| (*value - self.scale).abs() < 1e-6)
            .unwrap_or(2);
        let labels = SCALE_PRESETS.map(|(label, _)| label);
        if ui.combo_simple_string("Scale", &mut preset, &labels) {
            self.scale = SCALE_PRESETS[preset].1;
            self.scale_text = format_scale(self.scale);
            changed = true;
        }
        changed
    }

    pub(in super::super) fn draw_cutting_line_context_popup(
        &mut self,
        ui: &Ui,
        popup_id: &str,
        target: Option<&str>,
        state: &GuiCommandState,
        base_view: &mut super::super::base_view_dialog::BaseViewDialog,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_popup) = ui.begin_popup(popup_id) else {
            return;
        };
        let Some(view_name) = target else {
            return;
        };
        let Some((drawing, spec)) = super::find_section_spec(state, view_name) else {
            return;
        };
        if ui.menu_item("Reverse Direction") {
            let mut req = empty_props_edit(drawing, view_name.to_owned());
            req.reversed = Some(!spec.reversed);
            let action =
                GuiShellAction::DrawingSection(GuiDrawingSectionAction::EditProperties(req));
            if action.dispatchable(state) {
                actions.push(action);
            }
        }
        if ui
            .menu_item_config("Show Entire Line")
            .selected(spec.show_entire_line)
            .build()
        {
            let mut req = empty_props_edit(drawing, view_name.to_owned());
            req.show_entire_line = Some(!spec.show_entire_line);
            let action =
                GuiShellAction::DrawingSection(GuiDrawingSectionAction::EditProperties(req));
            if action.dispatchable(state) {
                actions.push(action);
            }
        }
        ui.separator();
        if ui.menu_item("Edit Section Properties") {
            self.open_edit_properties(state, view_name);
        }
        if ui.menu_item("Edit 1st Arrowhead") {
            self.open_change_arrowhead(state, view_name, ArrowheadEnd::First);
        }
        if ui.menu_item("Edit 2nd Arrowhead") {
            self.open_change_arrowhead(state, view_name, ArrowheadEnd::Second);
        }
        if ui.menu_item("Edit") {
            self.open_edit_sketch(state, view_name);
        }
        if ui.menu_item("Edit View") {
            base_view.open_edit(state, view_name);
        }
    }
}
