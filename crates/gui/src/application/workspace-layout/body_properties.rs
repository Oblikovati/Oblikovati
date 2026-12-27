// SPDX-License-Identifier: GPL-2.0-only
//! The Body Properties dialog: a body's physical values on request, and its appearance override.
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiBrowserBody, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_foundation::DatumFeatureId as FeatureId;

const TITLE: &str = "Body Properties";
const SIZE: [f32; 2] = [520., 340.];
const SIDE_MARGIN: f32 = 20.;
const TOP_MARGIN: f32 = 180.;
const NOT_CALCULATED: &str = "N/A";
/// The selector's row for a body with no appearance of its own.
pub(crate) const AS_PART: &str = "As Part";

/// A body's calculated values, as the dialog shows them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiBodyPhysical {
    pub mass: String,
    pub area: String,
    pub volume: String,
    pub center: [String; 3],
}
/// One appearance available to a selector.
pub type GuiAppearanceChoice = crate::GuiAssetChoice;
#[derive(Default, Debug)]
pub(crate) struct BodyPropertiesDialog {
    opening: bool,
    body: Option<FeatureId>,
    /// A choice OK has not applied yet; closing any other way forgets it.
    pending: Option<String>,
    document: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
}
impl DockableWindow for BodyPropertiesDialog {}
impl BodyPropertiesDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Body Properties", &self.dock_state)
    }
    fn set_document(&mut self, document: Option<u64>) {
        self.document = document;
        self.dock_state.set_open(document.is_some());
    }
    /// Open for one body; example: from its browser row's menu.
    pub(crate) fn request(&mut self, body: FeatureId) {
        self.opening = true;
        self.body = Some(body);
        self.pending = None;
    }
    /// A frame must follow so the dialog opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.opening
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState, suspended: bool) {
        let missing_body = state.browser.as_ref().is_some_and(|browser| {
            self.body
                .is_some_and(|id| !browser.bodies.iter().any(|body| body.feature == id))
        });
        if !self.opening
            && self.document.is_some()
            && (self.document != state.document || missing_body)
        {
            self.body = None;
            self.pending = None;
            self.set_document(None);
        }
        self.dock_state.set_suspended(suspended);
    }
    /// Draw while its body exists; example: inside the browser panel, each frame.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(body) = self.active_body(state, browser) else {
            return;
        };
        let document = state.document.unwrap_or(0);
        if !self.draw_body_window(ui, body, browser, document, actions) {
            self.clear();
        }
    }

    fn clear(&mut self) {
        self.body = None;
        self.pending = None;
        self.set_document(None);
    }

    fn active_body<'a>(
        &mut self,
        state: &GuiCommandState,
        browser: &'a GuiModelBrowser,
    ) -> Option<&'a GuiBrowserBody> {
        if std::mem::take(&mut self.opening) {
            self.set_document(state.document);
        }
        if self.document.is_none() || self.document != state.document {
            self.clear();
            return None;
        }
        let body = self
            .body
            .and_then(|id| browser.bodies.iter().find(|b| b.feature == id));
        if body.is_none() {
            self.set_document(None);
        }
        body
    }

    fn draw_body_window(
        &mut self,
        ui: &Ui,
        body: &GuiBrowserBody,
        browser: &GuiModelBrowser,
        document: u64,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        // To one side: the chosen solid stays in view behind it, near the middle of the window.
        let x = (ui.io().display_size[0] - SIZE[0] - SIDE_MARGIN).max(0.);
        Self::fit_dockable(ui, TITLE, [x, TOP_MARGIN], SIZE);
        let (mut open, mut closed) = (true, false);
        Self::dockable_window(ui, TITLE, &mut open).build(|| {
            closed = self.draw_body_contents(ui, body, browser, document, actions);
        });
        open && !closed
    }

    fn draw_body_contents(
        &mut self,
        ui: &Ui,
        body: &GuiBrowserBody,
        browser: &GuiModelBrowser,
        document: u64,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        self.identity_row(ui, body, document, actions);
        physical_rows(ui, body);
        self.appearance_row(ui, body, browser);
        muted_checkbox(ui);
        ui.separator();
        self.end_buttons(ui, body, document, actions)
    }
    fn identity_row(
        &self,
        ui: &Ui,
        body: &GuiBrowserBody,
        document: u64,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.plain_text(&body.name);
        ui.same_line();
        if crate::widget_abi::button(ui, "Update", [0.; 2]) {
            actions.push(GuiShellAction::UpdateBodyProperties {
                document,
                body: body.index,
            });
        }
    }
    fn chosen_appearance(&self, body: &GuiBrowserBody) -> String {
        self.pending
            .clone()
            .unwrap_or_else(|| body.appearance.clone())
    }
    fn appearance_row(&mut self, ui: &Ui, body: &GuiBrowserBody, browser: &GuiModelBrowser) {
        let chosen = self.chosen_appearance(body);
        let preview = appearance_preview(&browser.appearances, &chosen);
        let Some(_list) = ui.drop_list("Body Appearance", preview).open() else {
            return;
        };
        if ui
            .choice_row_config(AS_PART)
            .selected(chosen.is_empty())
            .build()
        {
            self.pending = Some(String::new());
        }
        for choice in &browser.appearances {
            if ui
                .choice_row_config(&choice.name)
                .selected(choice.id == chosen)
                .build()
            {
                self.pending = Some(choice.id.clone());
            }
        }
    }
    fn end_buttons(
        &mut self,
        ui: &Ui,
        body: &GuiBrowserBody,
        document: u64,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        if crate::widget_abi::button(ui, "OK", [80., 0.]) {
            if let Some(appearance) = self.pending.take() {
                actions.push(set_appearance_action(document, &body.key, appearance));
            }
            return true;
        }
        ui.same_line();
        crate::widget_abi::button(ui, "Cancel", [80., 0.])
            || ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape)
    }
}

