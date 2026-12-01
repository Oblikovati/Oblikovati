// SPDX-License-Identifier: GPL-2.0-only
//! The Create Block draft belongs to the GUI until the user accepts it.
use crate::dockable_window::DockableWindow;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};

pub(crate) enum CreateBlockButton {
    Ribbon([f32; 2]),
    Flyout,
}

pub(crate) fn ribbon_button(
    ui: &Ui,
    state: &GuiCommandState,
    dialog: &mut CreateBlockDialog,
    actions: &mut Vec<GuiShellAction>,
    placement: CreateBlockButton,
    icons: &crate::icons::GuiRibbonIcons,
) {
    let disabled = ui.begin_disabled(!state.sketch_at_ready || state.transaction_open);
    let clicked = match placement {
        CreateBlockButton::Flyout => {
            icons.flyout_button(ui, "Create Block", crate::icons::IconGlyph::CreateBlock)
        }
        CreateBlockButton::Ribbon(size)
            if icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal =>
        {
            crate::widget_abi::button(ui, "Create Block", size)
        }
        CreateBlockButton::Ribbon(size) => icons.button(
            ui,
            "Create Block",
            crate::icons::IconGlyph::CreateBlock,
            size,
        ),
    };
    if clicked {
        dialog.open(state);
        actions.push(GuiShellAction::SelectBlockGeometry(true));
    }
    drop(disabled);
}

#[derive(Default)]
pub(crate) struct CreateBlockDialog {
    document: Option<u64>,
    name: String,
    description: String,
    visible: bool,
    pending: Option<(String, bool)>,
    dock_state: crate::dockable_lifecycle::DockableState,
}
impl DockableWindow for CreateBlockDialog {}
impl CreateBlockDialog {
    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        self.set_document(state.document);
        self.name = next_name(&state.sketch_block_names);
        self.description.clear();
        self.visible = false;
        self.pending = None;
    }
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Create Block", &self.dock_state)
    }
    fn set_document(&mut self, document: Option<u64>) {
        self.document = document;
        self.dock_state.set_open(document.is_some());
    }
    pub(crate) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document != state.document || state.authoring != GuiAuthoringContext::Sketch {
            if self.document.is_some() {
                actions.push(GuiShellAction::SelectBlockGeometry(false));
            }
            self.set_document(None);
        }
        self.finish_pending(state, actions);
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state, actions);
        if self.document.is_none() {
            return;
        }
        Self::fit_dockable(ui, "Create Block", [620., 260.], [390., 245.]);
        let mut open = true;
        Self::dockable_window(ui, "Create Block", &mut open).build(|| {
            self.fields(ui, state, actions);
            self.buttons(ui, state, actions);
        });
        self.failure_window(ui, state, actions);
        if !open && self.document.is_some() {
            self.set_document(None);
            actions.push(GuiShellAction::SelectBlockGeometry(false));
        }
    }
    fn fields(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let pick_insert = state.sketch_block.insertion_point_pick_active;
        ui.text("Geometry");
        ui.same_line();
        if crate::widget_abi::toggle_button(ui, "Select##block-geometry", [0., 0.], !pick_insert)
            && pick_insert
        {
            actions.push(GuiShellAction::SketchBlock(
                crate::GuiSketchBlockAction::SetPickMode {
                    insertion_point: false,
                },
            ));
        }
        ui.text("Insert Point");
        ui.same_line();
        if crate::widget_abi::toggle_button(ui, "Select##block-insertion", [0., 0.], pick_insert)
            && !pick_insert
        {
            actions.push(GuiShellAction::SketchBlock(
                crate::GuiSketchBlockAction::SetPickMode {
                    insertion_point: true,
                },
            ));
        }
        ui.checkbox("Visibility", &mut self.visible);
        ui.input_text("Block Name", &mut self.name).build();
        ui.input_text("Description", &mut self.description).build();
    }
    fn buttons(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let action = GuiShellAction::SketchBlock(crate::GuiSketchBlockAction::Create {
            name: self.name.clone(),
            description: self.description.clone(),
            insertion_point_visible: self.visible,
        });
        let enabled = self.pending.is_none()
            && state.sketch_block.create_failure.is_none()
            && action.dispatchable(state);
        let unavailable = ui.begin_disabled(!enabled);
        if ui.button("OK") && enabled {
            self.pending = Some((self.name.clone(), true));
            actions.push(action.clone());
        }
        ui.same_line();
        if ui.button("Apply") && enabled {
            self.pending = Some((self.name.clone(), false));
            actions.push(action);
        }
        drop(unavailable);
        ui.same_line();
        if ui.button("Cancel") || ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape)
        {
            self.set_document(None);
            actions.push(GuiShellAction::SelectBlockGeometry(false));
        }
    }
    fn failure_window(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(detail) = state.sketch_block.create_failure.as_deref() else {
            return;
        };
        let mut open = true;
        let mut dismissed = false;
        ui.window("Create Block Failure")
            .opened(&mut open)
            .size([420., 180.], imgui::Condition::FirstUseEver)
            .build(|| {
                ui.text_wrapped("Failed to create a block from sketch entities");
                if let Some(_tree) = ui.tree_node("Details") {
                    ui.text_wrapped(detail);
                }
                ui.separator();
                if ui.button("Cancel") {
                    dismissed = true;
                }
            });
        if !open || dismissed {
            self.name = next_name(&state.sketch_block_names);
            self.description.clear();
            self.visible = false;
            self.pending = None;
            actions.push(GuiShellAction::SketchBlock(
                crate::GuiSketchBlockAction::ResetCreateFailure,
            ));
        }
    }
    fn finish_pending(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some((name, close)) = self.pending.take() else {
            return;
        };
        if state.sketch_block.create_failure.is_some() {
            return;
        }
        if state.sketch_block_created.as_deref() != Some(name.as_str()) {
            return;
        }
        if close {
            self.set_document(None);
            actions.push(GuiShellAction::SelectBlockGeometry(false));
        } else {
            self.name = next_name(&state.sketch_block_names);
            self.description.clear();
            self.visible = false;
        }
    }
}
fn next_name(names: &[String]) -> String {
    for ordinal in (names.len() + 1).. {
        let name = format!("Block{ordinal}");
        if !names.contains(&name) {
            return name;
        }
    }
    unreachable!("a finite registry cannot contain every block name")
}

