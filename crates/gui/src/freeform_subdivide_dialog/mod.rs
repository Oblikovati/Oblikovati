// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Subdivide (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::freeform::{
    FreeformDialogShell, FreeformPanelDialog, draw_count_row, draw_failed_preview,
    draw_two_way_toggle, selector_pill,
};
use crate::feature_properties::freeform_macros::impl_freeform_shell_methods;
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformSubdivideAction, GuiFreeformSubdivideMode, GuiFreeformSubdividePick,
    GuiFreeformSubdividePreview, GuiFreeformSubdividePreviewState, GuiFreeformSubdivideRequest,
    MAX_SUBDIVIDE_COUNT,
};

const LABEL_COL_WIDTH: f32 = 84.0;

pub(crate) struct FreeformSubdivideDialog {
    shell: FreeformDialogShell<GuiFreeformSubdivideRequest>,
    faces: Vec<usize>,
    width_text: String,
    length_text: String,
    mode: GuiFreeformSubdivideMode,
}

impl Default for FreeformSubdivideDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            faces: Vec::new(),
            width_text: "2".to_string(),
            length_text: "2".to_string(),
            mode: GuiFreeformSubdivideMode::Simple,
        }
    }
}

impl DockableWindow for FreeformSubdivideDialog {}

impl FreeformPanelDialog for FreeformSubdivideDialog {
    type Request = GuiFreeformSubdivideRequest;
    const TITLE: &'static str = "Subdivide";
    const ADV_POPUP_ID: &'static str = "##freeform-subdivide-adv";
    const SIZE: (f32, f32, f32) = (276.0, 250.0, 200.0);
    const ALLOW_PART: bool = false;

    fn shell(&self) -> &FreeformDialogShell<Self::Request> {
        &self.shell
    }

    fn shell_mut(&mut self) -> &mut FreeformDialogShell<Self::Request> {
        &mut self.shell
    }

    fn clear_action(&self) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
            GuiFreeformSubdivideAction::Clear,
        ))
    }

    fn preview_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
            GuiFreeformSubdivideAction::Preview(req),
        ))
    }

    fn commit_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
            GuiFreeformSubdivideAction::Commit(req),
        ))
    }

    fn on_close(&mut self) {
        self.faces.clear();
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_subdivide_pick.as_ref() else {
            return;
        };
        if pick.document != self.shell.document.unwrap_or(0)
            || pick.sequence <= self.shell.consumed_pick_seq
        {
            return;
        }
        self.shell.consumed_pick_seq = pick.sequence;
        if !self.faces.contains(&pick.face_index) {
            self.faces.push(pick.face_index);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformSubdivideRequest> {
        if self.faces.is_empty() {
            return None;
        }
        Some(GuiFreeformSubdivideRequest {
            document: state.document?,
            generation: state.document_generation?,
            faces: self.faces.clone(),
            width: parse_count(&self.width_text)?,
            length: parse_count(&self.length_text)?,
            mode: self.mode,
        })
    }

    fn is_preview_ready(&self, state: &GuiCommandState, req: &Self::Request) -> bool {
        state.freeform_subdivide_preview.as_ref().is_some_and(|p| {
            p.request == *req && matches!(p.result, GuiFreeformSubdividePreview::Ready)
        })
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, _actions: &mut Vec<GuiShellAction>) {
        let faces_label = if self.faces.is_empty() {
            "Select Faces##ff-subdiv-faces".to_string()
        } else {
            format!("Faces ({})##ff-subdiv-faces", self.faces.len())
        };
        let avail = ui.content_region_avail()[0].max(120.0);
        let _ = selector_pill(
            ui,
            &faces_label,
            !self.faces.is_empty(),
            self.faces.is_empty(),
            [avail, 22.0],
        );
        let w_parsed = parse_count(&self.width_text);
        draw_count_row(
            ui,
            "Width",
            "##ff-subdiv-width",
            &mut self.width_text,
            w_parsed,
            (2, 1, MAX_SUBDIVIDE_COUNT),
            LABEL_COL_WIDTH,
        );
        let l_parsed = parse_count(&self.length_text);
        draw_count_row(
            ui,
            "Length",
            "##ff-subdiv-length",
            &mut self.length_text,
            l_parsed,
            (2, 1, MAX_SUBDIVIDE_COUNT),
            LABEL_COL_WIDTH,
        );
        ui.text(format!("Mode: {}", self.mode.label()));
        let (simple, exact) = draw_two_way_toggle(
            ui,
            (
                "Simple##ff-subdiv-simple",
                self.mode == GuiFreeformSubdivideMode::Simple,
            ),
            (
                "Exact##ff-subdiv-exact",
                self.mode == GuiFreeformSubdivideMode::Exact,
            ),
        );
        if simple {
            self.mode = GuiFreeformSubdivideMode::Simple;
        }
        if exact {
            self.mode = GuiFreeformSubdivideMode::Exact;
        }
        let failed = state
            .freeform_subdivide_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformSubdividePreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}

impl_freeform_shell_methods!(
    FreeformSubdivideDialog,
    freeform_subdivide_pick,
    GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
        GuiFreeformSubdivideAction::Open
    ))
);

impl FreeformSubdivideDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.shell.document?;
        if self.faces.is_empty() {
            Some("Select freeform faces to subdivide")
        } else {
            Some("Adjust Width, Length, or Mode and click OK")
        }
    }
}

fn parse_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (1..=MAX_SUBDIVIDE_COUNT).contains(&val).then_some(val)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GuiAuthoringContext;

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
