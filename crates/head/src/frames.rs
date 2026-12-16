// SPDX-License-Identifier: GPL-2.0-only
use crate::{HeadOptions, HeadWork, work_idle::IdleHeadWork};
use oblikovati_viewport::ViewportEvent;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadPresentation {
    Completed,
    SurfaceChanged,
}
pub use crate::arguments::HeadSummary;
mod gui;
mod wire_command;
#[cfg(any(target_os = "macos", test))]
pub(crate) use wire_command::dispatch_native_menu_command;
pub(crate) use wire_command::{
    dispatch_spatial_sketch_wire_edit, execute_command, flush_and_capture_png,
    settle_after_wire_rpc,
};
mod ready_motion;
pub(crate) mod resource_browser;
pub use gui::HeadGuiUpdate;
mod window;
pub use window::{HeadOrientationFitFrame, HeadWindow};
pub(crate) struct FrameControl {
    options: HeadOptions,
    summary: HeadSummary,
    pending: bool,
    mapped: bool,
    closed: bool,
    startup_ready: bool,
    bounded_attempts: u64,
}
impl FrameControl {
    pub(crate) fn new(options: HeadOptions) -> Self {
        Self {
            options,
            summary: HeadSummary::default(),
            pending: true,
            mapped: true,
            closed: false,
            startup_ready: true,
            bounded_attempts: 0,
        }
    }
    fn stopped(&self) -> bool {
        self.closed
            || self
                .options
                .frames
                .is_some_and(|count| self.bounded_attempts >= count)
    }
    fn events(&mut self, events: &[ViewportEvent], close_allowed: bool) {
        for event in events {
            match event {
                ViewportEvent::Input(_) => {}
                ViewportEvent::CloseRequested => {
                    self.closed = close_allowed;
                    self.pending |= !close_allowed;
                }
                ViewportEvent::Mapped(mapped) => {
                    self.mapped = *mapped;
                    self.pending = *mapped;
                }
                ViewportEvent::Expose | ViewportEvent::Resized(_) | ViewportEvent::Focus(_) => {
                    self.pending = true
                }
            }
        }
    }
    fn frame(&mut self, window: &mut dyn HeadWindow) -> Result<(), String> {
        if !self.mapped && self.options.frames.is_some() {
            return Err("head bounded smoke: expected a mapped native window".into());
        }
        if self.mapped && (self.pending || self.options.frames.is_some()) {
            self.presented(window.present()?)?;
        }
        Ok(())
    }
    fn should_wait(&self) -> bool {
        !self.stopped() && !(self.mapped && self.pending) && self.options.frames.is_none()
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn has_pending_frame(&self) -> bool {
        self.mapped && self.pending
    }
    fn presented(&mut self, outcome: HeadPresentation) -> Result<(), String> {
        self.summary.attempts = self.summary.attempts.checked_add(1).ok_or_else(|| {
            format!(
                "head frame count {}: expected an unused u64 count",
                self.summary.attempts
            )
        })?;
        if self.startup_ready {
            self.bounded_attempts += 1;
        }
        self.pending = outcome == HeadPresentation::SurfaceChanged;
        if outcome == HeadPresentation::Completed {
            self.summary.completed += 1;
        }
        Ok(())
    }
}
/// Run the owner loop and always retire the window, including failure paths.
/// Example: `run_window(&mut window, HeadOptions { frames: Some(3) })?` bounds a smoke run.
pub fn run_window(
    window: &mut dyn HeadWindow,
    options: HeadOptions,
) -> Result<HeadSummary, String> {
    run_window_with_owner(window, options, &mut IdleHeadWork)
}
/// Run the same native loop with document-owned services; example: `run_window_with_owner(window, options, owner)?`.
pub fn run_window_with_owner(
    window: &mut dyn HeadWindow,
    options: HeadOptions,
    owner: &mut dyn HeadWork,
) -> Result<HeadSummary, String> {
    let outcome = run_frames(window, options, owner);
    retire_head_run(outcome, owner, window)
}
pub(crate) fn retire_head_run(
    outcome: Result<HeadSummary, String>,
    owner: &mut dyn HeadWork,
    window: &mut dyn HeadWindow,
) -> Result<HeadSummary, String> {
    let outcome = combine_retirement(outcome, owner.finish());
    combine_retirement(outcome, window.finish())
}
pub(crate) fn combine_retirement<T>(
    outcome: Result<T, String>,
    retirement: Result<(), String>,
) -> Result<T, String> {
    match (outcome, retirement) {
        (Ok(summary), Ok(())) => Ok(summary),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(cleanup)) => Err(format!("head run: {error}; retirement: {cleanup}")),
    }
}
pub(crate) fn run_frames(
    window: &mut dyn HeadWindow,
    options: HeadOptions,
    owner: &mut dyn HeadWork,
) -> Result<HeadSummary, String> {
    let mut control = FrameControl::new(options);
    while !control.stopped() {
        let activity = run_owner_frame(window, owner, &mut control)?;
        if control.should_wait() && !activity.pending {
            control.pending |= window.wait(activity.wake_after)?;
        }
    }
    checked_summary(control.summary, options, control.closed)
}