#[cfg(test)]
mod tests {
    use super::{CreateBlockDialog, GuiCommandState, GuiShellAction, next_name};
    #[test]
    fn proposed_name_skips_existing_definitions() {
        assert_eq!(next_name(&[]), "Block1");
        assert_eq!(next_name(&["Block1".into()]), "Block2");
        assert_eq!(next_name(&["Block1".into(), "a".into()]), "Block3");
        assert_eq!(next_name(&["Block1".into(), "Block3".into()]), "Block4");
    }
    #[test]
    fn pre_dock_acknowledgement_emits_close_action_once() {
        let mut dialog = CreateBlockDialog::default();
        dialog.set_document(Some(1));
        dialog.pending = Some(("Block1".into(), true));
        let state = GuiCommandState {
            document: Some(1),
            authoring: super::GuiAuthoringContext::Sketch,
            sketch_block_created: Some("Block1".into()),
            ..Default::default()
        };
        let mut actions = Vec::new();
        dialog.sync_before_docking(&state, &mut actions);
        dialog.sync_before_docking(&state, &mut actions);
        assert_eq!(dialog.document, None);
        assert_eq!(actions, [GuiShellAction::SelectBlockGeometry(false)]);
    }
    #[test]
    fn owner_acknowledgement_controls_apply_and_close() {
        let mut dialog = CreateBlockDialog {
            document: Some(1),
            pending: Some(("Block1".into(), false)),
            ..Default::default()
        };
        let mut actions = Vec::new();
        let mut state = GuiCommandState {
            sketch_block_names: vec!["Block1".into()],
            ..Default::default()
        };
        dialog.finish_pending(&state, &mut actions);
        assert!(dialog.name.is_empty());
        dialog.pending = Some(("Block1".into(), false));
        state.sketch_block_created = Some("Block1".into());
        dialog.finish_pending(&state, &mut actions);
        assert_eq!(dialog.name, "Block2");
        dialog.pending = Some(("Block1".into(), true));
        dialog.finish_pending(&state, &mut actions);
        assert_eq!(dialog.document, None);
        assert_eq!(actions, vec![GuiShellAction::SelectBlockGeometry(false)]);
    }
}
