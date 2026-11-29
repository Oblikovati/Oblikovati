// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Mirror dialog for the Part Freeform environment (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::{StyleColor, Ui};
use oblikovati_model::feature::work_plane::WorkPlaneReference;
pub use types::{
    GuiFreeformMirrorAction, GuiFreeformMirrorPick, GuiFreeformMirrorPreview,
    GuiFreeformMirrorPreviewState, GuiFreeformMirrorRequest, GuiFreeformMirrorTarget,
};

const DIALOG_TITLE: &str = "Freeform Mirror";
const DEFAULT_TOLERANCE_TEXT: &str = "0.010 mm";
const PROMPT_BODY: &str = "Select a freeform body to mirror";
const PROMPT_PLANE: &str = "Select a mirror plane";

pub(crate) struct FreeformMirrorDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    target: GuiFreeformMirrorTarget,
    body_index: Option<usize>,
    body_label: String,
    plane: Option<WorkPlaneReference>,
    plane_label: String,
    weld: bool,
    weld_tolerance_text: String,
    last_pick_seq: u64,
    attempted: Option<GuiFreeformMirrorRequest>,
    presets_shown: bool,
}

impl Default for FreeformMirrorDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            target: GuiFreeformMirrorTarget::Body,
            body_index: None,
            body_label: String::new(),
            plane: None,
            plane_label: String::new(),
            weld: true,
            weld_tolerance_text: DEFAULT_TOLERANCE_TEXT.to_string(),
            last_pick_seq: 0,
            attempted: None,
            presets_shown: false,
        }
    }
}

impl DockableWindow for FreeformMirrorDialog {}

