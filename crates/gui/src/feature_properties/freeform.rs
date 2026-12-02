// SPDX-License-Identifier: GPL-2.0-only
//! Shared dockable panel shell and control helpers for Freeform dialogs.

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::freeform_box_dialog::parse_length_cm;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::work_plane::WorkPlaneReference;

pub(crate) const FREEFORM_LABEL_COL_WIDTH: f32 = 96.0;

pub(crate) struct FreeformDialogShell<Req> {
    pub(crate) dock: DockableState,
    pub(crate) document: Option<u64>,
    pub(crate) presets_shown: bool,
    pub(crate) attempted: Option<Req>,
    pub(crate) consumed_pick_seq: u64,
}

impl<Req> Default for FreeformDialogShell<Req> {
    fn default() -> Self {
        Self {
            dock: DockableState::default(),
            document: None,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl<Req> FreeformDialogShell<Req> {
    pub(crate) fn register<W: DockableWindow + 'static>(
        &self,
        registry: &mut DockRegistry,
        title: &str,
    ) -> Result<(), String> {
        registry.register::<W>(title, &self.dock)
    }

    pub(crate) fn begin_open(&mut self, document: Option<u64>, pick_seq: u64) {
        self.document = document;
        self.attempted = None;
        self.consumed_pick_seq = pick_seq;
        self.dock.set_open(true);
    }

    pub(crate) fn close_after_commit(&mut self) {
        self.document = None;
        self.dock.set_open(false);
        self.attempted = None;
    }
}

#[derive(Default)]
pub(crate) struct FreeformPlanePlacement {
    pub(crate) plane: Option<WorkPlaneReference>,
    pub(crate) plane_label: String,
    pub(crate) center_cm: Option<[f64; 2]>,
}

impl FreeformPlanePlacement {
    pub(crate) fn consume_pick(
        &mut self,
        document: Option<u64>,
        pick_document: u64,
        pick_sequence: u64,
        consumed_pick_seq: &mut u64,
        pick_plane: Option<&(WorkPlaneReference, String)>,
        pick_center: Option<[f64; 2]>,
    ) -> bool {
        if pick_document != document.unwrap_or(0) || pick_sequence <= *consumed_pick_seq {
            return false;
        }
        *consumed_pick_seq = pick_sequence;
        let mut advance_to_center = false;
        if let Some((picked_plane, label)) = pick_plane {
            self.plane = Some(picked_plane.clone());
            self.plane_label = label.clone();
            if self.center_cm.is_none() {
                advance_to_center = true;
            }
        }
        if let Some(center) = pick_center {
            self.center_cm = Some(center);
        }
        advance_to_center
    }

    pub(crate) fn draw(
        &self,
        ui: &Ui,
        id_prefix: &str,
        plane_active: bool,
        center_active: bool,
    ) -> (bool, bool) {
        draw_plane_center_placement(
            ui,
            id_prefix,
            self.plane.is_some(),
            &self.plane_label,
            self.center_cm.is_some(),
            plane_active,
            center_active,
        )
    }
}

pub(crate) trait FreeformPanelDialog: DockableWindow + Sized {
    type Request: Clone + PartialEq;

    const TITLE: &'static str;
    const ADV_POPUP_ID: &'static str;
    const SIZE: (f32, f32, f32);
    const ALLOW_PART: bool = true;

    fn shell(&self) -> &FreeformDialogShell<Self::Request>;
    fn shell_mut(&mut self) -> &mut FreeformDialogShell<Self::Request>;
    fn clear_action(&self) -> GuiShellAction;
    fn clear_preview_action(&self) -> Option<GuiShellAction> {
        None
    }
    fn preview_action(&self, req: Self::Request) -> GuiShellAction;
    fn commit_action(&self, req: Self::Request) -> GuiShellAction;
    fn extra_context_valid(&self, _state: &GuiCommandState) -> bool {
        true
    }
    fn consume_pick(&mut self, state: &GuiCommandState);
    fn current_request(&self, state: &GuiCommandState) -> Option<Self::Request>;
    fn is_preview_ready(&self, state: &GuiCommandState, req: &Self::Request) -> bool;
    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>);
    fn on_close(&mut self) {}
}

pub(crate) fn close_freeform_dialog<D: FreeformPanelDialog>(
    dialog: &mut D,
    actions: &mut Vec<GuiShellAction>,
) {
    if dialog.shell_mut().document.take().is_some() {
        dialog.shell_mut().dock.set_open(false);
        dialog.shell_mut().attempted = None;
        dialog.on_close();
        actions.push(dialog.clear_action());
    }
}

pub(crate) fn run_freeform_panel<D: FreeformPanelDialog>(
    dialog: &mut D,
    ui: &Ui,
    state: &GuiCommandState,
    ctx: (WorkspaceArea, &GuiRibbonIcons),
    actions: &mut Vec<GuiShellAction>,
) {
    let document = dialog.shell().document;
    if document.is_none() {
        return;
    }
    let valid_ctx = if D::ALLOW_PART {
        matches_part_or_freeform(document, state)
    } else {
        matches_freeform_only(document, state)
    } && dialog.extra_context_valid(state);
    if !valid_ctx {
        close_freeform_dialog(dialog, actions);
        return;
    }
    dialog.consume_pick(state);
    let mut presets_shown = dialog.shell().presets_shown;
    let open = draw_freeform_panel::<D>(
        ui,
        D::TITLE,
        D::ADV_POPUP_ID,
        ctx,
        D::SIZE,
        &mut presets_shown,
        |ui| {
            dialog.draw_body(ui, state, actions);
            let footer_request = dialog.current_request(state);
            let ready = footer_request
                .as_ref()
                .is_some_and(|req| dialog.is_preview_ready(state, req));
            let (ok, cancel) = draw_ok_cancel_footer(ui, ready);
            if ok && let Some(req) = footer_request {
                actions.push(dialog.commit_action(req));
                dialog.shell_mut().close_after_commit();
                dialog.on_close();
            }
            if cancel {
                close_freeform_dialog(dialog, actions);
            }
        },
    );
    dialog.shell_mut().presets_shown = presets_shown;
    if !open {
        close_freeform_dialog(dialog, actions);
        return;
    }
    if dialog.shell().document.is_some() {
        let next_request = dialog.current_request(state);
        if next_request != dialog.shell().attempted {
            dialog.shell_mut().attempted = next_request.clone();
            if let Some(req) = next_request {
                actions.push(dialog.preview_action(req));
            } else if let Some(clear_preview) = dialog.clear_preview_action() {
                actions.push(clear_preview);
            }
        }
    }
}

pub(crate) fn allows_part_or_freeform(state: &GuiCommandState) -> bool {
    state.document.is_some()
        && matches!(
            state.authoring,
            GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
        )
}

pub(crate) fn part_or_freeform_feature_ready(state: &GuiCommandState) -> bool {
    allows_part_or_freeform(state)
        && !state.transaction_open
        && state.certified_part_feature_available
}

pub(crate) fn matches_doc_gen(state: &GuiCommandState, document: u64, generation: u64) -> bool {
    state.document == Some(document) && state.document_generation == Some(generation)
}

pub(crate) fn matches_part_or_freeform(document: Option<u64>, state: &GuiCommandState) -> bool {
    document == state.document
        && matches!(
            state.authoring,
            GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
        )
}

pub(crate) fn matches_freeform_only(document: Option<u64>, state: &GuiCommandState) -> bool {
    document == state.document && state.authoring == GuiAuthoringContext::Freeform
}

pub(crate) fn draw_freeform_panel<W: DockableWindow>(
    ui: &Ui,
    title: &str,
    adv_popup_id: &str,
    (area, icons): (WorkspaceArea, &GuiRibbonIcons),
    (width, max_h, min_h): (f32, f32, f32),
    presets_shown: &mut bool,
    body: impl FnOnce(&Ui),
) -> bool {
    let height = max_h.min((area.bottom - area.top) - 12.0).max(min_h);
    widget_abi::fit_viewport_properties(ui, title, area, [width, height]);
    let _border = crate::theme::property_window_border(ui);
    let mut open = true;
    W::dockable_window(ui, title, &mut open).build(|| {
        crate::theme::floating_property_shadow(ui);
        draw_properties_header(ui, icons, title, adv_popup_id, presets_shown, None, |_| {});
        ui.separator();
        body(ui);
    });
    open
}

pub(crate) fn draw_failed_preview(ui: &Ui, message: Option<&str>) {
    if let Some(msg) = message {
        ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
    }
}

pub(crate) fn selector_pill(
    ui: &Ui,
    label: &str,
    populated: bool,
    active: bool,
    size: [f32; 2],
) -> bool {
    let color = if active {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else if populated {
        [0.24, 0.44, 0.66, 0.9]
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

pub(crate) fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = if selected {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

pub(crate) fn draw_two_way_toggle(
    ui: &Ui,
    left: (&str, bool),
    right: (&str, bool),
) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
    let left_clicked = toggle_button(ui, left.0, left.1, [btn_w, 22.0]);
    ui.same_line_with_spacing(0.0, 4.0);
    let right_clicked = toggle_button(ui, right.0, right.1, [btn_w, 22.0]);
    (left_clicked, right_clicked)
}

pub(crate) fn draw_plane_center_placement(
    ui: &Ui,
    id_prefix: &str,
    plane_set: bool,
    plane_label: &str,
    center_set: bool,
    plane_active: bool,
    center_active: bool,
) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let half = ((avail - 4.0) * 0.5).floor().max(56.0);
    let plane_caption = if plane_set {
        format!("{plane_label}##{id_prefix}-plane")
    } else {
        format!("Select Plane##{id_prefix}-plane")
    };
    let mut clicked_plane = false;
    if selector_pill(ui, &plane_caption, plane_set, plane_active, [half, 22.0]) {
        widget_abi::release_keyboard_focus(ui);
        clicked_plane = true;
    }
    ui.same_line_with_spacing(0.0, 4.0);
    let center_caption = if center_set {
        format!("Center Set##{id_prefix}-center")
    } else {
        format!("Select Center##{id_prefix}-center")
    };
    let mut clicked_center = false;
    if selector_pill(ui, &center_caption, center_set, center_active, [half, 22.0]) {
        widget_abi::release_keyboard_focus(ui);
        clicked_center = true;
    }
    (clicked_plane, clicked_center)
}

pub(crate) fn draw_length_row(
    ui: &Ui,
    label: &str,
    id: &str,
    value: &mut String,
    label_col_width: f32,
) {
    let valid = parse_length_cm(value).is_some();
    let err = crate::theme::error_accent(ui);
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(label_col_width);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    let _b = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err));
    ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
    ui.input_text(id, value).build();
}

pub(crate) fn draw_count_row(
    ui: &Ui,
    label: &str,
    id: &str,
    value: &mut String,
    parsed: Option<u32>,
    (fallback, min, max): (u32, u32, u32),
    label_col_width: f32,
) {
    let valid = parsed.is_some();
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(label_col_width);
    let avail = ui.content_region_avail()[0].max(96.0);
    let step_w = 22.0;
    let field_w = (avail - step_w * 2.0 - 8.0).max(40.0);
    let err = crate::theme::error_accent(ui);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    ui.set_next_item_width(field_w);
    ui.input_text(id, value).build();
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("-{id}-dec"), [step_w, 22.0]) {
        let next = parsed.unwrap_or(fallback).saturating_sub(1).max(min);
        *value = next.to_string();
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("+{id}-inc"), [step_w, 22.0]) {
        let next = (parsed.unwrap_or(fallback) + 1).min(max);
        *value = next.to_string();
    }
}

