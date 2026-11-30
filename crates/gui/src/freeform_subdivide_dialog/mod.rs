// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Subdivide (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformSubdivideAction, GuiFreeformSubdivideMode, GuiFreeformSubdividePick,
    GuiFreeformSubdividePreview, GuiFreeformSubdividePreviewState, GuiFreeformSubdivideRequest,
    MAX_SUBDIVIDE_COUNT,
};

const LABEL_COL_WIDTH: f32 = 84.0;

#[derive(Default)]
pub(crate) struct FreeformSubdivideDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    faces: Vec<usize>,
    width_text: String,
    length_text: String,
    mode: GuiFreeformSubdivideMode,
    consumed_pick_seq: u64,
    attempted: Option<GuiFreeformSubdivideRequest>,
    presets_shown: bool,
}

impl DockableWindow for FreeformSubdivideDialog {}

impl FreeformSubdivideDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Subdivide", &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        if self.faces.is_empty() {
            Some("Select freeform faces to subdivide")
        } else {
            Some("Adjust Width, Length, or Mode and click OK")
        }
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.faces.clear();
        self.width_text = "2".to_string();
        self.length_text = "2".to_string();
        self.mode = GuiFreeformSubdivideMode::Simple;
        self.consumed_pick_seq = state
            .freeform_subdivide_pick
            .as_ref()
            .map_or(0, |p| p.sequence);
        self.attempted = None;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
            GuiFreeformSubdivideAction::Open,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.faces.clear();
            self.attempted = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
                GuiFreeformSubdivideAction::Clear,
            )));
        }
    }

    fn close_after_commit(&mut self) {
        self.document = None;
        self.faces.clear();
        self.attempted = None;
        self.dock.set_open(false);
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
        self.consume_pick(state);
        let height = 250.0_f32.min((area.bottom - area.top) - 12.0).max(200.0);
        widget_abi::fit_viewport_properties(ui, "Subdivide", area, [276.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Subdivide", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Subdivide",
                "##freeform-subdivide-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_body(ui, state);
            let req = self.current_request(state);
            self.draw_footer(ui, state, req.as_ref(), actions);
        });
        if !open {
            self.close(actions);
            return;
        }
        if self.document.is_some() {
            let next_req = self.current_request(state);
            self.sync_preview(next_req, actions);
        }
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_subdivide_pick.as_ref() else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        if !self.faces.contains(&pick.face_index) {
            self.faces.push(pick.face_index);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformSubdivideRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        if self.faces.is_empty() {
            return None;
        }
        let width = parse_count(&self.width_text)?;
        let length = parse_count(&self.length_text)?;
        Some(GuiFreeformSubdivideRequest {
            document,
            generation,
            faces: self.faces.clone(),
            width,
            length,
            mode: self.mode,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformSubdivideRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
                GuiFreeformSubdivideAction::Preview(req),
            )));
        }
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState) {
        let faces_label = if self.faces.is_empty() {
            "Select Faces##ff-subdiv-faces".to_string()
        } else {
            format!("Faces ({})##ff-subdiv-faces", self.faces.len())
        };
        let avail = ui.content_region_avail()[0].max(120.0);
        let pill_color = if self.faces.is_empty() {
            ui.style_color(imgui::StyleColor::ButtonActive)
        } else {
            [0.24, 0.44, 0.66, 0.9]
        };
        {
            let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, pill_color);
            let _ = widget_abi::button(ui, &faces_label, [avail, 22.0]);
        }
        draw_count_row(ui, "Width", "##ff-subdiv-width", &mut self.width_text);
        draw_count_row(ui, "Length", "##ff-subdiv-length", &mut self.length_text);
        ui.text(format!("Mode: {}", self.mode.label()));
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        if toggle_button(
            ui,
            "Simple##ff-subdiv-simple",
            self.mode == GuiFreeformSubdivideMode::Simple,
            [half, 22.0],
        ) {
            self.mode = GuiFreeformSubdivideMode::Simple;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Exact##ff-subdiv-exact",
            self.mode == GuiFreeformSubdivideMode::Exact,
            [half, 22.0],
        ) {
            self.mode = GuiFreeformSubdivideMode::Exact;
        }
        if let Some(preview) = &state.freeform_subdivide_preview
            && let GuiFreeformSubdividePreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformSubdivideRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state.freeform_subdivide_preview.as_ref().is_some_and(|p| {
                p.request == *req && matches!(p.result, GuiFreeformSubdividePreview::Ready)
            })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
                    GuiFreeformSubdivideAction::Commit(req),
                )));
                self.close_after_commit();
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
            self.close(actions);
        }
    }
}