impl FreeformMirrorDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(DIALOG_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(match self.target {
            GuiFreeformMirrorTarget::Body => PROMPT_BODY,
            GuiFreeformMirrorTarget::MirrorPlane => PROMPT_PLANE,
        })
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.target = GuiFreeformMirrorTarget::Body;
        self.body_index = None;
        self.body_label.clear();
        self.plane = None;
        self.plane_label.clear();
        self.weld = true;
        self.weld_tolerance_text = DEFAULT_TOLERANCE_TEXT.to_string();
        self.attempted = None;
        self.last_pick_seq = state
            .freeform_mirror_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::Mirror(
            GuiFreeformMirrorAction::Open,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.reset_draft();
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Mirror(
                GuiFreeformMirrorAction::Clear,
            )));
        }
    }

    fn close_committed(&mut self) {
        self.document = None;
        self.reset_draft();
        self.dock.set_open(false);
    }

    fn reset_draft(&mut self) {
        self.target = GuiFreeformMirrorTarget::Body;
        self.body_index = None;
        self.body_label.clear();
        self.plane = None;
        self.plane_label.clear();
        self.attempted = None;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(document) = self.document else {
            return;
        };
        if state.document != Some(document) || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        if let Some(pick) = state.freeform_mirror_pick.as_ref()
            && pick.document == document
            && pick.sequence > self.last_pick_seq
        {
            self.last_pick_seq = pick.sequence;
            self.apply_pick(pick, actions);
        }
        self.request_preview_if_changed(state, actions);
    }

    fn apply_pick(&mut self, pick: &GuiFreeformMirrorPick, actions: &mut Vec<GuiShellAction>) {
        if let Some(body_index) = pick.body_index {
            self.body_index = Some(body_index);
            self.body_label = format!("Freeform Body {}", body_index + 1);
            self.target = GuiFreeformMirrorTarget::MirrorPlane;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Mirror(
                GuiFreeformMirrorAction::SetPickTarget(GuiFreeformMirrorTarget::MirrorPlane),
            )));
        }
        if let Some((plane_ref, label)) = pick.plane.as_ref() {
            self.plane = Some(plane_ref.clone());
            self.plane_label = label.clone();
        }
    }

    fn build_request(&self, state: &GuiCommandState) -> Option<GuiFreeformMirrorRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        let body_index = self.body_index?;
        let plane = self.plane.clone()?;
        let weld_tolerance_mm = if self.weld {
            parse_tolerance_mm(&self.weld_tolerance_text)?
        } else {
            0.0
        };
        Some(GuiFreeformMirrorRequest {
            document,
            generation,
            body_index,
            plane,
            weld: self.weld,
            weld_tolerance_mm,
        })
    }

    fn request_preview_if_changed(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(req) = self.build_request(state) else {
            return;
        };
        if self.attempted.as_ref() == Some(&req) {
            return;
        }
        self.attempted = Some(req.clone());
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::Mirror(
            GuiFreeformMirrorAction::Preview(Box::new(req)),
        )));
    }

    fn can_accept(&self, state: &GuiCommandState) -> Option<GuiFreeformMirrorRequest> {
        let req = self.build_request(state)?;
        let preview = state.freeform_mirror_preview.as_ref()?;
        (preview.request == req && matches!(preview.result, GuiFreeformMirrorPreview::Ready { .. }))
            .then_some(req)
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
        if state.document != self.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let height = 276.0_f32.min((area.bottom - area.top) - 12.0).max(220.0);
        widget_abi::fit_viewport_properties(ui, DIALOG_TITLE, area, [296.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut keep_open = true;
        let mut ok_clicked = false;
        let mut cancel_clicked = false;
        let ready_request = self.can_accept(state);
        Self::dockable_window(ui, DIALOG_TITLE, &mut keep_open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Mirror",
                "##freeform-mirror-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_selector_row(ui, GuiFreeformMirrorTarget::Body, actions);
            self.draw_selector_row(ui, GuiFreeformMirrorTarget::MirrorPlane, actions);
            ui.separator();
            self.draw_weld_controls(ui);
            if let Some(preview) = state.freeform_mirror_preview.as_ref()
                && let GuiFreeformMirrorPreview::Failed(cause) = &preview.result
            {
                ui.text_wrapped(cause);
            }
            ui.separator();
            let (ok, cancel) = draw_footer(ui, ready_request.is_some());
            ok_clicked = ok;
            cancel_clicked = cancel;
        });
        if ok_clicked && let Some(req) = ready_request {
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Mirror(
                GuiFreeformMirrorAction::Commit(Box::new(req)),
            )));
            self.close_committed();
        } else if cancel_clicked || !keep_open {
            widget_abi::release_keyboard_focus(ui);
            self.close(actions);
        }
    }

    fn draw_selector_row(
        &mut self,
        ui: &Ui,
        slot: GuiFreeformMirrorTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (title, selected, placeholder, id) = match slot {
            GuiFreeformMirrorTarget::Body => (
                "Body",
                (!self.body_label.is_empty()).then_some(self.body_label.as_str()),
                "Select Body",
                "ff-mirror-body",
            ),
            GuiFreeformMirrorTarget::MirrorPlane => (
                "Mirror Plane",
                (!self.plane_label.is_empty()).then_some(self.plane_label.as_str()),
                "Select Mirror Plane",
                "ff-mirror-plane",
            ),
        };
        let active = self.target == slot;
        let caption = match selected {
            Some(label) if active => format!("{title}: {label} (Active)##{id}"),
            Some(label) => format!("{title}: {label}##{id}"),
            None if active => format!("{title}: {placeholder} (Active)##{id}"),
            None => format!("{title}: {placeholder}##{id}"),
        };
        let avail = ui.content_region_avail()[0].max(160.0);
        let color = active.then(|| {
            ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive))
        });
        if widget_abi::button(ui, &caption, [avail, 24.0]) {
            self.target = slot;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Mirror(
                GuiFreeformMirrorAction::SetPickTarget(slot),
            )));
        }
        drop(color);
    }

    fn draw_weld_controls(&mut self, ui: &Ui) {
        ui.checkbox("Weld##ff-mirror-weld", &mut self.weld);
        let disabled = ui.begin_disabled(!self.weld);
        ui.text("Weld Tolerance");
        let _width = ui.push_item_width(-1.0);
        ui.input_text("##ff-mirror-tol", &mut self.weld_tolerance_text)
            .build();
        drop(disabled);
    }
}

