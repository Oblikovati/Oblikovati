// SPDX-License-Identifier: GPL-2.0-only
//! ImGui controls and failure recovery modal for Freeform Match Edge (#3918).
use super::FreeformMatchEdgeDialog;
use crate::{
    GuiFreeformAction, GuiFreeformMatchEdgeAction, GuiFreeformMatchEdgeContinuity,
    GuiFreeformMatchEdgePickTarget, GuiFreeformMatchEdgeState, GuiShellAction, widget_abi,
};
use imgui::{StyleColor, Ui};

const PICK_ACTIVE: [f32; 4] = [0.18, 0.56, 0.62, 1.0];
const PICK_FILLED: [f32; 4] = [0.20, 0.34, 0.56, 1.0];
const PICK_IDLE: [f32; 4] = [0.28, 0.28, 0.31, 1.0];
const ERROR_RED: [f32; 4] = [0.92, 0.24, 0.24, 1.0];
pub(super) const FAILURE_MODAL_TITLE: &str = "Match failed";

impl FreeformMatchEdgeDialog {
    pub(super) fn draw_selectors(
        &mut self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_edge_selector(ui, live, actions);
        self.draw_target_selector(ui, live, actions);
        if widget_abi::button(ui, "Flip##match-edge-flip", [72.0, 22.0]) {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::ToggleFlip,
            )));
        }
        ui.same_line_with_spacing(0.0, 8.0);
        let mut target_chain = live.target_chain;
        if ui.checkbox("Target Chain##match-edge-chain", &mut target_chain) {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::SetTargetChain(target_chain),
            )));
        }
    }

    fn draw_edge_selector(
        &self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Edges");
        let active = live.pick_target == GuiFreeformMatchEdgePickTarget::FreeformEdge;
        let count = live.freeform_edge_count;
        let pill = match count {
            0 => "Select Edges##match-edge-src".to_owned(),
            1 => "1 Edge##match-edge-src".to_owned(),
            n => format!("{n} Edges##match-edge-src"),
        };
        let _bg =
            widget_abi::push_style_color(ui, StyleColor::Button, selector_color(active, count > 0));
        let clicked = widget_abi::button(ui, &pill, [160.0, 22.0]);
        drop(_bg);
        if clicked && !active {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::SetPickTarget(
                    GuiFreeformMatchEdgePickTarget::FreeformEdge,
                ),
            )));
        }
        if count > 0 {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "x##match-edge-src-clear", [22.0, 22.0]) {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                    GuiFreeformMatchEdgeAction::ClearEdges,
                )));
            }
        }
    }

    fn draw_target_selector(
        &self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Target");
        let active = live.pick_target == GuiFreeformMatchEdgePickTarget::TargetEdge;
        let count = live.target_edge_count;
        let pill = match count {
            0 => "Select Target##match-edge-dst".to_owned(),
            1 => "1 Target##match-edge-dst".to_owned(),
            n => format!("{n} Targets##match-edge-dst"),
        };
        let _bg =
            widget_abi::push_style_color(ui, StyleColor::Button, selector_color(active, count > 0));
        let clicked = widget_abi::button(ui, &pill, [160.0, 22.0]);
        drop(_bg);
        if clicked && !active {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::SetPickTarget(
                    GuiFreeformMatchEdgePickTarget::TargetEdge,
                ),
            )));
        }
        if count > 0 {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "x##match-edge-dst-clear", [22.0, 22.0]) {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                    GuiFreeformMatchEdgeAction::ClearTarget,
                )));
            }
        }
    }

    pub(super) fn draw_tolerance(
        &mut self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Tolerance");
        ui.text("Requested:");
        ui.same_line_with_spacing(0.0, 6.0);
        let _w = ui.push_item_width(120.0);
        let edited = ui
            .input_text("##match-edge-req-tol", &mut self.requested_tol_text)
            .enter_returns_true(true)
            .build();
        drop(_w);
        if edited
            && let Some(val) = parse_mm_value(&self.requested_tol_text)
            && val > 0.0
        {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::SetRequestedTolerance(val),
            )));
        }
        let achieved = match live.achieved_tolerance_mm {
            Some(mm) => format!("Achieved: {mm:.5} mm"),
            None => "Achieved: N/A".to_owned(),
        };
        ui.text(achieved);
    }

    pub(super) fn draw_continuity(
        &mut self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Continuity");
        let ready = live.freeform_edge_count > 0 && live.target_edge_count > 0;
        let _disabled = ui.begin_disabled(!ready);
        let avail = ui.content_region_avail()[0].max(180.0);
        let btn_w = ((avail - 8.0) / 3.0).floor().max(58.0);
        for mode in [
            GuiFreeformMatchEdgeContinuity::Position,
            GuiFreeformMatchEdgeContinuity::Tangent,
            GuiFreeformMatchEdgeContinuity::Curvature,
        ] {
            let selected = live.continuity == mode;
            let color = selector_color(selected && ready, false);
            let _bg = widget_abi::push_style_color(ui, StyleColor::Button, color);
            let clicked = widget_abi::button(ui, mode.label(), [btn_w, 22.0]);
            drop(_bg);
            if clicked && ready && !selected {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                    GuiFreeformMatchEdgeAction::SetContinuity(mode),
                )));
            }
            if mode != GuiFreeformMatchEdgeContinuity::Curvature {
                ui.same_line_with_spacing(0.0, 4.0);
            }
        }
        if ready && live.continuity == GuiFreeformMatchEdgeContinuity::Tangent {
            ui.text(format!("Tangent Scale: {:.1}", live.tangent_scale));
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ok_enabled = live.freeform_edge_count > 0 && live.target_edge_count > 0;
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        let ok_clicked = {
            let _disabled = ui.begin_disabled(!ok_enabled);
            widget_abi::button(ui, "OK", [btn_w, 24.0])
        };
        if ok_clicked && ok_enabled {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                GuiFreeformMatchEdgeAction::Commit,
            )));
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
            self.close(actions);
        }
    }

    pub(super) fn draw_failure_modal(
        &mut self,
        ui: &Ui,
        live: &GuiFreeformMatchEdgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let has_err = live.commit_error.is_some();
        if has_err && !self.failure_modal_open {
            ui.open_popup(FAILURE_MODAL_TITLE);
        }
        self.failure_modal_open = has_err;
        let Some(_popup) = ui
            .modal_popup_config(FAILURE_MODAL_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        let Some(detail) = live.commit_error.as_deref() else {
            ui.close_current_popup();
            return;
        };
        ui.text_colored(ERROR_RED, FAILURE_MODAL_TITLE);
        if !detail.is_empty() && detail != FAILURE_MODAL_TITLE {
            ui.separator();
            ui.text_wrapped(detail);
        }
        ui.spacing();
        let edit_clicked = widget_abi::button(ui, "Edit", [64.0, 26.0]);
        ui.same_line_with_spacing(0.0, 8.0);
        let cancel_clicked = widget_abi::button(ui, "Cancel", [72.0, 26.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if edit_clicked || cancel_clicked {
            self.failure_modal_open = false;
            ui.close_current_popup();
            if edit_clicked {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
                    GuiFreeformMatchEdgeAction::DismissFailure,
                )));
            } else {
                self.close(actions);
            }
        }
    }
}

fn selector_color(active: bool, filled: bool) -> [f32; 4] {
    if active {
        PICK_ACTIVE
    } else if filled {
        PICK_FILLED
    } else {
        PICK_IDLE
    }
}

fn parse_mm_value(raw: &str) -> Option<f64> {
    let cleaned = raw.trim().trim_end_matches("mm").trim().replace(',', ".");
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}
