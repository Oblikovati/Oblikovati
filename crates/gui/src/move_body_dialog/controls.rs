// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Move Bodies dialog: body selector, move list,
//! Free drag / Move along ray / Rotate about line inputs, and OK/Apply/Cancel/Done footer (#3918).
use super::MoveBodyDialog;
use super::types::{
    GuiMoveBodyAxisRef, GuiMoveBodyEntry, GuiMoveBodyEntryKind, GuiMoveBodyPickTarget,
    GuiMoveBodyPreview,
};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl MoveBodyDialog {
    pub(super) fn draw_body_selector(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Bodies");
        let body_name = state.browser.as_ref().and_then(|browser| {
            browser
                .bodies
                .iter()
                .find(|body| Some(&body.key) == self.body.as_ref())
                .map(|body| body.name.as_str())
        });
        let has_body = body_name.is_some();
        let pill_label = match body_name {
            Some(name) => format!("{name}##move-body-pill"),
            None => "Select Body##move-body-pill".to_string(),
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_body { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_body { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &pill_label,
            has_body,
            self.pick_target == GuiMoveBodyPickTarget::Bodies,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiMoveBodyPickTarget::Bodies, actions);
        }
        if has_body {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##move-body-clear", [clear_w, 22.0]) {
                self.body = None;
                self.set_pick_target(GuiMoveBodyPickTarget::Bodies, actions);
            }
        }
    }

    pub(super) fn draw_move_list(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Move List");
        let count = self.entries.len();
        let mut remove_idx = None;
        for idx in 0..count {
            let _id = ui.push_id_usize(idx);
            let entry = &self.entries[idx];
            let summary = entry_summary(idx, entry);
            let selected = self.active_entry == idx;
            let avail = ui.content_region_avail()[0];
            let del_w = if count > 1 { 24.0 } else { 0.0 };
            let row_w = (avail - del_w - if count > 1 { 4.0 } else { 0.0 }).max(80.0);
            if widget_abi::toggle_button(ui, &summary, [row_w, 22.0], selected) {
                self.active_entry = idx;
                self.sync_pick_target_for_active(actions);
            }
            if count > 1 {
                ui.same_line_with_spacing(0.0, 4.0);
                if widget_abi::button(ui, "x##move-entry-remove", [del_w, 22.0]) {
                    remove_idx = Some(idx);
                }
            }
        }
        if let Some(idx) = remove_idx {
            self.entries.remove(idx);
            if self.active_entry >= self.entries.len() {
                self.active_entry = self.entries.len().saturating_sub(1);
            }
            self.sync_pick_target_for_active(actions);
        }
        let avail = ui.content_region_avail()[0].max(100.0);
        if widget_abi::button(ui, "Click to add##move-entry-add", [avail, 22.0]) {
            self.entries.push(GuiMoveBodyEntry::default_free_drag());
            self.active_entry = self.entries.len().saturating_sub(1);
            self.sync_pick_target_for_active(actions);
        }
    }

    pub(super) fn draw_active_entry(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let Some(entry) = self.entries.get_mut(self.active_entry) else {
            return;
        };
        let mut switch_to_axis = false;
        let _id = ui.push_id_usize(self.active_entry);
        ui.text("Move Type");
        let avail = ui.content_region_avail()[0].max(180.0);
        let btn_w = ((avail - 8.0) / 3.0).max(56.0);
        for (i, kind) in [
            GuiMoveBodyEntryKind::FreeDrag,
            GuiMoveBodyEntryKind::AlongRay,
            GuiMoveBodyEntryKind::RotateAboutLine,
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let selected = entry.kind == kind;
            let label = match kind {
                GuiMoveBodyEntryKind::FreeDrag => "Free drag##move-kind-free",
                GuiMoveBodyEntryKind::AlongRay => "Move along ray##move-kind-ray",
                GuiMoveBodyEntryKind::RotateAboutLine => "Rotate about line##move-kind-rot",
            };
            if widget_abi::toggle_button(ui, label, [btn_w, 22.0], selected) && !selected {
                entry.kind = kind;
                if matches!(
                    kind,
                    GuiMoveBodyEntryKind::AlongRay | GuiMoveBodyEntryKind::RotateAboutLine
                ) {
                    switch_to_axis = true;
                }
            }
        }
        ui.spacing();
        match entry.kind {
            GuiMoveBodyEntryKind::FreeDrag => {
                text_input_row(ui, "X Offset", "##move-x", &mut entry.x);
                text_input_row(ui, "Y Offset", "##move-y", &mut entry.y);
                text_input_row(ui, "Z Offset", "##move-z", &mut entry.z);
            }
            GuiMoveBodyEntryKind::AlongRay => {
                text_input_row(ui, "Offset", "##move-ray-offset", &mut entry.offset);
                if draw_axis_controls(
                    ui,
                    "Direction",
                    "Select direction",
                    &mut entry.axis,
                    &mut entry.reversed,
                    self.pick_target == GuiMoveBodyPickTarget::Axis,
                ) {
                    switch_to_axis = true;
                }
            }
            GuiMoveBodyEntryKind::RotateAboutLine => {
                text_input_row(ui, "Angle", "##move-rot-angle", &mut entry.angle);
                if draw_axis_controls(
                    ui,
                    "Rotate Axis",
                    "Select axis",
                    &mut entry.axis,
                    &mut entry.reversed,
                    self.pick_target == GuiMoveBodyPickTarget::Axis,
                ) {
                    switch_to_axis = true;
                }
            }
        }
        if switch_to_axis {
            self.set_pick_target(GuiMoveBodyPickTarget::Axis, actions);
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let request = self
            .request(state)
            .filter(|request| GuiShellAction::CreateMoveBody(request.clone()).dispatchable(state));
        let preview_failed = state.move_body_preview.as_ref().is_some_and(|preview| {
            Some(&preview.request) == request.as_ref()
                && matches!(preview.result, GuiMoveBodyPreview::Failed(_))
        });
        if let Some(GuiMoveBodyPreview::Failed(cause)) = state
            .move_body_preview
            .as_ref()
            .filter(|preview| Some(&preview.request) == request.as_ref())
            .map(|preview| &preview.result)
        {
            ui.text_wrapped(cause);
            ui.spacing();
        }
        let can_accept = request.is_some() && !preview_failed;
        if crate::theme::property_accept(ui, can_accept)
            && let Some(request) = request.clone()
        {
            self.submitted = Some((request.clone(), false));
            actions.push(GuiShellAction::CreateMoveBody(request));
        }
        if self.editing.is_none() {
            ui.same_line();
            let _disabled = ui.begin_disabled(!can_accept);
            if widget_abi::button(ui, "Apply", [64.0, 28.0])
                && let Some(request) = request
            {
                self.submitted = Some((request.clone(), true));
                actions.push(GuiShellAction::CreateMoveBody(request));
            }
        }
        ui.same_line();
        let close_label = if self.applied_once { "Done" } else { "Cancel" };
        let focused =
            ui.is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS);
        if widget_abi::button(ui, close_label, [72.0, 28.0])
            || (focused && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
        {
            self.close(actions);
        }
    }
}

fn entry_summary(index: usize, entry: &GuiMoveBodyEntry) -> String {
    let number = index + 1;
    match entry.kind {
        GuiMoveBodyEntryKind::FreeDrag => {
            format!("{number}. Free drag##move-entry-{index}")
        }
        GuiMoveBodyEntryKind::AlongRay => {
            let axis = entry
                .axis
                .as_ref()
                .map_or("No axis", GuiMoveBodyAxisRef::label);
            format!("{number}. Move along ray ({axis})##move-entry-{index}")
        }
        GuiMoveBodyEntryKind::RotateAboutLine => {
            let axis = entry
                .axis
                .as_ref()
                .map_or("No axis", GuiMoveBodyAxisRef::label);
            format!("{number}. Rotate about line ({axis})##move-entry-{index}")
        }
    }
}

fn text_input_row(ui: &Ui, label: &str, id: &str, value: &mut String) {
    crate::theme::property_label(ui, label);
    let _numeric = crate::ui_scale::numeric_font(ui);
    let _outline = ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.0));
    ui.input_text(id, value).build();
}

