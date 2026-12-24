// SPDX-License-Identifier: GPL-2.0-only
//! `KeyboardRouter` context, route-decision dispatch, and ADR-0048 level-2 forwarding of
//! in-canvas dimension keys into the focused 2D sketch tool on [`DesktopRuntime`] (#4306).

use super::{DesktopRuntime, input_routing};
use oblikovati_command_core::{KeyInputEvent, RouteDecision, RouterContext, TriggerMode};
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn route_physical_key(
        &mut self,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
        pressed: bool,
    ) -> bool {
        if pressed && self.try_confirm_panel(key) || !pressed && self.release_view_key(key) {
            return true;
        }
        let ctx = self.build_router_context();
        let key_event = input_routing::key_input_event(key, modifiers, pressed);
        let decision = self.workspace.route_key(&key_event, &ctx);
        let holds = is_held_command(&decision);
        let handled = self.apply_key_route_decision(decision, &key_event);
        if holds {
            self.hold_view_command(key);
        }
        handled
    }

    /// Enter is OK for the open tool panel. A sketch tool has its own Enter for a typed size, and
    /// a text field, a menu, or a different button of the panel keeps the key.
    fn try_confirm_panel(&mut self, key: ViewportPhysicalKey) -> bool {
        let is_enter = matches!(
            key,
            ViewportPhysicalKey::Enter | ViewportPhysicalKey::KeypadEnter
        );
        let mut widgets = self.frame.accessible_widgets.iter();
        let on_other_button =
            widgets.any(|it| it.focused && ["Apply", "Cancel"].contains(&it.label.as_str()));
        let is_busy = self.frame.want_text_input || self.frame.popup_open || on_other_button;
        if is_enter && !is_busy && self.finish_sheet_points() {
            return true;
        }
        let has_panel =
            self.shell.property_panel().is_open() && self.active_sketch_tool().is_none();
        if !is_enter || is_busy || !has_panel {
            return false;
        }
        self.handle_property_panel_event(&PropertyPanelEvent::Ok);
        true
    }

    pub(super) fn build_router_context(&self) -> RouterContext {
        let mut ctx = RouterContext {
            modal_text_focus: self.frame.want_text_input,
            popup_open: self.frame.popup_open,
            in_canvas_dimension_focus: false,
            ribbon_keytips_active: self.shell.ribbon_key_tips_shown(),
            active_tool: None,
            active_environment: self.workspace.active_environment(),
        };
        if let Some(tool) = self.workspace.repl().active_tool() {
            ctx = ctx.with_active_tool(tool);
        }
        ctx
    }

    fn apply_key_route_decision(&mut self, decision: RouteDecision, event: &KeyInputEvent) -> bool {
        match decision {
            RouteDecision::BeginCommandTyping { .. } => self.shell.apply_route_decision(&decision),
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
