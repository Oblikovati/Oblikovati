// SPDX-License-Identifier: GPL-2.0-only
//! `KeyboardRouter` context, route-decision dispatch, and ADR-0048 level-2 forwarding of
//! in-canvas dimension keys into the focused 2D sketch tool on [`DesktopRuntime`] (#4306).

use super::{DesktopRuntime, input_routing};
use oblikovati_command_core::{KeyInputEvent, RouteDecision, RouterContext};
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn route_physical_key(
        &mut self,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
        pressed: bool,
    ) -> bool {
        let ctx = self.build_router_context();
        let key_event = input_routing::key_input_event(key, modifiers, pressed);
        let decision = self.workspace.route_key(&key_event, &ctx);
        self.apply_key_route_decision(decision, &key_event)
    }

    pub(super) fn build_router_context(&self) -> RouterContext {
        let mut ctx = RouterContext {
            modal_text_focus: self.frame.want_text_input,
            popup_open: self.frame.popup_open,
            in_canvas_dimension_focus: false,
            ribbon_keytips_active: self.shell.show_key_tips(),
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