fn draw_axis_controls(
    ui: &Ui,
    label: &str,
    placeholder: &str,
    axis: &mut Option<GuiMoveBodyAxisRef>,
    reversed: &mut bool,
    armed: bool,
) -> bool {
    crate::theme::property_label(ui, label);
    let has_axis = axis.is_some();
    let pill_label = match axis.as_ref() {
        Some(selected) => format!("{}##move-axis-pill", selected.label()),
        None => format!("{placeholder}##move-axis-pill"),
    };
    let avail = ui.content_region_avail()[0];
    let clear_w = if has_axis { 46.0 } else { 0.0 };
    let pill_w = (avail - clear_w - if has_axis { 4.0 } else { 0.0 }).max(80.0);
    let mut arm_pick = false;
    if selector_pill(ui, &pill_label, has_axis, armed, [pill_w, 22.0]) {
        arm_pick = true;
    }
    if has_axis {
        ui.same_line_with_spacing(0.0, 4.0);
        if widget_abi::button(ui, "Clear##move-axis-clear", [clear_w, 22.0]) {
            *axis = None;
            arm_pick = true;
        }
    }
    let full_w = ui.content_region_avail()[0].max(168.0);
    let btn_w = ((full_w - 8.0) / 3.0).max(52.0);
    for (i, choice) in [
        GuiMoveBodyAxisRef::OriginX,
        GuiMoveBodyAxisRef::OriginY,
        GuiMoveBodyAxisRef::OriginZ,
    ]
    .into_iter()
    .enumerate()
    {
        if i > 0 {
            ui.same_line_with_spacing(0.0, 4.0);
        }
        let selected = axis.as_ref() == Some(&choice);
        let btn_label = format!("{}##move-origin-axis-{i}", choice.label());
        if widget_abi::toggle_button(ui, &btn_label, [btn_w, 22.0], selected) {
            *axis = Some(choice);
        }
    }
    let rev_label = if *reversed {
        "Reverse Direction (Flipped)##move-axis-reverse"
    } else {
        "Reverse Direction##move-axis-reverse"
    };
    if widget_abi::toggle_button(ui, rev_label, [full_w, 22.0], *reversed) {
        *reversed = !*reversed;
    }
    arm_pick
}

fn selector_pill(ui: &Ui, label: &str, populated: bool, active: bool, size: [f32; 2]) -> bool {
    let accent = if active {
        [0.18, 0.45, 0.78, 1.0]
    } else if populated {
        [0.20, 0.36, 0.28, 1.0]
    } else {
        [0.24, 0.26, 0.30, 1.0]
    };
    let _bg = ui.push_style_color(imgui::StyleColor::Button, accent);
    widget_abi::button(ui, label, size)
}
