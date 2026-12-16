// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Break View dialog for creating and editing drawing view breaks.
use super::drawing_break_overlay::BreakGuidePreview;
use crate::declarative::view_models::drawing::{
    DEFAULT_BREAK_DISPLAY, DEFAULT_BREAK_GAP_MM, DEFAULT_BREAK_SYMBOLS,
    GuiDrawingBreakOrientation as DrawingBreakOrientation,
    GuiDrawingBreakStyle as DrawingBreakStyle,
};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDrawingBreakAction, GuiDrawingBreakCreateRequest,
    GuiDrawingBreakEditRequest, GuiShellAction,
};
use imgui::Ui;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum BreakStage {
    #[default]
    Idle,
    SelectView,
    PickStart {
        view_name: String,
    },
    PickEnd {
        view_name: String,
        first_point_mm: [f64; 2],
    },
    Edit {
        view_name: String,
        break_name: String,
    },
}

pub(super) struct BreakViewDialog {
    pub(super) drawing: Option<u64>,
    pub(super) dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) stage: BreakStage,
    pub(super) style: DrawingBreakStyle,
    pub(super) orientation: DrawingBreakOrientation,
    pub(super) display_amplitude: f32,
    pub(super) gap_text: String,
    pub(super) symbols: u8,
    pub(super) propagate_to_parent: bool,
    pub(super) has_parent_view: bool,
}

impl Default for BreakViewDialog {
    fn default() -> Self {
        Self {
            drawing: None,
            dock_state: Default::default(),
            stage: BreakStage::Idle,
            style: DrawingBreakStyle::Structural,
            orientation: DrawingBreakOrientation::Horizontal,
            display_amplitude: DEFAULT_BREAK_DISPLAY as f32,
            gap_text: format!("{DEFAULT_BREAK_GAP_MM:.1}"),
            symbols: DEFAULT_BREAK_SYMBOLS,
            propagate_to_parent: false,
            has_parent_view: false,
        }
    }
}

impl DockableWindow for BreakViewDialog {}

