// SPDX-License-Identifier: GPL-2.0-only
// Forward core HeadWork methods to the wrapped document owner.
macro_rules! forward_owner_core_work {
    ($owner:ident) => {
        fn set_marking_menu_from_gui(
            &mut self,
            menus: &[oblikovati_api::wire::MarkingMenuView],
            display: Option<oblikovati_model::marking_menu::MarkingMenuDisplay>,
        ) -> Result<bool, String> {
            self.$owner.set_marking_menu_from_gui(menus, display)
        }
        fn take_shortcut_action(&mut self) -> Option<oblikovati_gui::GuiShellAction> {
            self.$owner.take_shortcut_action()
        }
        fn set_keymap_from_gui(
            &mut self,
            preferences: &oblikovati_model::keymap::KeymapPreferences,
        ) -> Result<bool, String> {
            self.$owner.set_keymap_from_gui(preferences)
        }
        fn resolve_shortcut(
            &mut self,
            event: oblikovati_viewport::ViewportEvent,
        ) -> oblikovati_viewport::ViewportEvent {
            self.$owner.resolve_shortcut(event)
        }
        fn command_bar_action_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiCommandBarAction,
        ) -> Result<Option<oblikovati_gui::GuiShellAction>, String> {
            self.$owner.command_bar_action_from_gui(action)
        }
        fn funnel_command_typing(
            &mut self,
            event: oblikovati_viewport::ViewportEvent,
        ) -> (bool, Option<oblikovati_gui::GuiShellAction>) {
            self.$owner.funnel_command_typing(event)
        }
        fn queue_gui_command_action(&mut self, action: oblikovati_gui::GuiShellAction) {
            self.$owner.queue_gui_command_action(action);
        }
        fn saved_document_path(&self, document: u64) -> Result<&std::path::Path, String> {
            self.$owner.saved_document_path(document)
        }
        fn complete_save_path(
            &mut self,
            document: u64,
            selected: Option<&std::path::Path>,
        ) -> Result<bool, String> {
            self.$owner.complete_save_path(document, selected)
        }
        fn select_color_scheme_from_gui(
            &mut self,
            request: &oblikovati_api::wire::SetColorSchemeArgs,
        ) -> Result<bool, String> {
            self.$owner.select_color_scheme_from_gui(request)
        }
        fn edit_theme_color_from_gui(
            &mut self,
            name: &str,
            token: &oblikovati_api::types::ThemeToken,
            value: oblikovati_api::types::Rgba,
        ) -> Result<bool, String> {
            self.$owner.edit_theme_color_from_gui(name, token, value)
        }
        fn duplicate_theme_from_gui(&mut self, base: &str, name: &str) -> Result<bool, String> {
            self.$owner.duplicate_theme_from_gui(base, name)
        }
        fn delete_theme_from_gui(&mut self, name: &str) -> Result<bool, String> {
            self.$owner.delete_theme_from_gui(name)
        }
        fn save_theme_from_gui(&mut self, name: &str) -> Result<bool, String> {
            self.$owner.save_theme_from_gui(name)
        }
        fn set_prompt_frequency_from_gui(
            &mut self,
            prompt: oblikovati_model::application_prompts::ApplicationPrompt,
            frequency: oblikovati_model::application_prompts::PromptFrequency,
        ) -> Result<bool, String> {
            self.$owner.set_prompt_frequency_from_gui(prompt, frequency)
        }
        fn recent_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiRecentAction,
        ) -> Result<bool, String> {
            self.$owner.recent_from_gui(action)
        }
        fn view_slot(&self) -> u64 {
            self.$owner.view_slot()
        }
        fn document_camera_slots(&self) -> std::collections::BTreeMap<u64, u64> {
            self.$owner.document_camera_slots()
        }
        fn take_initial_document_camera(
            &mut self,
        ) -> Result<Option<(u64, oblikovati_persistence::package::SavedDocumentCamera)>, String> {
            self.$owner.take_initial_document_camera()
        }
        fn initialized_camera_slots(&self) -> Vec<(u64, u64)> {
            self.$owner.initialized_camera_slots()
        }
        fn keep_document_cameras(
            &mut self,
            cameras: &[(u64, oblikovati_persistence::package::SavedDocumentCamera)],
        ) {
            self.$owner.keep_document_cameras(cameras);
        }
        fn document_window_from_gui(&mut self, id: u64, close: bool) -> Result<bool, String> {
            self.$owner.document_window_from_gui(id, close)
        }
        fn new_document_window_from_gui(&mut self) -> Result<bool, String> {
            self.$owner.new_document_window_from_gui()
        }
        fn inspect_from_gui(
            &mut self,
            action: oblikovati_gui::GuiInspectAction,
        ) -> Result<bool, String> {
            self.$owner.inspect_from_gui(action)
        }
        fn measure_selected_face_from_gui(
            &mut self,
            document: u64,
            key: &str,
        ) -> Result<bool, String> {
            self.$owner.measure_selected_face_from_gui(document, key)
        }
        fn open_face_properties_from_gui(
            &mut self,
            document: u64,
            key: &str,
        ) -> Result<bool, String> {
            self.$owner.open_face_properties_from_gui(document, key)
        }
        fn close_face_properties_from_gui(&mut self) -> Result<bool, String> {
            self.$owner.close_face_properties_from_gui()
        }
        fn set_ui_scale_from_gui(
            &mut self,
            options: oblikovati_model::ui_scale::UiScaleOptions,
        ) -> Result<bool, String> {
            self.$owner.set_ui_scale_from_gui(options)
        }
        fn select_theme_from_gui(&mut self, name: &str) -> Result<bool, String> {
            self.$owner.select_theme_from_gui(name)
        }
        fn gui_command_state(&mut self) -> Result<oblikovati_gui::GuiCommandState, String> {
            self.$owner.gui_command_state()
        }
        fn record_rule_run_outcome(&mut self, entry: oblikovati_gui::GuiRuleLogEntry) {
            self.$owner.record_rule_run_outcome(entry)
        }
        fn set_running_rule(&mut self, rule_id: Option<u64>) {
            self.$owner.set_running_rule(rule_id)
        }
        fn sketch_motion_fast_path(&self) -> Option<(bool, bool)> {
            self.$owner.sketch_motion_fast_path()
        }
        fn edit_parameter_from_gui(
            &mut self,
            mutation: oblikovati_gui::GuiParameterMutation,
            request: &oblikovati_api::wire::ParameterSetArgs,
        ) -> Result<bool, String> {
            self.$owner.edit_parameter_from_gui(mutation, request)
        }
        fn clear_selected_face_appearances_from_gui(
            &mut self,
            document: u64,
            keys: &[String],
        ) -> Result<bool, String> {
            self.$owner
                .clear_selected_face_appearances_from_gui(document, keys)
        }
        fn clear_selected_mixed_appearance_from_gui(
            &mut self,
            document: u64,
            bodies: &[String],
            faces: &[String],
        ) -> Result<bool, String> {
            self.$owner
                .clear_selected_mixed_appearance_from_gui(document, bodies, faces)
        }
        fn clear_selected_body_appearances_from_gui(
            &mut self,
            document: u64,
            keys: &[String],
        ) -> Result<bool, String> {
            self.$owner
                .clear_selected_body_appearances_from_gui(document, keys)
        }
        fn set_model_state_table_from_gui(
            &mut self,
            document: u64,
            request_id: u64,
            request: &oblikovati_api::wire::SetModelStateTableArgs,
        ) -> Result<bool, String> {
            self.$owner
                .set_model_state_table_from_gui(document, request_id, request)
        }
        fn set_document_property_from_gui(
            &mut self,
            request: &oblikovati_api::wire::SetPropertyArgs,
        ) -> Result<bool, String> {
            self.$owner.set_document_property_from_gui(request)
        }
        fn gui_parameter_snapshot(
            &self,
        ) -> Result<Option<oblikovati_gui::GuiParameterSnapshot>, String> {
            self.$owner.gui_parameter_snapshot()
        }
        fn apply_gui_parameter(
            &mut self,
            action: &oblikovati_gui::GuiParameterAction,
        ) -> Result<bool, String> {
            self.$owner.apply_gui_parameter(action)
        }
        fn apply_gui_shell_action(
            &mut self,
            action: oblikovati_gui::GuiShellAction,
        ) -> Result<bool, String> {
            self.$owner.apply_gui_shell_action(action)
        }
        fn process_inputs(
            &mut self,
            inputs: &[oblikovati_viewport::ViewportEvent],
        ) -> Result<bool, String> {
            self.$owner.process_inputs(inputs)
        }
        fn process_window_inputs(
            &mut self,
            inputs: &[oblikovati_viewport::ViewportEvent],
            window: &dyn $crate::HeadWindow,
        ) -> Result<bool, String> {
            self.$owner.process_window_inputs(inputs, window)
        }
        fn process_live_window_inputs(
            &mut self,
            inputs: &[oblikovati_viewport::ViewportEvent],
            window: &mut dyn $crate::HeadWindow,
        ) -> Result<bool, String> {
            self.$owner.process_live_window_inputs(inputs, window)
        }
    };
}
pub(crate) use forward_owner_core_work;
