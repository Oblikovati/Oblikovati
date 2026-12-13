// SPDX-License-Identifier: GPL-2.0-only
//! Pick certified regions or closed loops for an Extrude draft, including after Clear or Apply.
use super::{ExtrudeDialog, GuiCommandState, GuiShellAction};
use crate::{GuiExtrudeProfileHover, GuiExtrudeProfilePick};
use imgui::Ui;

const LOOP_STATUS_PROMPT: &str = "Click to add regions within the loop";
const REGION_STATUS_PROMPT: &str = "Select profile";

impl ExtrudeDialog {
    pub(super) fn open_requested_draft(&mut self, state: &GuiCommandState) {
        self.requested = false;
        let apply_more = std::mem::take(&mut self.start_without_sketch);
        let carried = self
            .submitted
            .take()
            .filter(|draft| apply_more && state.document == Some(draft.document));
        self.body_name.clear();
        self.commit_error = None;
        self.attempted = None;
        self.set_document(state.document);
        self.profile = 0;
        self.additional_profiles.clear();
        self.profile_pick_sketch = None;
        self.distance_editor = Default::default();
        self.edit_feature = None;
        if let Some(draft) = carried {
            self.sketch = None;
            if !self.release_sketch_on_apply {
                self.await_profile_pick(draft.sketch);
            }
            self.operation = draft
                .operation
                .or_else(|| super::output::default_operation(state));
            self.target_body = super::output::default_target_body(state, self.operation);
            self.reference.clear_picks();
        } else {
            self.initialize_fresh_draft(state);
        }
    }

    pub(super) fn sketch_choice(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let Some(browser) = state.browser.as_ref() else {
            return false;
        };
        let shown = browser
            .sketches
            .iter()
            .find(|row| Some(row.id) == self.sketch)
            .map_or("Choose a sketch", |row| row.name.as_str());
        crate::theme::property_label(ui, "Sketch");
        let Some(_list) = ui.begin_combo("##extrude-sketch", shown) else {
            return false;
        };
        let previous = self.sketch;
        for row in &browser.sketches {
            if ui
                .selectable_config(&row.name)
                .selected(Some(row.id) == self.sketch)
                .build()
            {
                self.sketch = Some(row.id);
            }
        }
        if self.sketch != previous {
            self.profile = 0;
            self.additional_profiles.clear();
            self.profile_pick_sketch = None;
            self.profile_pick_request = self.profile_pick_request.wrapping_add(1);
            return true;
        }
        false
    }

    pub(super) fn await_profile_pick(
        &mut self,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
    ) {
        self.sketch = None;
        self.profile = 0;
        self.additional_profiles.clear();
        self.profile_pick_sketch = Some(sketch);
        // A previous viewport response may still be in the owner snapshot at this generation.
        self.profile_pick_request = self.profile_pick_request.wrapping_add(1);
    }

    pub(crate) fn profile_pick_target(
        &self,
        state: &GuiCommandState,
    ) -> Option<GuiExtrudeProfilePick> {
        let document = self.document?;
        if self.edit_feature.is_some()
            || self.source_edit
            || self.reference.awaits_pick()
            || state.document != Some(document)
        {
            return None;
        }
        let browser = state.browser.as_ref()?;
        let sketch = self
            .profile_pick_sketch
            .or(self.sketch)
            .filter(|&id| {
                browser
                    .sketches
                    .iter()
                    .any(|row| row.id == id && row.visible)
            })
            .or_else(|| preferred_visible_sketch(browser))?;
        Some(GuiExtrudeProfilePick {
            request: self.profile_pick_request,
            document,
            generation: state.document_generation?,
            sketch,
        })
    }

