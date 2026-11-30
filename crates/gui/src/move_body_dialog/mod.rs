// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Move Bodies Properties panel supporting multi-entry move lists,
//! Apply/Done workflow, ray/rotation axis controls, and Edit Feature hydration (#3918).
mod controls;
pub(crate) mod types;

use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiMoveBodyRequest, GuiShellAction};
use imgui::Ui;
use oblikovati_api::wire::featureargs::{MoveBody, MoveBodyOp};
use oblikovati_model::feature::{FeatureId, work_axis::WorkAxisReference};
use types::{
    GuiMoveBodyAxisRef, GuiMoveBodyEntry, GuiMoveBodyEntryKind, GuiMoveBodyEntryOverlay,
    GuiMoveBodyPickKind, GuiMoveBodyPickTarget,
};

#[derive(Default)]
pub(crate) struct MoveBodyDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) body: Option<String>,
    pub(super) entries: Vec<GuiMoveBodyEntry>,
    pub(super) active_entry: usize,
    pub(super) pick_target: GuiMoveBodyPickTarget,
    pub(super) applied_once: bool,
    last_pick_seq: u64,
    attempted: Option<GuiMoveBodyRequest>,
    pub(super) submitted: Option<(GuiMoveBodyRequest, bool)>,
}

impl DockableWindow for MoveBodyDialog {}

