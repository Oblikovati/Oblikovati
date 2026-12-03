// SPDX-License-Identifier: GPL-2.0-only
use super::{HeadWindow, HeadWork, ViewportEvent, ViewportInput};
use oblikovati_viewport::ViewportPhysicalKey;

fn is_modifier_key(key: ViewportPhysicalKey) -> bool {
    matches!(
        key,
        ViewportPhysicalKey::LeftCtrl
            | ViewportPhysicalKey::RightCtrl
            | ViewportPhysicalKey::LeftShift
            | ViewportPhysicalKey::RightShift
            | ViewportPhysicalKey::LeftAlt
            | ViewportPhysicalKey::RightAlt
            | ViewportPhysicalKey::LeftSuper
            | ViewportPhysicalKey::RightSuper
    )
}

pub(super) fn update_tool_candidate(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    event: &ViewportEvent,
) -> Result<bool, String> {
    let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event else {
        let should_clear = match event {
            ViewportEvent::Input(ViewportInput::PhysicalKey {
                key, pressed: true, ..
            }) => !is_modifier_key(*key),
            ViewportEvent::Input(
                ViewportInput::Button { pressed: true, .. }
                | ViewportInput::Wheel { .. }
                | ViewportInput::Key { pressed: true, .. },
            )
            | ViewportEvent::Focus(false)
            | ViewportEvent::Mapped(false)
            | ViewportEvent::Resized(_) => true,
            _ => false,
        };
        if should_clear {
            let cleared = owner.clear_extrude_profile_hover();
            return Ok(window.set_tool_feedback(None)? || cleared);
        }
        return Ok(false);
    };
    if window.navigation_active() {
        let cleared = owner.clear_extrude_profile_hover();
        return Ok(window.set_tool_feedback(None)? || cleared);
    }
    if let Some(pick) = window.extrude_profile_target() {
        let tolerance = super::model_click::profile_perimeter_tolerance(window)?;
        let line = window.view_line(*position)?;
        let feedback = owner.hover_extrude_profile(pick, line, *position, tolerance)?;
        let updated = if feedback.is_some() {
            super::super::publish_owner_sketches(window, owner)?
        } else {
            false
        };
        return Ok(window.set_tool_feedback(feedback.as_ref())? || updated || true);
    }
    let cleared = owner.clear_extrude_profile_hover();
    let candidate = match owner.sketch_tool_feedback(*position, window) {
        Ok(candidate) => candidate,
        Err(cause) => {
            window.show_command_notice(crate::DesktopCommandNotice::SelectionFailed { cause })?;
            window.set_tool_feedback(None)?;
            return Ok(true);
        }
    };
    // #4051: a pick uses the owner generation; its display must use that same sketch.
    let updated = if candidate.is_some() {
        super::super::publish_owner_sketches(window, owner)?
    } else {
        false
    };
    Ok(window.set_tool_feedback(candidate.as_ref())? || updated || cleared)
}

pub(super) fn semantic_command_event(event: ViewportEvent) -> ViewportEvent {
    let ViewportEvent::Input(ViewportInput::PhysicalKey {
        command: Some(key),
        pressed,
        ..
    }) = event
    else {
        return event;
    };
    ViewportEvent::Input(ViewportInput::Key { key, pressed })
}