pub(crate) fn run_frames_with_hook<D: HeadWork>(
    window: &mut dyn HeadWindow,
    options: HeadOptions,
    owner: &mut D,
    mut on_frame: impl FnMut(&mut dyn HeadWindow, &mut D) -> Result<bool, String>,
) -> Result<HeadSummary, String> {
    let mut control = FrameControl::new(options);
    while !control.stopped() {
        control.pending |= on_frame(window, owner)?;
        let activity = run_owner_frame(window, owner, &mut control)?;
        if control.should_wait() && !activity.pending {
            control.pending |= window.wait(activity.wake_after)?;
        }
    }
    checked_summary(control.summary, options, control.closed)
}
pub(crate) fn run_owner_frame(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    control: &mut FrameControl,
) -> Result<crate::HeadWorkStatus, String> {
    let inputs = window.events(64)?;
    owner.observe_window_capture_extent(window.window_capture_extent()?);
    let inputs_result = process_frame_inputs(window, owner, &inputs)?;
    control.pending |= inputs_result.changed;
    let mut activity = owner.poll_window(32, window)?;
    let notice_published = publish_command_notice(window, owner)?;
    let skip_post_gui = inputs_result.deferred_motion.is_none()
        && inputs_result.ran_gui
        && inputs_result.motion_only
        && !inputs_result.had_gui_actions
        && !activity.changed
        && !notice_published
        && owner
            .sketch_motion_fast_path()
            .is_some_and(|(_, skip)| skip);
    let gui = if skip_post_gui {
        HeadGuiUpdate {
            wake_after: inputs_result.wake_after,
            ..Default::default()
        }
    } else {
        gui::advance_gui(window, owner, inputs_result.deferred_motion.as_ref())?
    };
    control.pending |= gui.changed;
    // Deferred GUI input can dispatch after polling; drain its owner effects before idle.
    activity.pending |= !gui.actions.is_empty()
        || !gui.parameter_actions.is_empty()
        || inputs_result.had_gui_actions;
    activity.wake_after = earliest_wake(activity.wake_after, gui.wake_after);
    control.startup_ready = owner.startup_ready();
    control.pending |= activity.changed;
    if control.options.frames != Some(1) && owner.defer_scene_for_loading() {
        control.pending = true;
        activity.pending = true;
    } else {
        control.pending |= publish_owner_sketches(window, owner)?;
        control.pending |= publish_owner_scene(window, owner)?;
        owner.clear_document_loading();
        control.pending |= window.set_datum_planes(&owner.datum_planes()?)?;
        control.pending |= synchronize_sketch_view(window, owner)?;
        control.pending |= publish_sketch_preview(window, owner)?;
    }
    let closing = inputs.contains(&ViewportEvent::CloseRequested);
    let close_allowed = !closing || owner.close_allowed()?;
    if closing && !close_allowed {
        window.request_application_close_confirmation()?;
        activity.pending = true;
    }
    control.events(&inputs, close_allowed);
    if control.stopped() || gui.deferred {
        return Ok(activity);
    }
    if control.mapped {
        control.pending |= publish_window_capture_requests(window, owner)?;
    }
    control.frame(window)?;
    Ok(activity)
}
fn publish_window_capture_requests(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<bool, String> {
    if !window.window_capture_ready() {
        return Ok(false);
    }
    let requests = owner.take_window_capture_requests();
    if requests.is_empty() {
        return Ok(false);
    }
    window.request_window_captures(requests)?;
    Ok(true)
}
#[derive(Debug, Default)]
struct FrameInputResult {
    changed: bool,
    ran_gui: bool,
    motion_only: bool,
    had_gui_actions: bool,
    deferred_motion: Option<ViewportEvent>,
    wake_after: Option<std::time::Duration>,
}

fn process_frame_inputs(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    inputs: &[ViewportEvent],
) -> Result<FrameInputResult, String> {
    let mut changed = owner.process_live_window_inputs(&[], window)?;
    changed |= synchronize_sketch_view(window, owner)?;
    if inputs.is_empty() {
        return Ok(FrameInputResult {
            changed,
            ..Default::default()
        });
    }
    if changed || !window.has_gui_frame() {
        changed |= gui::advance_gui(window, owner, None)?.changed;
    }
    let mut ran_gui = false;
    let mut motion_only = true;
    let mut had_gui_actions = false;
    let mut deferred_motion = None;
    let mut wake_after = None;
    let mut index = 0;
    while index < inputs.len() {
        if window.batches_navigation_motion() {
            let end = ready_motion::tail(inputs, index, |_| true);
            changed |= ready_motion::navigate_unseen(window, owner, &inputs[index..end])?;
            index = end;
        } else {
            let end = ready_motion::tail(inputs, index, |pixel| {
                window.allows_ready_sketch_motion(pixel)
            });
            if end > index && ready_motion::owner_is_ready(owner)? {
                index = end;
            }
        }
        let event = inputs[index];
        index += 1;
        if event == ViewportEvent::CloseRequested {
            changed |= owner.cancel_spatial_pointer(window)?;
            motion_only = false;
            continue;
        }
        if let ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion { position, .. }) =
            event
            && index == inputs.len()
            && window.allows_ready_sketch_motion(position)
            && owner
                .sketch_motion_fast_path()
                .is_some_and(|(_, skip)| skip)
        {
            changed |= gui::dispatch_frame_input(window, owner, &event)?;
            deferred_motion = Some(event);
            break;
        }
        if !matches!(
            event,
            ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion { .. })
        ) {
            motion_only = false;
        }
        let event = owner.resolve_shortcut(event);
        let gui = gui::advance_gui(window, owner, Some(&event))?;
        ran_gui = true;
        had_gui_actions |= !gui.actions.is_empty() || !gui.parameter_actions.is_empty();
        wake_after = earliest_wake(wake_after, gui.wake_after);
        let shortcut = owner.take_shortcut_action();
        let shortcut = match shortcut {
            Some(
                action @ (oblikovati_gui::GuiShellAction::OpenExtrude
                | oblikovati_gui::GuiShellAction::Revolve(
                    oblikovati_gui::GuiRevolveAction::Open,
                )
                | oblikovati_gui::GuiShellAction::AssemblyPlacement(
                    oblikovati_gui::GuiAssemblyPlacementAction::FreeMove(
                        oblikovati_gui::GuiAssemblyFreeMoveAction::Start,
                    ),
                )),
            ) if !action.dispatchable(&owner.gui_command_state()?) => None,
            other => other,
        };
        changed |= gui.changed;
        if gui.consumed_input {
            changed |= window.set_tool_feedback(None)?;
            changed |= owner.clear_extrude_profile_hover();
            if matches!(event, ViewportEvent::Input(_) | ViewportEvent::Focus(false)) {
                changed |= owner.cancel_spatial_pointer(window)?;
            }
        }
        if window.extrude_profile_target().is_none() {
            changed |= owner.clear_extrude_profile_hover();
        }
        if !gui.consumed_input {
            if gui.sketch_double_click && gui::dispatch_sketch_double_click(window, owner, event)? {
                changed = true;
                motion_only = false;
                continue;
            }
            if let Some(action) = shortcut {
                changed |= gui::dispatch_shortcut_action(window, owner, &action)?;
                motion_only = false;
            } else {
                let (consumed, action) = owner.funnel_command_typing(event);
                if let Some(action) = action {
                    changed |= gui::dispatch_gui_action(window, owner, &action)?;
                    motion_only = false;
                } else if consumed {
                    changed = true;
                    motion_only = false;
                } else {
                    changed |= gui::dispatch_frame_input(window, owner, &event)?;
                }
            }
        }
    }
    Ok(FrameInputResult {
        changed,
        ran_gui,
        motion_only,
        had_gui_actions,
        deferred_motion,
        wake_after,
    })
}
fn checked_summary(
    summary: HeadSummary,
    options: HeadOptions,
    closed: bool,
) -> Result<HeadSummary, String> {
    if options.frames.is_some() && !closed && summary.completed == 0 {
        return Err(format!(
            "head smoke {:?}: expected at least one completed native frame",
            summary
        ));
    }
    Ok(summary)
}
#[cfg(test)]
mod tests;

