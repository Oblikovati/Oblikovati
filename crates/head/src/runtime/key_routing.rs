// SPDX-License-Identifier: GPL-2.0-only
//! `KeyboardRouter` context, route-decision dispatch, and ADR-0048 level-2 forwarding of
//! in-canvas dimension keys into the focused 2D sketch HUD field on [`DesktopRuntime`] (#4306).

use super::{DesktopRuntime, input_routing};
use oblikovati_command_core::{KeyInputEvent, PhysicalKey, RouteDecision, RouterContext};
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

    /// Level 2 applies only while a sketch HUD dimension field owns focus or the active tool
    /// reports dimension focus; an open HUD-less panel (e.g. Trim) leaves the flag clear.
    pub(super) fn build_router_context(&self) -> RouterContext {
        let hud_focused = self.sketch_panels.focused_hud_field().is_some();
        let mut ctx = RouterContext {
            modal_text_focus: self.frame.want_text_input,
            popup_open: self.frame.popup_open,
            in_canvas_dimension_focus: hud_focused,
            ribbon_keytips_active: self.shell.show_key_tips(),
            active_tool: None,
            active_environment: self.workspace.active_environment(),
        };
        if let Some(tool) = self.workspace.repl().active_tool() {
            ctx = ctx.with_active_tool(tool);
            ctx.in_canvas_dimension_focus |= hud_focused;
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
            RouteDecision::InCanvasDimensionInput => self.route_hud_dimension_key(event),
            _ => false,
        }
    }

    /// Forward a level-2 key to the focused HUD field; releases are consumed silently.
    fn route_hud_dimension_key(&mut self, event: &KeyInputEvent) -> bool {
        if self.sketch_panels.focused_hud_field().is_none() {
            return false;
        }
        if event.pressed {
            self.apply_hud_key(event);
            self.frame.scene_dirty = true;
        }
        true
    }

    fn apply_hud_key(&mut self, event: &KeyInputEvent) {
        match event.key {
            PhysicalKey::Tab => self.commit_hud_edit_and_cycle(),
            PhysicalKey::Enter | PhysicalKey::KeypadEnter => self.commit_hud_edit_or_panel(),
            PhysicalKey::Backspace => {
                self.sketch_panels.pop_hud_char();
            }
            _ => {
                if let Some(ch) = hud_char(event) {
                    self.sketch_panels.push_hud_char(ch);
                }
            }
        }
    }

    fn commit_hud_edit(&mut self) -> bool {
        let Some((field_id, text)) = self.sketch_panels.take_hud_edit() else {
            return false;
        };
        self.commit_sketch_hud_field(&field_id, &text).is_some()
    }

    fn commit_hud_edit_and_cycle(&mut self) {
        self.commit_hud_edit();
        self.sketch_panels.cycle_hud_focus();
    }

    /// `Enter` locks typed text into the field; with an empty buffer it commits the panel.
    fn commit_hud_edit_or_panel(&mut self) {
        if !self.commit_hud_edit() {
            self.commit_active_sketch_panel(false);
        }
    }
}

/// Character typed into a HUD field: the router's printable text, plus the numeric
/// punctuation (`.`, `-`, operators, space) that expression entry needs.
fn hud_char(event: &KeyInputEvent) -> Option<char> {
    event.text.or(match event.key {
        PhysicalKey::Period | PhysicalKey::KeypadDecimal => Some('.'),
        PhysicalKey::Minus | PhysicalKey::KeypadSubtract => Some('-'),
        PhysicalKey::KeypadAdd => Some('+'),
        PhysicalKey::Slash | PhysicalKey::KeypadDivide => Some('/'),
        PhysicalKey::KeypadMultiply => Some('*'),
        PhysicalKey::Space => Some(' '),
        _ => None,
    })
}