impl BreakViewDialog {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Break", &self.dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        self.stage != BreakStage::Idle
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active()
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match &self.stage {
            BreakStage::Idle => None,
            BreakStage::SelectView => Some("Select a view or view sketch to create a break"),
            BreakStage::PickStart { .. } => {
                Some("Select the start point of material to be removed")
            }
            BreakStage::PickEnd { .. } => Some("Select the end point of material to be removed"),
            BreakStage::Edit { .. } => Some("Edit break properties and click OK to confirm"),
        }
    }

    pub(super) fn preview_guide(&self) -> Option<BreakGuidePreview<'_>> {
        match &self.stage {
            BreakStage::PickEnd {
                view_name,
                first_point_mm,
            } => Some(BreakGuidePreview {
                view_name: view_name.as_str(),
                orientation: self.orientation,
                first_point_mm: *first_point_mm,
            }),
            _ => None,
        }
    }

    pub(super) fn start(&mut self, state: &GuiCommandState) {
        self.drawing = state.document;
        self.stage = BreakStage::SelectView;
        self.style = DrawingBreakStyle::Structural;
        self.orientation = DrawingBreakOrientation::Horizontal;
        self.display_amplitude = DEFAULT_BREAK_DISPLAY as f32;
        self.gap_text = format!("{DEFAULT_BREAK_GAP_MM:.1}");
        self.symbols = DEFAULT_BREAK_SYMBOLS;
        self.propagate_to_parent = false;
        self.has_parent_view = false;
    }

    pub(super) fn select_view(&mut self, state: &GuiCommandState, view_name: &str) {
        self.drawing = state.document;
        self.has_parent_view = state
            .document
            .and_then(|id| state.drawing_documents.get(&id))
            .and_then(|doc| {
                doc.sheets()[doc.active_sheet()]
                    .views
                    .iter()
                    .find(|v| v.name == view_name)
            })
            .is_some_and(|v| v.parent_view.is_some());
        if !self.has_parent_view {
            self.propagate_to_parent = false;
        }
        self.stage = BreakStage::PickStart {
            view_name: view_name.to_owned(),
        };
    }

    pub(super) fn open_edit(&mut self, state: &GuiCommandState, view_name: &str, break_name: &str) {
        let Some(id) = state.document else {
            return;
        };
        let Some(doc) = state.drawing_documents.get(&id) else {
            return;
        };
        let Some(view) = doc.sheets()[doc.active_sheet()]
            .views
            .iter()
            .find(|v| v.name == view_name)
        else {
            return;
        };
        let Some(spec) = view.breaks.iter().find(|b| b.name == break_name) else {
            return;
        };
        self.drawing = Some(id);
        self.style = spec.style;
        self.orientation = spec.orientation;
        self.display_amplitude = spec.display_amplitude as f32;
        self.gap_text = format!("{:.1}", spec.gap_mm);
        self.symbols = spec.symbols;
        self.propagate_to_parent = spec.propagate_to_parent;
        self.has_parent_view = view.parent_view.is_some();
        self.stage = BreakStage::Edit {
            view_name: view_name.to_owned(),
            break_name: break_name.to_owned(),
        };
    }

    pub(super) fn handle_sheet_click(
        &mut self,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage.clone() {
            BreakStage::PickStart { view_name } => {
                self.stage = BreakStage::PickEnd {
                    view_name,
                    first_point_mm: sheet_mm,
                };
            }
            BreakStage::PickEnd {
                view_name,
                first_point_mm,
            } => {
                let Some(drawing_id) = state.document else {
                    return;
                };
                let Some(doc) = state.drawing_documents.get(&drawing_id) else {
                    return;
                };
                let Some(view) = doc.sheets()[doc.active_sheet()]
                    .views
                    .iter()
                    .find(|v| v.name == view_name)
                else {
                    return;
                };
                let (axis, center_val) = match self.orientation {
                    DrawingBreakOrientation::Horizontal => (0usize, view.center_x_mm),
                    DrawingBreakOrientation::Vertical => (1usize, view.center_y_mm),
                };
                let mut start = first_point_mm[axis] - center_val;
                let mut end = sheet_mm[axis] - center_val;
                if start > end {
                    std::mem::swap(&mut start, &mut end);
                }
                let span = end - start;
                if span < 0.5 {
                    return;
                }
                let raw_gap = self.parsed_gap_mm();
                let gap = raw_gap.min((span * 0.45).max(0.2));
                actions.push(GuiShellAction::DrawingBreak(GuiDrawingBreakAction::Create(
                    GuiDrawingBreakCreateRequest {
                        drawing: drawing_id,
                        view_name,
                        style: self.style,
                        orientation: self.orientation,
                        start_offset_mm: start,
                        end_offset_mm: end,
                        gap_mm: gap,
                        display_amplitude: f64::from(self.display_amplitude),
                        symbols: self.symbols,
                        propagate_to_parent: self.has_parent_view && self.propagate_to_parent,
                    },
                )));
                self.cancel();
            }
            _ => {}
        }
    }

    pub(super) fn cancel(&mut self) {
        self.stage = BreakStage::Idle;
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        let valid = state.document.is_some()
            && state.document == self.drawing
            && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING);
        if self.is_active() && !valid {
            self.cancel();
        }
        let dialog_open = matches!(
            self.stage,
            BreakStage::PickStart { .. } | BreakStage::PickEnd { .. } | BreakStage::Edit { .. }
        );
        self.dock_state.set_open(dialog_open);
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.is_active() && ui.is_key_pressed(imgui::Key::Escape) {
            self.cancel();
            return;
        }
        let dialog_open = matches!(
            self.stage,
            BreakStage::PickStart { .. } | BreakStage::PickEnd { .. } | BreakStage::Edit { .. }
        );
        if !dialog_open {
            return;
        }
        let mut keep_open = true;
        let mut commit_edit = false;
        let mut do_cancel = false;
        crate::widget_abi::window_size(ui, [330., 400.], imgui::Condition::FirstUseEver);
        Self::dockable_window(ui, "Break", &mut keep_open).build(|| {
            crate::accessibility::record_dialog(ui, "Break");
            self.draw_style_section(ui);
            ui.separator();
            self.draw_orientation_section(ui);
            ui.separator();
            self.draw_parameters_section(ui);
            ui.separator();
            let is_edit = matches!(self.stage, BreakStage::Edit { .. });
            let ok_disabled = ui.begin_disabled(!is_edit);
            if crate::accessibility::button(ui, "OK", [80., 0.], is_edit) {
                commit_edit = true;
            }
            drop(ok_disabled);
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [80., 0.], true) {
                do_cancel = true;
            }
        });
        if commit_edit {
            self.emit_edit(state, actions);
            self.cancel();
        } else if do_cancel || !keep_open {
            self.cancel();
        }
    }

    fn draw_style_section(&mut self, ui: &Ui) {
        ui.text("Style");
        let rect_active = self.style == DrawingBreakStyle::Rectangular;
        if selectable_style_button(ui, "Rectangular", rect_active) {
            self.style = DrawingBreakStyle::Rectangular;
        }
        ui.same_line();
        if selectable_style_button(ui, "Structural", !rect_active) {
            self.style = DrawingBreakStyle::Structural;
        }
        draw_style_preview(ui, self.style, self.symbols);
    }

    fn draw_orientation_section(&mut self, ui: &Ui) {
        ui.text("Orientation");
        let horiz = self.orientation == DrawingBreakOrientation::Horizontal;
        if selectable_style_button(ui, "Horizontal", horiz) {
            self.orientation = DrawingBreakOrientation::Horizontal;
        }
        ui.same_line();
        if selectable_style_button(ui, "Vertical", !horiz) {
            self.orientation = DrawingBreakOrientation::Vertical;
        }
    }

    fn draw_parameters_section(&mut self, ui: &Ui) {
        ui.set_next_item_width(140.);
        ui.slider("Display", 0.2, 2.5, &mut self.display_amplitude);
        crate::accessibility::record_input(ui, "Display", true);
        ui.set_next_item_width(100.);
        ui.input_text("Gap", &mut self.gap_text).build();
        crate::accessibility::record_input(ui, "Gap", true);
        ui.same_line();
        ui.text_disabled("mm");

        let symbols_enabled = self.style.allows_symbols();
        let symbols_disabled = ui.begin_disabled(!symbols_enabled);
        ui.text("Symbols");
        ui.same_line();
        for count in 1u8..=3u8 {
            if count > 1 {
                ui.same_line();
            }
            let label = format!("{count}##break-sym-{count}");
            let active = self.symbols == count;
            if selectable_small_button(ui, &label, active, symbols_enabled) {
                self.symbols = count;
            }
        }
        drop(symbols_disabled);

        let prop_enabled = self.has_parent_view && !matches!(self.stage, BreakStage::Edit { .. });
        let prop_disabled = ui.begin_disabled(!prop_enabled);
        crate::accessibility::checkbox(
            ui,
            "Propagate to parent view",
            &mut self.propagate_to_parent,
            prop_enabled,
        );
        drop(prop_disabled);
    }

    fn emit_edit(&self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let BreakStage::Edit {
            view_name,
            break_name,
        } = &self.stage
        else {
            return;
        };
        let Some(drawing_id) = state.document else {
            return;
        };
        actions.push(GuiShellAction::DrawingBreak(GuiDrawingBreakAction::Edit(
            GuiDrawingBreakEditRequest {
                drawing: drawing_id,
                view_name: view_name.clone(),
                break_name: break_name.clone(),
                style: self.style,
                orientation: self.orientation,
                gap_mm: self.parsed_gap_mm(),
                display_amplitude: f64::from(self.display_amplitude),
                symbols: self.symbols,
            },
        )));
    }

    fn parsed_gap_mm(&self) -> f64 {
        self.gap_text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(DEFAULT_BREAK_GAP_MM)
    }
}