impl MoveBodyDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Move Bodies", &self.dock)
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        editing: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.document = state.document;
        self.dock.set_open(self.document.is_some());
        self.editing = editing;
        self.applied_once = false;
        self.attempted = None;
        self.submitted = None;
        self.last_pick_seq = state.move_body_pick.as_ref().map_or(0, |pick| pick.seq);
        if let Some(feature_id) = editing
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.move_body_edits.get(&feature_id))
        {
            self.body = Some(seed.body_key.clone());
            self.entries = if seed.entries.is_empty() {
                vec![GuiMoveBodyEntry::default_free_drag()]
            } else {
                seed.entries.clone()
            };
        } else {
            self.body = state.selected_body_key.clone();
            self.entries = vec![GuiMoveBodyEntry::default_free_drag()];
        }
        self.active_entry = 0;
        self.pick_target = GuiMoveBodyPickTarget::Bodies;
        if self.document.is_some() {
            actions.push(GuiShellAction::SetMoveBodyPickTarget(self.pick_target));
        }
    }

    pub(super) fn set_pick_target(
        &mut self,
        target: GuiMoveBodyPickTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.pick_target = target;
        actions.push(GuiShellAction::SetMoveBodyPickTarget(target));
    }

    pub(super) fn sync_pick_target_for_active(&mut self, actions: &mut Vec<GuiShellAction>) {
        let target = match self.entries.get(self.active_entry).map(|entry| entry.kind) {
            Some(GuiMoveBodyEntryKind::AlongRay | GuiMoveBodyEntryKind::RotateAboutLine) => {
                GuiMoveBodyPickTarget::Axis
            }
            _ => GuiMoveBodyPickTarget::Bodies,
        };
        self.set_pick_target(target, actions);
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::PreviewMoveBody(None));
        }
        self.editing = None;
        self.applied_once = false;
        self.attempted = None;
        self.submitted = None;
    }

    pub(crate) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document
                || !state.fillet_available
                || state.authoring != crate::GuiAuthoringContext::Part)
        {
            self.close(actions);
            return;
        }
        if let Some((request, keep_open)) = self.submitted.as_ref()
            && state
                .fillet_selection
                .as_ref()
                .is_none_or(|(generation, _)| *generation != request.generation)
        {
            if *keep_open {
                self.body = None;
                self.entries = vec![GuiMoveBodyEntry::default_free_drag()];
                self.active_entry = 0;
                self.applied_once = true;
                self.attempted = None;
                self.submitted = None;
                self.pick_target = GuiMoveBodyPickTarget::Bodies;
                actions.push(GuiShellAction::PreviewMoveBody(None));
                actions.push(GuiShellAction::SetMoveBodyPickTarget(
                    GuiMoveBodyPickTarget::Bodies,
                ));
            } else {
                self.close(actions);
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        picked_axis: Option<WorkAxisReference>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state, picked_axis);
        let height = 370.0;
        crate::widget_abi::fit_viewport_properties(ui, "Move Bodies", area, [310.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Move Bodies", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            self.draw_body_selector(ui, state, actions);
            ui.separator();
            self.draw_move_list(ui, actions);
            ui.separator();
            self.draw_active_entry(ui, actions);
            self.refresh_preview(state, actions);
            ui.separator();
            self.draw_footer(ui, state, actions);
        });
        if !open {
            self.close(actions);
        }
    }

    fn consume_picks(&mut self, state: &GuiCommandState, picked_axis: Option<WorkAxisReference>) {
        if let Some(pick) = state.move_body_pick.as_ref()
            && pick.seq > self.last_pick_seq
            && Some(pick.document) == self.document
        {
            self.last_pick_seq = pick.seq;
            match &pick.kind {
                GuiMoveBodyPickKind::Body { key } => {
                    self.body = Some(key.clone());
                }
                GuiMoveBodyPickKind::Axis(axis_ref) => {
                    if let Some(entry) = self.entries.get_mut(self.active_entry)
                        && matches!(
                            entry.kind,
                            GuiMoveBodyEntryKind::AlongRay | GuiMoveBodyEntryKind::RotateAboutLine
                        )
                    {
                        entry.axis = Some(axis_ref.clone());
                    }
                }
            }
        }
        if let Some(axis_ref) = picked_axis.and_then(GuiMoveBodyAxisRef::from_work_axis_ref)
            && let Some(entry) = self.entries.get_mut(self.active_entry)
            && matches!(
                entry.kind,
                GuiMoveBodyEntryKind::AlongRay | GuiMoveBodyEntryKind::RotateAboutLine
            )
        {
            entry.axis = Some(axis_ref);
        }
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiMoveBodyRequest> {
        if self.entries.is_empty() || !self.entries.iter().all(GuiMoveBodyEntry::is_complete) {
            return None;
        }
        let body = state
            .browser
            .as_ref()?
            .bodies
            .iter()
            .find(|body| Some(&body.key) == self.body.as_ref())?;
        let mut ops = Vec::with_capacity(self.entries.len());
        let mut entries_meta = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            ops.push(entry_to_wire_op(entry)?);
            entries_meta.push(GuiMoveBodyEntryOverlay {
                kind: entry.kind,
                axis: entry.axis.clone(),
                reversed: entry.reversed,
            });
        }
        Some(GuiMoveBodyRequest {
            document: self.document?,
            generation: state.fillet_selection.as_ref()?.0,
            feature: self.editing,
            body_key: key_bytes(&body.key)?,
            active_entry: self.active_entry,
            entries_meta,
            input: MoveBody {
                body_index: body.index,
                operations: Some(ops),
                ..Default::default()
            },
        })
    }

    fn refresh_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let request = self.request(state).filter(|request| {
            GuiShellAction::PreviewMoveBody(Some(request.clone())).dispatchable(state)
        });
        if request == self.attempted {
            return;
        }
        if self.attempted.is_some() {
            actions.push(GuiShellAction::PreviewMoveBody(None));
        }
        self.attempted = request.clone();
        if let Some(request) = request {
            actions.push(GuiShellAction::PreviewMoveBody(Some(request)));
        }
    }
}