fn parse_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (1..=MAX_SUBDIVIDE_COUNT).contains(&val).then_some(val)
}

fn draw_count_row(ui: &Ui, label: &str, id: &str, value: &mut String) {
    let parsed = parse_count(value);
    let valid = parsed.is_some();
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let avail = ui.content_region_avail()[0].max(96.0);
    let step_w = 22.0;
    let field_w = (avail - step_w * 2.0 - 8.0).max(40.0);
    let err = crate::theme::error_accent(ui);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    ui.set_next_item_width(field_w);
    ui.input_text(id, value).build();
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("-{id}-dec"), [step_w, 22.0]) {
        let next = parsed.unwrap_or(2).saturating_sub(1).max(1);
        *value = next.to_string();
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("+{id}-inc"), [step_w, 22.0]) {
        let next = (parsed.unwrap_or(2) + 1).min(MAX_SUBDIVIDE_COUNT);
        *value = next.to_string();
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

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            document_generation: Some(3),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn opens_with_defaults_and_resets_on_reopen() {
        let mut dialog = FreeformSubdivideDialog::default();
        let mut state = freeform_state();
        let mut actions = Vec::new();
        dialog.open(&state, &mut actions);
        assert_eq!(dialog.width_text, "2");
        assert_eq!(dialog.length_text, "2");
        assert_eq!(dialog.mode, GuiFreeformSubdivideMode::Simple);
        assert!(dialog.current_request(&state).is_none());

        state.freeform_subdivide_pick = Some(GuiFreeformSubdividePick {
            document: 1,
            generation: 3,
            sequence: 1,
            face_index: 4,
        });
        dialog.consume_pick(&state);
        dialog.width_text = "3".to_string();
        dialog.mode = GuiFreeformSubdivideMode::Exact;
        let req = dialog.current_request(&state).expect("expected request");
        assert_eq!(req.faces, vec![4]);
        assert_eq!(req.width, 3);
        assert_eq!(req.length, 2);
        assert_eq!(req.mode, GuiFreeformSubdivideMode::Exact);

        dialog.open(&state, &mut actions);
        assert_eq!(dialog.width_text, "2");
        assert_eq!(dialog.length_text, "2");
        assert_eq!(dialog.mode, GuiFreeformSubdivideMode::Simple);
        assert!(dialog.faces.is_empty());
    }

    #[test]
    fn action_enablement_requires_freeform_and_ready_preview_for_commit() {
        let mut state = freeform_state();
        assert!(GuiFreeformSubdivideAction::Open.enabled(&state));
        let req = GuiFreeformSubdivideRequest {
            document: 1,
            generation: 3,
            faces: vec![0],
            width: 3,
            length: 2,
            mode: GuiFreeformSubdivideMode::Exact,
        };
        assert!(GuiFreeformSubdivideAction::Preview(req.clone()).enabled(&state));
        assert!(!GuiFreeformSubdivideAction::Commit(req.clone()).enabled(&state));

        state.freeform_subdivide_preview = Some(GuiFreeformSubdividePreviewState {
            request: req.clone(),
            result: GuiFreeformSubdividePreview::Ready,
        });
        assert!(GuiFreeformSubdivideAction::Commit(req).enabled(&state));

        state.authoring = GuiAuthoringContext::Part;
        assert!(!GuiFreeformSubdivideAction::Open.enabled(&state));
    }
}
