// SPDX-License-Identifier: GPL-2.0-only
//! HeadWork trait methods for the Command Bar REPL and typing funnel (ADR-0037).

macro_rules! command_bar_work_methods {
    () => {
        /// Execute a Command Bar widget action, returning an optional follow-up shell action.
        fn command_bar_action_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiCommandBarAction,
        ) -> Result<Option<oblikovati_gui::GuiShellAction>, String> {
            Err(format!(
                "command bar action {action:?}: expected a command-bar owner"
            ))
        }
        /// Funnel an unhandled viewport keystroke through sketch aliases, chord sequences, or Command Bar typing.
        fn funnel_command_typing(
            &mut self,
            event: oblikovati_viewport::ViewportEvent,
        ) -> (bool, Option<oblikovati_gui::GuiShellAction>) {
            self.accept_sketch_alias(event)
        }
        /// Queue a GUI-owned dialog action for the next frame; example: `work.queue_gui_command_action(action)`.
        fn queue_gui_command_action(&mut self, _action: oblikovati_gui::GuiShellAction) {}
    };
}
pub(crate) use command_bar_work_methods;

macro_rules! command_bar_owner_methods {
    () => {
        fn command_bar_action_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiCommandBarAction,
        ) -> Result<Option<oblikovati_gui::GuiShellAction>, String> {
            self.apply_command_bar_action(action)
        }
        fn funnel_command_typing(
            &mut self,
            event: oblikovati_viewport::ViewportEvent,
        ) -> (bool, Option<oblikovati_gui::GuiShellAction>) {
            self.funnel_viewport_typing(event)
        }
        fn queue_gui_command_action(&mut self, action: oblikovati_gui::GuiShellAction) {
            self.queue_pending_command_action(action);
        }
    };
}
pub(crate) use command_bar_owner_methods;
