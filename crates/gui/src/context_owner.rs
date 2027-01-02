// SPDX-License-Identifier: GPL-2.0-only
/// Create a context after the UI owner checks that no other context is active.
/// Example: `let mut context = create_owner_context()?;` on the GUI thread.
pub(crate) fn create_owner_context() -> Result<imgui::Context, String> {
    // imgui-rs e246a334 Context::drop ends the current frame even for an inactive context.
    // SAFETY: only the GUI owner thread accesses this binding; the raw address never escapes or changes.
    if !unsafe { imgui::sys::igGetCurrentContext() }.is_null() {
        return Err(
            "GUI context occupied: expected exclusive owner activation before creation".into(),
        );
    }
    let mut context = imgui::Context::create();
    let io = context.io_mut();
    // Frame capture applies each command's vertex offset before remapping its indices.
    io.backend_flags
        .insert(imgui::BackendFlags::RENDERER_HAS_VTX_OFFSET);
    // A drag on empty space moved the Open dialog, and its buttons left the screen (#4405).
    io.config_windows_move_from_title_bar_only = true;
    Ok(context)
}

/// Queue focus with the other input so Dear ImGui releases its held state in order.
/// Example: `queue_focus(io, false)` when the native window loses focus.
pub(crate) fn queue_focus(io: &mut imgui::Io, focused: bool) {
    use imgui::internal::RawCast;
    // SAFETY: Io implements RawCast for this exact pinned binding; the pointer is used only by this
    // call.
    unsafe { imgui::sys::ImGuiIO_AddFocusEvent(io.raw_mut(), focused) };
}

/// Copy current activity after Render without exposing the context; example: `frame_activity()?`.
pub(crate) fn frame_activity() -> Result<crate::GuiFrameActivity, String> {
    // imgui-rs 0.12.0 omits the deferred input queue from its safe Io view.
    // SAFETY: the exclusive GUI owner holds the active context; no native pointers escape this read.
    let context = unsafe { imgui::sys::igGetCurrentContext().as_ref() }
        .ok_or("GUI activity: expected a live exclusive context after Render")?;
    Ok(crate::GuiFrameActivity {
        queued_input: context.InputEventsQueue.Size > 0,
        pending_layout: pending_window_layout(context)? || pending_docking(context),
        pending_navigation: context.NavMoveSubmitted
            || context.NavInitRequest
            || context.NavInitResultId != 0
            || context.NavNextActivateId != 0,
        pending_animation: pending_dimming(context),
        interaction: interactive_context(context),
    })
}
/// Whether a held pointer carries a window or a tab, or a tab leaves its dock after this frame.
/// Example: `library_moves_panel(&self.context)` before the engine adds a release.
pub(crate) fn library_moves_panel(_: &imgui::Context) -> bool {
    // SAFETY: the caller has the context of this thread, and this reads two fields of it.
    let context = unsafe { imgui::sys::igGetCurrentContext().as_ref() };
    context.is_some_and(|context| pending_docking(context) || !context.MovingWindow.is_null())
}
/// Whether the pressed button is on the tab of a docked panel. The next move can take it out.
/// Example: `library_holds_tab(&self.context)` before the engine adds a move.
pub(crate) fn library_holds_tab(_: &imgui::Context) -> bool {
    // SAFETY: the caller has the context of this thread, and the list has only live windows.
    unsafe {
        let Some(context) = imgui::sys::igGetCurrentContext().as_ref() else {
            return false;
        };
        let windows = (0..context.Windows.Size as usize).map(|at| *context.Windows.Data.add(at));
        let mut windows = windows.filter_map(|window| window.as_ref());
        context.ActiveId != 0 && windows.any(|window| window.TabId == context.ActiveId)
    }
}
fn pending_docking(context: &imgui::sys::ImGuiContext) -> bool {
    context.DockContext.Requests.Size > 0 || context.DockContext.WantFullRebuild
}
fn pending_dimming(context: &imgui::sys::ImGuiContext) -> bool {
    // ImGui 1.89 imgui.cpp:4698 advances dimming in NewFrame. An endpoint can
    // still need a frame when this frame opened or closed the modal (#3805).
    // SAFETY: the caller read `context` from the active context of this thread; the pointer is only
    // tested.
    let modal = !unsafe { imgui::sys::igGetTopMostPopupModal() }.is_null();
    let windowing =
        !context.NavWindowingTarget.is_null() && context.NavWindowingHighlightAlpha > 0.;
    if modal || windowing {
        return context.DimBgRatio < 1.;
    }
    context.DimBgRatio > 0.
}
fn interactive_context(context: &imgui::sys::ImGuiContext) -> bool {
    context.ActiveId != 0
        || context.HoveredId != 0
        || context.IO.WantTextInput
        || context.IO.MouseDown.iter().any(|down| *down)
        || !context.MovingWindow.is_null()
        || context.WheelingWindowReleaseTimer > 0.
}
fn pending_window_layout(context: &imgui::sys::ImGuiContext) -> Result<bool, String> {
    let windows = &context.Windows;
    if windows.Size < 0 || (windows.Size > 0 && windows.Data.is_null()) {
        return Err(format!(
            "GUI window count {}: expected a nonnegative owned window array",
            windows.Size
        ));
    }
    for index in 0..windows.Size as usize {
        // SAFETY: ImGui owns this array and every window while the exclusive owner reads it after
        // Render.
        let window = unsafe { (*windows.Data.add(index)).as_ref() }
            .ok_or_else(|| format!("GUI window {index}: expected a live owned window"))?;
        if window_needs_layout(window) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn window_needs_layout(window: &imgui::sys::ImGuiWindow) -> bool {
    window.Active
        && (window.AutoFitFramesX > 0
            || window.AutoFitFramesY > 0
            || window.HiddenFramesCannotSkipItems > 0)
}
#[cfg(test)]
#[path = "context_owner/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "context_owner/clipboard_tests.rs"]
mod clipboard_tests;