pub(crate) fn draw_xyz_symmetry(ui: &Ui, x: &mut bool, y: &mut bool, z: &mut bool) {
    ui.checkbox("X Symmetry", x);
    ui.same_line_with_spacing(0.0, 6.0);
    ui.checkbox("Y Symmetry", y);
    ui.checkbox("Z Symmetry", z);
}

pub(crate) fn draw_ok_cancel_footer(ui: &Ui, ready: bool) -> (bool, bool) {
    ui.separator();
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let ok = {
        let _disabled = ui.begin_disabled(!ready);
        widget_abi::button(ui, "OK", [btn_w, 24.0])
    };
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [btn_w, 24.0]);
    (ok, cancel)
}

/// Draw a simple Freeform-only dockable panel with OK/Cancel footer.
/// Handles context mismatch, window close, OK commit, and Cancel automatically.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_simple_freeform_panel<W: DockableWindow>(
    ui: &Ui,
    state: &GuiCommandState,
    ctx: (WorkspaceArea, &GuiRibbonIcons),
    title: &str,
    adv_popup_id: &str,
    size: (f32, f32, f32),
    dock: &mut DockableState,
    document: &mut Option<u64>,
    presets_shown: &mut bool,
    actions: &mut Vec<GuiShellAction>,
    commit_action: GuiShellAction,
    cancel_action: GuiShellAction,
    draw_body: impl FnOnce(&Ui, &mut Vec<GuiShellAction>) -> bool,
) {
    if document.is_none() {
        return;
    }
    if !matches_freeform_only(*document, state) {
        if document.take().is_some() {
            dock.set_open(false);
            actions.push(cancel_action);
        }
        return;
    }
    let mut accepted = false;
    let mut cancelled = false;
    let open = draw_freeform_panel::<W>(ui, title, adv_popup_id, ctx, size, presets_shown, |ui| {
        let ok_enabled = draw_body(ui, actions);
        let (ok, cancel) = draw_ok_cancel_footer(ui, ok_enabled);
        accepted = ok;
        cancelled = cancel;
    });
    if accepted {
        *document = None;
        dock.set_open(false);
        actions.push(commit_action);
    } else if (cancelled || !open) && document.take().is_some() {
        dock.set_open(false);
        actions.push(cancel_action);
    }
}