    pub(crate) fn status_prompt(&self, state: &GuiCommandState) -> Option<&'static str> {
        self.distance_prompt()
            .or_else(|| self.profile_prompt(state))
    }

    pub(crate) fn finish_profile_picking(
        &self,
        ui: &Ui,
        request: &crate::GuiFrameRequest,
        actions: &mut [GuiShellAction],
    ) -> Option<GuiExtrudeProfilePick> {
        self.route_profile_pick(&request.commands, actions);
        self.draw_profile_hover_cue(ui, &request.commands, request.layout_scale());
        self.profile_pick_target(&request.commands)
    }

    pub(crate) fn profile_prompt(&self, state: &GuiCommandState) -> Option<&'static str> {
        let target = self.profile_pick_target(state)?;
        if let Some(hover) = active_hover(state, target)
            && hover.is_loop
        {
            return Some(LOOP_STATUS_PROMPT);
        }
        self.sketch.is_none().then_some(REGION_STATUS_PROMPT)
    }

    pub(crate) fn draw_profile_hover_cue(&self, ui: &Ui, state: &GuiCommandState, scale: [f32; 2]) {
        let Some(target) = self.profile_pick_target(state) else {
            return;
        };
        let Some(hover) = active_hover(state, target) else {
            return;
        };
        let has_unselected = self.sketch != Some(hover.sketch)
            || hover
                .regions
                .iter()
                .any(|&region| !self.has_selected_region(region));
        if !has_unselected || scale[0] <= 0. || scale[1] <= 0. {
            return;
        }
        let pos = [
            hover.pixel[0] as f32 / scale[0] + 14.,
            hover.pixel[1] as f32 / scale[1] + 14.,
        ];
        let badge = [16., 16.];
        let end = [pos[0] + badge[0], pos[1] + badge[1]];
        let list = ui.get_foreground_draw_list();
        list.add_rect(pos, end, [0.13, 0.77, 0.37, 0.92])
            .filled(true)
            .rounding(3.)
            .build();
        list.add_text([pos[0] + 4., pos[1] + 1.], [1., 1., 1., 1.], "+");
    }

    pub(crate) fn route_profile_pick(
        &self,
        state: &GuiCommandState,
        actions: &mut [GuiShellAction],
    ) {
        let Some(pick) = self.profile_pick_target(state) else {
            return;
        };
        for action in actions {
            if let GuiShellAction::ClickModel {
                extrude_profile, ..
            } = action
            {
                *extrude_profile = Some(pick);
            }
        }
    }

    pub(super) fn observe_profile_pick(&mut self, state: &GuiCommandState) {
        let Some(hit) = state.extrude_profile_pick.as_ref() else {
            return;
        };
        let Some(target) = self.profile_pick_target(state) else {
            return;
        };
        if !same_pick_request(target, hit.pick) || hit.regions.is_empty() {
            return;
        }
        // A hit is a single response, including a click on an already selected region.
        self.profile_pick_request = self.profile_pick_request.wrapping_add(1);
        if hit.toggle {
            for &region in &hit.regions {
                self.toggle_region(hit.pick.sketch, region);
            }
        } else {
            for &region in &hit.regions {
                self.add_region(hit.pick.sketch, region);
            }
        }
        self.commit_error = None;
    }

    fn has_selected_region(&self, region: i32) -> bool {
        self.sketch.is_some()
            && (self.profile == region || self.additional_profiles.contains(&i64::from(region)))
    }

    fn add_region(
        &mut self,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        region: i32,
    ) {
        if self.sketch != Some(sketch) {
            self.sketch = Some(sketch);
            self.profile = region;
            self.additional_profiles.clear();
            self.profile_pick_sketch = None;
        } else if self.profile != region && !self.additional_profiles.contains(&i64::from(region)) {
            self.additional_profiles.push(i64::from(region));
        }
    }

    fn toggle_region(
        &mut self,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        region: i32,
    ) {
        if self.sketch != Some(sketch) || !self.has_selected_region(region) {
            self.add_region(sketch, region);
            return;
        }
        if self.profile == region {
            if let Some(next) = self.additional_profiles.first().copied() {
                self.additional_profiles.remove(0);
                if let Ok(promoted) = i32::try_from(next) {
                    self.profile = promoted;
                }
            } else {
                self.await_profile_pick(sketch);
            }
            return;
        }
        self.additional_profiles
            .retain(|&index| index != i64::from(region));
    }
}

pub(super) fn preferred_initial_sketch(
    browser: &crate::GuiModelBrowser,
) -> Option<oblikovati_model::document_sketch::DocumentSketchId> {
    browser
        .selected_sketches
        .iter()
        .copied()
        .find(|&id| {
            browser
                .sketches
                .iter()
                .any(|row| row.id == id && row.visible)
        })
        .or_else(|| preferred_visible_sketch(browser))
        .or_else(|| browser.selected_sketches.first().copied())
        .or_else(|| browser.sketches.first().map(|row| row.id))
}

fn preferred_visible_sketch(
    browser: &crate::GuiModelBrowser,
) -> Option<oblikovati_model::document_sketch::DocumentSketchId> {
    browser
        .sketches
        .iter()
        .rev()
        .find(|row| row.visible && row.consumed_by.is_none())
        .or_else(|| browser.sketches.iter().rev().find(|row| row.visible))
        .map(|row| row.id)
}

fn same_pick_request(target: GuiExtrudeProfilePick, hit: GuiExtrudeProfilePick) -> bool {
    target.request == hit.request
        && target.document == hit.document
        && target.generation == hit.generation
}

fn active_hover(
    state: &GuiCommandState,
    target: GuiExtrudeProfilePick,
) -> Option<&GuiExtrudeProfileHover> {
    state.extrude_profile_hover.as_ref().filter(|hover| {
        hover.document == target.document
            && hover.generation == target.generation
            && !hover.regions.is_empty()
    })
}