fn draw_footer(ui: &Ui, can_accept: bool) -> (bool, bool) {
    let disabled = ui.begin_disabled(!can_accept);
    let ok = widget_abi::button(ui, "OK##ff-mirror-ok", [88.0, 24.0]);
    drop(disabled);
    ui.same_line_with_spacing(0.0, 8.0);
    let cancel = widget_abi::button(ui, "Cancel##ff-mirror-cancel", [88.0, 24.0]);
    (ok && can_accept, cancel)
}

fn parse_tolerance_mm(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let numeric = trimmed
        .strip_suffix("mm")
        .or_else(|| trimmed.strip_suffix("MM"))
        .unwrap_or(trimmed)
        .trim()
        .replace(',', ".");
    let value: f64 = numeric.parse().ok()?;
    (value.is_finite() && value >= 0.0).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::work_plane::WorkPlaneOrigin;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            document_generation: Some(2),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..GuiCommandState::default()
        }
    }

    #[test]
    fn mirror_dialog_defaults_and_advances_body_to_plane_and_preview() {
        let mut dialog = FreeformMirrorDialog::default();
        let mut actions = Vec::new();
        let mut state = freeform_state();
        dialog.open(&state, &mut actions);
        assert_eq!(dialog.target, GuiFreeformMirrorTarget::Body);
        assert!(dialog.weld);
        assert_eq!(dialog.weld_tolerance_text, DEFAULT_TOLERANCE_TEXT);
        assert!(dialog.can_accept(&state).is_none());

        state.freeform_mirror_pick = Some(GuiFreeformMirrorPick {
            document: 1,
            generation: 2,
            sequence: 1,
            body_index: Some(0),
            plane: None,
        });
        dialog.synchronize(&state, &mut actions);
        assert_eq!(dialog.target, GuiFreeformMirrorTarget::MirrorPlane);
        assert_eq!(dialog.body_index, Some(0));
        assert!(dialog.can_accept(&state).is_none());

        let yz = WorkPlaneReference::Origin(WorkPlaneOrigin::YZ);
        state.freeform_mirror_pick = Some(GuiFreeformMirrorPick {
            document: 1,
            generation: 2,
            sequence: 2,
            body_index: None,
            plane: Some((yz.clone(), "YZ Plane".into())),
        });
        actions.clear();
        dialog.synchronize(&state, &mut actions);
        let expected_req = GuiFreeformMirrorRequest {
            document: 1,
            generation: 2,
            body_index: 0,
            plane: yz,
            weld: true,
            weld_tolerance_mm: 0.01,
        };
        assert!(
            actions.contains(&GuiShellAction::Freeform(GuiFreeformAction::Mirror(
                GuiFreeformMirrorAction::Preview(Box::new(expected_req.clone()))
            )))
        );

        state.freeform_mirror_preview = Some(GuiFreeformMirrorPreviewState {
            request: expected_req.clone(),
            result: GuiFreeformMirrorPreview::Ready {
                mirrored_triangles: 96,
            },
        });
        assert_eq!(dialog.can_accept(&state), Some(expected_req));

        dialog.weld = false;
        assert!(dialog.can_accept(&state).is_none());
        actions.clear();
        dialog.synchronize(&state, &mut actions);
        assert!(actions.iter().any(|a| matches!(
            a,
            GuiShellAction::Freeform(GuiFreeformAction::Mirror(
                GuiFreeformMirrorAction::Preview(req)
            )) if !req.weld
        )));
    }

    #[test]
    fn tolerance_parser_accepts_dot_and_comma_decimals() {
        assert_eq!(parse_tolerance_mm("0.010 mm"), Some(0.01));
        assert_eq!(parse_tolerance_mm("0,010 mm"), Some(0.01));
        assert_eq!(parse_tolerance_mm("-0.1 mm"), None);
    }
}
