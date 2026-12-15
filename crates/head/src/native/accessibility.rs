// SPDX-License-Identifier: GPL-2.0-only
//! Synchronize the native AT-SPI tree with the actual application bar.
use super::NativeHeadWindow;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use crate::accessibility::{
    actions::FrameRequest,
    frame::{FrameControl, FrameSemantics},
};
use oblikovati_viewport::ViewportEvent;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod requests;

impl NativeHeadWindow {
    #[cfg(target_arch = "wasm32")]
    pub(super) fn update_accessibility(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &oblikovati_gui::GuiCommandState,
        update: &mut crate::HeadGuiUpdate,
    ) -> Result<(), String> {
        let _ = (event, commands, update);
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    pub(super) fn update_accessibility(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &oblikovati_gui::GuiCommandState,
        update: &mut crate::HeadGuiUpdate,
    ) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        if matches!(event, Some(ViewportEvent::Resized(_))) {
            self.accessibility_bounds = self.view.window_screen_bounds()?;
        }
        let Some((controls, popup, focused, prompt)) =
            self.gui.as_ref().and_then(|gui| gui.frame_controls())
        else {
            return Ok(());
        };
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        let Some(accessibility) = self.accessibility.as_mut() else {
            return Ok(());
        };
        #[cfg(target_os = "macos")]
        if let Some(ViewportEvent::Focus(is_focused)) = event {
            accessibility.set_focus(*is_focused);
        }
        #[cfg(target_os = "linux")]
        let accessibility = &mut self.accessibility;
        let mut context = requests::RequestContext {
            view: &mut self.view,
            gui: &mut self.gui,
            notice: &mut self.command_notice,
            update,
            popup,
            focused,
            prompt: prompt.as_ref(),
            answered: false,
        };
        while let Some(request) = accessibility.next_request() {
            context.apply(request);
        }
        let window_width = f64::from(controls.bounds[2][2]).max(1.0);
        let ui_nodes = crate::runtime::accessibility_ui::collect_command_state_ui_nodes(
            commands,
            window_width,
        );
        let semantics = FrameSemantics {
            title: self.accessibility_title.clone(),
            maximized: commands.window_maximized,
            enabled: !popup,
            bounds: controls.bounds.map(|bounds| bounds.map(f64::from)),
            focused: controls.focused.and_then(frame_control),
            prompt,
            ui_nodes,
        };
        #[cfg(target_os = "linux")]
        {
            let [x1, y1, x2, y2] = self.accessibility_bounds.map(f64::from);
            accessibility.update(semantics, accesskit::Rect::new(x1, y1, x2, y2), focused);
        }
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        {
            let _ = (event, focused);
            accessibility.update(semantics);
        }
        Ok(())
    }
}
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn focus_target(control: FrameControl) -> oblikovati_gui::GuiAccessibleFocus {
    match control {
        FrameControl::Minimize => oblikovati_gui::GuiAccessibleFocus::Frame(0),
        FrameControl::Maximize => oblikovati_gui::GuiAccessibleFocus::Frame(1),
        FrameControl::Close => oblikovati_gui::GuiAccessibleFocus::Frame(2),
        FrameControl::Answer(choice) => oblikovati_gui::GuiAccessibleFocus::ClosePrompt(choice),
    }
}
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn frame_control(index: usize) -> Option<FrameControl> {
    match index {
        0 => Some(FrameControl::Minimize),
        1 => Some(FrameControl::Maximize),
        2 => Some(FrameControl::Close),
        _ => None,
    }
}
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn dispatch_control(control: FrameControl, update: &mut crate::HeadGuiUpdate) {
    match control {
        FrameControl::Minimize => {
            update.window_action = Some(oblikovati_gui::GuiWindowAction::Minimize)
        }
        FrameControl::Maximize => {
            update.window_action = Some(oblikovati_gui::GuiWindowAction::ToggleMaximize)
        }
        FrameControl::Close => update.actions.push(oblikovati_gui::GuiShellAction::Exit),
        FrameControl::Answer(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_actions_use_the_gui_close_and_window_paths() {
        let mut update = crate::HeadGuiUpdate::default();
        dispatch_control(FrameControl::Minimize, &mut update);
        assert_eq!(
            update.window_action,
            Some(oblikovati_gui::GuiWindowAction::Minimize)
        );
        dispatch_control(FrameControl::Maximize, &mut update);
        assert_eq!(
            update.window_action,
            Some(oblikovati_gui::GuiWindowAction::ToggleMaximize)
        );
        dispatch_control(FrameControl::Close, &mut update);
        assert_eq!(update.actions, vec![oblikovati_gui::GuiShellAction::Exit]);
        assert_eq!(frame_control(3), None);
        assert_eq!(
            focus_target(FrameControl::Maximize),
            oblikovati_gui::GuiAccessibleFocus::Frame(1)
        );
        assert_eq!(
            focus_target(FrameControl::Answer(
                oblikovati_gui::GuiClosePromptChoice::Cancel
            )),
            oblikovati_gui::GuiAccessibleFocus::ClosePrompt(
                oblikovati_gui::GuiClosePromptChoice::Cancel
            )
        );
    }
}