fn appearance_preview<'a>(choices: &'a [GuiAppearanceChoice], chosen: &str) -> &'a str {
    choices
        .iter()
        .find(|c| c.id == chosen)
        .map_or(AS_PART, |c| c.name.as_str())
}

fn set_appearance_action(document: u64, key: &str, appearance: String) -> GuiShellAction {
    GuiShellAction::SetBodyAppearance {
        document,
        key: key.to_owned(),
        appearance,
    }
}
fn physical_rows(ui: &Ui, body: &GuiBrowserBody) {
    let shown = |pick: fn(&GuiBodyPhysical) -> &str| {
        body.physical
            .as_ref()
            .map_or(NOT_CALCULATED, pick)
            .to_owned()
    };
    ui.plain_text("General Properties");
    ui.plain_text(format!("Mass: {}", shown(|row| &row.mass)));
    ui.plain_text(format!("Area: {}", shown(|row| &row.area)));
    ui.plain_text(format!("Volume: {}", shown(|row| &row.volume)));
    ui.plain_text(format!("X: {}", shown(|row| &row.center[0])));
    ui.plain_text(format!("Y: {}", shown(|row| &row.center[1])));
    ui.plain_text(format!("Z: {}", shown(|row| &row.center[2])));
}
/// Listed as observed; this build keeps no overrides for it to clear.
fn muted_checkbox(ui: &Ui) {
    let _muted = ui.begin_disabled(true);
    let mut unchecked = false;
    ui.check_row("Clear All Overrides", &mut unchecked);
}

#[cfg(test)]
mod tests {
    #[test]
    fn deleted_body_closes_nested_window_before_docking() {
        let mut dialog = BodyPropertiesDialog {
            body: Some(FeatureId(1)),
            ..Default::default()
        };
        dialog.set_document(Some(1));
        let state = GuiCommandState {
            document: Some(1),
            browser: Some(GuiModelBrowser::default()),
            ..Default::default()
        };
        dialog.sync_before_docking(&state, false);
        assert!(dialog.body.is_none());
        assert!(!dialog.dock_state.is_requested());
    }
    #[test]
    fn document_change_closes_nested_window_before_docking() {
        let mut dialog = BodyPropertiesDialog {
            body: Some(FeatureId(1)),
            ..Default::default()
        };
        dialog.set_document(Some(1));
        dialog.sync_before_docking(
            &GuiCommandState {
                document: Some(2),
                ..Default::default()
            },
            false,
        );
        assert!(dialog.body.is_none());
        assert!(!dialog.dock_state.is_requested());
    }

    use super::*;
    fn body() -> GuiBrowserBody {
        GuiBrowserBody {
            name: "Solid1".into(),
            feature: FeatureId(1),
            key: "ab".into(),
            index: 0,
            visible: true,
            faces: 6,
            appearance: "black".into(),
            physical: None,
        }
    }
    #[test]
    fn a_pending_choice_outranks_the_stored_one_until_the_dialog_reopens() {
        let mut dialog = BodyPropertiesDialog::default();
        dialog.request(FeatureId(1));
        assert_eq!(dialog.chosen_appearance(&body()), "black");
        dialog.pending = Some(String::new());
        assert_eq!(dialog.chosen_appearance(&body()), "");
        dialog.request(FeatureId(1));
        assert_eq!(dialog.chosen_appearance(&body()), "black");
    }
}
