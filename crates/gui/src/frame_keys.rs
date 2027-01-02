// SPDX-License-Identifier: GPL-2.0-only
//! Hands the frame's input to Dear ImGui, keeping back what belongs to a command or a shortcut.
use crate::{GuiFrameRequest, input::apply_input};
use imgui::Context;

/// Keys the engine consumed before Dear ImGui could read them.
#[derive(Default)]
pub(crate) struct FrameKeys {
    /// Characters no widget had the keyboard for, in the order they came.
    pub typed: String,
    pub switch_document: Option<crate::application::document_tabs::DocumentStep>,
}
pub(crate) fn prepare_frame_inputs(
    context: &mut Context,
    request: &GuiFrameRequest,
    held: &mut crate::GuiModifiers,
    retain_ribbon_appearance: bool,
) -> FrameKeys {
    let io = context.io_mut();
    let scale = request.layout_scale();
    io.display_size = std::array::from_fn(|axis| request.extent[axis] as f32 / scale[axis]);
    io.display_framebuffer_scale = scale;
    io.delta_time = request.delta_seconds;
    let mut keys = FrameKeys::default();
    let cfg = (scale, retain_ribbon_appearance);
    for event in &request.events {
        route_frame_event(io, event, cfg, held, &mut keys);
    }
    keys
}

fn route_frame_event(
    io: &mut imgui::Io,
    event: &crate::GuiInputEvent,
    (scale, retain_ribbon_appearance): ([f32; 2], bool),
    held: &mut crate::GuiModifiers,
    keys: &mut FrameKeys,
) {
    record_text_and_modifiers(io, event, held, keys);
    if try_switch_document(event, *held, keys) {
        return;
    }
    // The sketch Create title's appearance menu stays open until pointer dismissal.
    if retain_ribbon_appearance && is_escape_press(event) {
        return;
    }
    apply_input(io, event, scale);
}

fn try_switch_document(
    event: &crate::GuiInputEvent,
    held: crate::GuiModifiers,
    keys: &mut FrameKeys,
) -> bool {
    // Dear ImGui would read Ctrl+Tab as its own window switcher; here it switches documents.
    if !document_switch_key(event, held.control) {
        return false;
    }
    if matches!(event, crate::GuiInputEvent::Key { pressed: true, .. }) {
        keys.switch_document = Some(document_step(held));
    }
    true
}

fn record_text_and_modifiers(
    io: &imgui::Io,
    event: &crate::GuiInputEvent,
    held: &mut crate::GuiModifiers,
    keys: &mut FrameKeys,
) {
    if let crate::GuiInputEvent::Text(text) = event
        && !io.want_text_input
    {
        keys.typed.push_str(text);
    }
    if let crate::GuiInputEvent::Modifiers(modifiers) = event {
        *held = *modifiers;
    }
}

fn is_escape_press(event: &crate::GuiInputEvent) -> bool {
    matches!(
        event,
        crate::GuiInputEvent::Key {
            key: crate::GuiKey::Escape,
            pressed: true
        }
    )
}
fn document_step(held: crate::GuiModifiers) -> crate::application::document_tabs::DocumentStep {
    use crate::application::document_tabs::DocumentStep;
    if held.shift {
        DocumentStep::Previous
    } else {
        DocumentStep::Next
    }
}
fn document_switch_key(event: &crate::GuiInputEvent, control_held: bool) -> bool {
    control_held
        && matches!(
            event,
            crate::GuiInputEvent::Key {
                key: crate::GuiKey::Tab,
                ..
            }
        )
}