fn report_authoring_result(
    window: &mut dyn HeadWindow,
    result: Result<bool, String>,
) -> Result<bool, String> {
    match result {
        Ok(changed) => Ok(changed),
        Err(cause) => {
            window.show_command_notice(crate::DesktopCommandNotice::AuthoringFailed { cause })?;
            Ok(true)
        }
    }
}
fn publish_owner_scene(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<bool, String> {
    let shader_changed = window.set_diagnostic_shader(owner.diagnostic_shader())?;
    let Some(update) = owner.take_scene()? else {
        return Ok(shader_changed);
    };
    window.submit_scene(update)?;
    Ok(true)
}

fn publish_command_notice(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<bool, String> {
    if let Some(notice) = owner.take_command_notice() {
        window.show_command_notice(notice)?;
        return Ok(true);
    }
    Ok(false)
}

fn publish_sketch_preview(
    window: &mut dyn HeadWindow,
    owner: &dyn HeadWork,
) -> Result<bool, String> {
    match window.set_sketch_preview(owner.sketch_preview().as_ref()) {
        Ok(changed) => Ok(changed),
        Err(cause) => {
            window.set_sketch_preview(None)?;
            window.show_command_notice(crate::DesktopCommandNotice::PreviewFailed { cause })?;
            Ok(true)
        }
    }
}

fn synchronize_sketch_view(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<bool, String> {
    let switched = window.set_view_slot(owner.view_slot())?;
    let restored = crate::camera_automation::sync_document_cameras(window, owner)?;
    match window.set_sketch_edit(owner.sketch_edit()) {
        Ok(changed) => Ok(changed || switched || restored),
        Err(cause) => {
            owner.decline_sketch_edit(cause)?;
            window.set_sketch_edit(None)?;
            Ok(true)
        }
    }
}

fn publish_owner_sketches(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<bool, String> {
    let Some(update) = owner.take_sketch_scene()? else {
        return Ok(false);
    };
    // A previous pointer hit belongs to the old sketch geometry (#4043).
    window.set_tool_feedback(None)?;
    window.submit_sketch_scene(update)?;
    Ok(true)
}

fn earliest_wake(
    left: Option<std::time::Duration>,
    right: Option<std::time::Duration>,
) -> Option<std::time::Duration> {
    left.into_iter().chain(right).min()
}

#[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
#[allow(dead_code)]
pub(crate) fn advance_gui_for_native_test(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    event: Option<&ViewportEvent>,
) -> Result<HeadGuiUpdate, String> {
    gui::advance_gui(window, owner, event)
}