fn entry_to_wire_op(entry: &GuiMoveBodyEntry) -> Option<MoveBodyOp> {
    match entry.kind {
        GuiMoveBodyEntryKind::FreeDrag => Some(MoveBodyOp {
            type_: "freeDrag".into(),
            x: entry.x.clone(),
            y: entry.y.clone(),
            z: entry.z.clone(),
            ..Default::default()
        }),
        GuiMoveBodyEntryKind::AlongRay => {
            let dir = axis_direction(entry.axis.as_ref()?, entry.reversed);
            Some(MoveBodyOp {
                type_: "alongRay".into(),
                dir: Some(dir.to_vec()),
                dist: entry.offset.clone(),
                ..Default::default()
            })
        }
        GuiMoveBodyEntryKind::RotateAboutLine => {
            let dir = axis_direction(entry.axis.as_ref()?, entry.reversed);
            Some(MoveBodyOp {
                type_: "rotateAboutLine".into(),
                point: Some(vec![0.0, 0.0, 0.0]),
                dir: Some(dir.to_vec()),
                angle: entry.angle.clone(),
                ..Default::default()
            })
        }
    }
}

fn axis_direction(axis: &GuiMoveBodyAxisRef, reversed: bool) -> [f64; 3] {
    let base = axis.origin_direction().unwrap_or([1.0, 0.0, 0.0]);
    if reversed {
        [-base[0], -base[1], -base[2]]
    } else {
        base
    }
}

pub(crate) fn key_bytes(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|text| u8::from_str_radix(text, 16).ok())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state(selected_body: Option<&str>) -> GuiCommandState {
        let browser = crate::GuiModelBrowser {
            bodies: vec![crate::GuiBrowserBody {
                name: "Solid1".into(),
                feature: FeatureId(1),
                key: "00af".into(),
                index: 0,
                visible: true,
                faces: 6,
                appearance: String::new(),
                physical: None,
            }],
            ..Default::default()
        };
        GuiCommandState {
            document: Some(7),
            authoring: crate::GuiAuthoringContext::Part,
            fillet_available: true,
            fillet_selection: Some((3, Vec::new())),
            browser: Some(browser),
            selected_body_key: selected_body.map(str::to_owned),
            ..Default::default()
        }
    }

    #[test]
    fn body_keys_require_complete_hexadecimal_pairs() {
        assert_eq!(key_bytes("00aF"), Some(vec![0, 175]));
        assert_eq!(key_bytes("0"), None);
        assert_eq!(key_bytes("zz"), None);
    }

    #[test]
    fn closing_an_open_dialog_cancels_its_preview() {
        let state = sample_state(None);
        let mut dialog = MoveBodyDialog::default();
        let mut actions = Vec::new();
        dialog.open(&state, None, &mut actions);
        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(actions, vec![GuiShellAction::PreviewMoveBody(None)]);
    }

    #[test]
    fn unselected_body_and_incomplete_ray_disable_request() {
        let state = sample_state(None);
        let mut dialog = MoveBodyDialog::default();
        let mut actions = Vec::new();
        dialog.open(&state, None, &mut actions);
        assert!(dialog.request(&state).is_none());
        dialog.body = Some("00af".into());
        assert!(dialog.request(&state).is_some());
        let mut ray = GuiMoveBodyEntry::default_free_drag();
        ray.kind = GuiMoveBodyEntryKind::AlongRay;
        ray.offset = "10 mm".into();
        dialog.entries.push(ray);
        assert!(dialog.request(&state).is_none());
        dialog.entries[1].axis = Some(GuiMoveBodyAxisRef::OriginX);
        dialog.entries[1].reversed = true;
        let req = dialog.request(&state).unwrap();
        let ops = req.input.operations.as_ref().unwrap();
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[1].dir, Some(vec![-1.0, 0.0, 0.0]));
    }

    #[test]
    fn apply_keeps_dialog_open_resets_selection_and_shows_done() {
        let mut state = sample_state(Some("00af"));
        let mut dialog = MoveBodyDialog::default();
        let mut actions = Vec::new();
        dialog.open(&state, None, &mut actions);
        let req = dialog.request(&state).unwrap();
        dialog.submitted = Some((req, true));
        state.fillet_selection = Some((4, Vec::new()));
        actions.clear();
        dialog.sync_before_docking(&state, &mut actions);
        assert!(dialog.document.is_some());
        assert!(dialog.body.is_none());
        assert!(dialog.applied_once);
    }
}
