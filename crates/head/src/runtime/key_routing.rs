// SPDX-License-Identifier: GPL-2.0-only
//! `KeyboardRouter` context, route-decision dispatch, and ADR-0048 level-2 forwarding of
//! in-canvas dimension keys into the focused 2D sketch tool on [`DesktopRuntime`] (#4306).

use super::{DesktopRuntime, input_routing, part_panels::bounds_contain};
use oblikovati_command_core::{
    BindingScope, KeyInputEvent, RouteDecision, RouterContext, TriggerMode,
};
use oblikovati_gui::{GuiAccessibleRole, PropertyPanelEvent};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;

/// The frames between a press on a text field and the frame that tells that it takes the keys.
const FRAMES_TO_FOCUS: u64 = 2;
const SHIFT: ViewportModifiers = ViewportModifiers {
    shift: true,
    control: false,
    alt: false,
    super_key: false,
};
/// The title of the window with the chord for Apply.
const APPLICATION_OPTIONS: &str = "Application Options";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give a key and its text to the Command Window, the running tool, or a command. `true` when the
    /// GUI must not get the event.
    pub(super) fn try_route_key_event(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key,
                pressed,
                modifiers,
                ..
            }) => {
                self.frame.line_has_text = false;
                self.route_physical_key(*key, *modifiers, *pressed)
            }
            // Dear ImGui handles fast keys some frames later. The field of the line then has the
            // keyboard, and the line "REL 3" became "REL 3EL 3" (#4405).
            ViewportEvent::Input(ViewportInput::Text(_)) => self.frame.line_has_text,
            _ => false,
        }
    }

    pub(super) fn route_physical_key(
        &mut self,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
        pressed: bool,
    ) -> bool {
        // The window closes itself, thus the key goes to it and not to the active tool.
        if key == ViewportPhysicalKey::Escape && self.shell.parameters_take_escape() {
            if pressed {
                self.end_parameter_lookup();
            }
            return false;
        }
        self.route_key_to_command(key, modifiers, pressed)
    }

    fn route_key_to_command(
        &mut self,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
        pressed: bool,
    ) -> bool {
        if self.intercept_physical_key(key, pressed) {
            return true;
        }
        let ctx = self.build_router_context();
        let key_event = self.typed_key_event(key, modifiers, pressed);
        let chord = self.tool_chord_in_text_field(&key_event, &ctx);
        let decision = chord.unwrap_or_else(|| self.workspace.route_key(&key_event, &ctx));
        let holds = is_held_command(&decision);
        let handled = self.apply_key_route_decision(decision, &key_event);
        if holds {
            self.hold_view_command(key);
        }
        handled
    }

    /// The first key of a line opens the Command Window, and its field has the keys one frame later.
    /// A fast hand types "1 5" or "1.5" before that frame, and the line must not become "15".
    fn typed_key_event(
        &self,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
        pressed: bool,
    ) -> KeyInputEvent {
        let mut event = input_routing::key_input_event(key, modifiers, pressed);
        let is_plain = modifiers == ViewportModifiers::default();
        if is_plain && self.shell.command_window().focus_requested() {
            event.text = event.text.or(input_routing::separator_char(event.key));
        }
        // The mode of Patch Precision is a word such as REL, thus a capital letter is no shortcut.
        if modifiers == SHIFT && event.text.is_some() && self.precision_runs() {
            event.modifiers.shift = false;
        }
        event
    }

    /// The Length field of the 3D Line command has the keys after the first point. A chord of the
    /// command is not text, thus it still changes the guides.
    fn tool_chord_in_text_field(
        &self,
        event: &KeyInputEvent,
        ctx: &RouterContext,
    ) -> Option<RouteDecision> {
        if !ctx.modal_text_focus || self.sketch3d_panels.active_panel().is_none() {
            return None;
        }
        let without_field = RouterContext {
            modal_text_focus: false,
            ..ctx.clone()
        };
        let decision = self.workspace.route_key(event, &without_field);
        is_tool_operation(&decision).then_some(decision)
    }

    fn intercept_physical_key(&mut self, key: ViewportPhysicalKey, pressed: bool) -> bool {
        (pressed && is_enter(key) && self.accept_sheet_notice())
            || (pressed && self.try_confirm_panel(key))
            || (!pressed && self.release_view_key(key))
            || (pressed && key == ViewportPhysicalKey::Escape && self.cancel_popup_escape())
    }

    fn cancel_popup_escape(&mut self) -> bool {
        self.cancel_menu_and_tool()
            || self.dismiss_constraint_dialog()
            || self.cancel_equation_from_options()
            || self.cancel_transform_from_settings()
            || self.cancel_part_panel_from_preferences_menu()
    }

    /// Pressing Escape while the property panel's Advanced Settings menu is open cancels
    /// the uncommitted Part feature panel and its preview (#4432, `revolve-07`).
    fn cancel_part_panel_from_preferences_menu(&mut self) -> bool {
        let preferences_open = self.frame.popup_open
            && self
                .frame
                .accessible_widgets
                .iter()
                .any(|widget| widget.label == "Hide Presets");
        if !preferences_open || self.active_part_panel().is_none() {
            return false;
        }
        self.frame.popup_open = false;
        let _ = self.cancel_part_panel();
        true
    }

    /// Enter is OK for the open tool panel. A sketch tool has its own Enter for a typed size, and
    /// a text field, a menu, or a different button of the panel keeps the key.
    fn try_confirm_panel(&mut self, key: ViewportPhysicalKey) -> bool {
        if !is_enter(key) {
            return false;
        }
        if !self.frame.popup_open && self.has_typed_dynamic_sketch3d_input() {
            self.commit_sketch3d_panel(true);
            return true;
        }
        if self.confirm_panel_blocked() {
            return false;
        }
        self.confirm_curve_tool()
            || self.finish_sheet_points()
            || self.finish_spline_by_key()
            || self.confirm_open_panel_ok()
    }

    fn confirm_panel_blocked(&self) -> bool {
        let on_other = self
            .frame
            .accessible_widgets
            .iter()
            .any(|it| it.focused && ["Apply", "Cancel"].contains(&it.label.as_str()));
        self.frame.want_text_input || self.frame.popup_open || on_other
    }

    fn confirm_open_panel_ok(&mut self) -> bool {
        let open = self.shell.property_panel().is_open() && self.active_sketch_tool().is_none();
        open.then(|| self.handle_property_panel_event(&PropertyPanelEvent::Ok))
            .is_some()
    }

    pub(super) fn build_router_context(&self) -> RouterContext {
        let mut ctx = RouterContext {
            modal_text_focus: self.text_field_has_keys(),
            popup_open: self.frame.popup_open,
            in_canvas_dimension_focus: false,
            ribbon_keytips_active: self.shell.ribbon_key_tips_shown(),
            active_tool: None,
            active_environment: self.workspace.active_environment(),
            dialog: self.dialog_with_keys(),
        };
        if let Some(tool) = self.workspace.repl().active_tool() {
            ctx = ctx.with_active_tool(tool);
        }
        ctx.in_canvas_dimension_focus |= self.continues_picked_text();
        if self.frame.sketch_input.typing.alias_passthrough {
            ctx.in_canvas_dimension_focus = false;
        }
        ctx
    }

    /// Alt+F4 is for the window in front, and the options are in front while they are open
    /// (stretch-32).
    pub(super) fn close_front_window(&mut self) {
        if !self.shell.dismiss_application_options() {
            self.handle_close_requested();
        }
    }

    pub(super) fn handle_close_requested(&mut self) {
        if self.has_unsaved_documents() {
            let msg = "Save changes to open documents before closing";
            self.status_message = msg.to_owned();
            self.workspace.set_status_text(msg);
            self.shell.request_application_close();
            return;
        }
        self.frame.exit_requested = true;
    }

    /// The open dialog that has chords of its own, as Alt+A for Apply in the options.
    fn dialog_with_keys(&self) -> Option<String> {
        let mut widgets = self.frame.accessible_widgets.iter();
        let is_open = widgets
            .any(|it| it.role == GuiAccessibleRole::Dialog && it.label == APPLICATION_OPTIONS);
        is_open.then(|| APPLICATION_OPTIONS.to_owned())
    }

    /// Remember a press on a text field, for the keys that come before its next frame.
    pub(super) fn note_text_press(&mut self, position: [i32; 2]) {
        let mut widgets = self.frame.accessible_widgets.iter();
        let is_field = widgets.any(|it| {
            it.role == GuiAccessibleRole::TextInput
                && it.enabled
                && bounds_contain(it.bounds, position)
        });
        self.frame.text_press = is_field.then_some(self.frame.frames_rendered);
    }

    /// A key directly after a click on a text field is for this field, and is not a command alias
    /// (scenario precise-input-05).
    fn text_field_has_keys(&self) -> bool {
        let drawn = self.frame.frames_rendered;
        let mut press = self.frame.text_press.iter();
        self.frame.want_text_input || press.any(|frame| drawn - frame <= FRAMES_TO_FOCUS)
    }

    fn apply_key_route_decision(&mut self, decision: RouteDecision, event: &KeyInputEvent) -> bool {
        match decision {
            RouteDecision::BeginCommandTyping { .. } => {
                self.frame.line_has_text = true;
                self.shell.apply_route_decision(&decision)
            }
            RouteDecision::InvokeOperation {
                command_id,
                pressed: true,
                ..
            } => {
                self.run_command_or_status(&command_id);
                true
            }
            RouteDecision::InCanvasDimensionInput => self.type_into_sketch_tool(event),
            _ => false,
        }
    }
}

fn is_enter(key: ViewportPhysicalKey) -> bool {
    use ViewportPhysicalKey as Key;
    matches!(key, Key::Enter | Key::KeypadEnter)
}

/// The key is a chord of the running tool.
fn is_tool_operation(decision: &RouteDecision) -> bool {
    matches!(
        decision,
        RouteDecision::InvokeOperation {
            scope: BindingScope::ActiveTool(_),
            ..
        }
    )
}

/// The key starts a command that runs until the user lets the key go.
fn is_held_command(decision: &RouteDecision) -> bool {
    matches!(
        decision,
        RouteDecision::InvokeOperation {
            trigger: TriggerMode::HoldContinuous,
            pressed: true,
            ..
        }
    )
}
