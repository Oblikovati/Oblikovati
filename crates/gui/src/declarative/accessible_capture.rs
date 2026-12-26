// SPDX-License-Identifier: GPL-2.0-only
//! The controls of the frame that is drawn now, until the frame gives them to its caller (#4301).

use super::accessible_values::is_same_control;
use super::accessible_widget::GuiAccessibleWidget;
use std::cell::RefCell;

thread_local! {
    static FRAME_WIDGETS: RefCell<Option<Vec<GuiAccessibleWidget>>> = const { RefCell::new(None) };
}

/// Frame-scoped RAII guard capturing rendered ImGui widget bounds for one frame.
pub(crate) struct AccessibleCaptureGuard {
    active: bool,
}

impl Drop for AccessibleCaptureGuard {
    fn drop(&mut self) {
        if self.active {
            FRAME_WIDGETS.with(|slot| {
                *slot.borrow_mut() = None;
            });
        }
    }
}

pub(crate) fn begin_frame_capture() -> AccessibleCaptureGuard {
    FRAME_WIDGETS.with(|slot| {
        *slot.borrow_mut() = Some(Vec::with_capacity(64));
    });
    AccessibleCaptureGuard { active: true }
}

pub(crate) fn finish_frame_capture(
    mut guard: AccessibleCaptureGuard,
    scale: [f32; 2],
) -> Vec<GuiAccessibleWidget> {
    guard.active = false;
    let mut widgets = FRAME_WIDGETS
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_default();
    for widget in &mut widgets {
        scale_bounds(&mut widget.bounds, scale);
    }
    widgets
}

/// Draw without a report, for example controls that only give their size to a layout.
pub(crate) fn without_capture<R>(draw: impl FnOnce() -> R) -> R {
    let kept = FRAME_WIDGETS.with(|slot| slot.borrow_mut().take());
    let result = draw();
    FRAME_WIDGETS.with(|slot| *slot.borrow_mut() = kept);
    result
}

pub(crate) fn keep_widget(widget: GuiAccessibleWidget) {
    FRAME_WIDGETS.with(|slot| {
        if let Some(widgets) = slot.borrow_mut().as_mut() {
            push_or_refresh_widget(widgets, widget);
        }
    });
}

/// Append `widget`, or refresh the state of the previous entry when the same item is
/// recorded twice in a row (a draw helper and its caller both record the last item).
pub(crate) fn push_or_refresh_widget(
    widgets: &mut Vec<GuiAccessibleWidget>,
    widget: GuiAccessibleWidget,
) {
    if let Some(last) = widgets.last_mut()
        && is_same_control(last, &widget)
    {
        last.role = widget.role;
        last.enabled = widget.enabled;
        last.focused = widget.focused;
        last.checked = widget.checked.or(last.checked);
        last.value = widget.value.or(last.value.take());
        return;
    }
    widgets.push(widget);
}

fn scale_bounds(bounds: &mut [f32; 4], scale: [f32; 2]) {
    bounds[0] *= scale[0];
    bounds[1] *= scale[1];
    bounds[2] *= scale[0];
    bounds[3] *= scale[1];
}