fn selectable_style_button(ui: &Ui, label: &str, active: bool) -> bool {
    let color =
        active.then(|| ui.push_style_color(imgui::StyleColor::Button, [0.22, 0.48, 0.82, 1.0]));
    let clicked = crate::accessibility::button(ui, label, [118., 26.], true);
    drop(color);
    clicked
}

fn selectable_small_button(ui: &Ui, label: &str, active: bool, enabled: bool) -> bool {
    let color =
        active.then(|| ui.push_style_color(imgui::StyleColor::Button, [0.22, 0.48, 0.82, 1.0]));
    let clicked = crate::accessibility::button(ui, label, [28., 22.], enabled);
    drop(color);
    clicked
}

fn draw_style_preview(ui: &Ui, style: DrawingBreakStyle, symbols: u8) {
    let origin = ui.cursor_screen_pos();
    let size = [244., 42.];
    let list = ui.get_window_draw_list();
    let bg = [0.95, 0.96, 0.98, 1.0];
    let border = [0.45, 0.50, 0.58, 1.0];
    let ink = [0.12, 0.14, 0.18, 1.0];
    list.add_rect(origin, [origin[0] + size[0], origin[1] + size[1]], bg)
        .filled(true)
        .build();
    list.add_rect(origin, [origin[0] + size[0], origin[1] + size[1]], border)
        .build();
    let x_left = origin[0] + 92.;
    let x_right = origin[0] + 152.;
    let y0 = origin[1] + 5.;
    let y1 = origin[1] + size[1] - 5.;
    for x in [x_left, x_right] {
        match style {
            DrawingBreakStyle::Rectangular => {
                let teeth = 6;
                let step = (y1 - y0) / (teeth * 2) as f32;
                let mut prev = [x, y0];
                for i in 1..teeth * 2 {
                    let sign = if i % 2 == 1 { 4.5 } else { -4.5 };
                    let next = [x + sign, y0 + i as f32 * step];
                    list.add_line(prev, next, ink).thickness(1.5).build();
                    prev = next;
                }
                list.add_line(prev, [x, y1], ink).thickness(1.5).build();
            }
            DrawingBreakStyle::Structural => {
                let count = usize::from(symbols.clamp(1, 3));
                let span = y1 - y0;
                let mut prev = [x, y0];
                for i in 0..count {
                    let cy = y0 + span * (i as f32 + 0.5) / count as f32;
                    for pt in [
                        [x, cy - 4.],
                        [x + 5., cy - 1.5],
                        [x - 5., cy + 1.5],
                        [x, cy + 4.],
                    ] {
                        list.add_line(prev, pt, ink).thickness(1.5).build();
                        prev = pt;
                    }
                }
                list.add_line(prev, [x, y1], ink).thickness(1.5).build();
            }
        }
    }
    ui.dummy(size);
    let caption = match style {
        DrawingBreakStyle::Rectangular => "Preview: Repeated jagged boundaries",
        DrawingBreakStyle::Structural => "Preview: Structural break symbols",
    };
    ui.text_disabled(caption);
}
