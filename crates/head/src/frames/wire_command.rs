// SPDX-License-Identifier: GPL-2.0-only
use super::{
    HeadWindow, HeadWork, gui::dispatch_action, publish_owner_scene, synchronize_sketch_view,
};
use oblikovati_api::{
    Error,
    wire::{ExecuteCommandArgs, METHOD_COMMANDS_EXECUTE, OKResult},
};
use oblikovati_automation::{decode_wire_arguments, encode_wire_reply};
use oblikovati_gui::{GuiShellAction, GuiViewCommand};

pub(crate) fn execute_command(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ExecuteCommandArgs = decode_wire_arguments(METHOD_COMMANDS_EXECUTE, request)?;
    let action = GuiShellAction::from_command_id(&args.id).ok_or_else(|| {
        Error(format!(
            "desktop command {:?}: expected a supported command ID",
            args.id
        ))
    })?;
    if !action.dispatchable(&owner.gui_command_state().map_err(Error)?) {
        return Err(Error(format!(
            "desktop command {:?}: disabled in the current context",
            args.id
        )));
    }
    if matches!(
        action,
        GuiShellAction::Home | GuiShellAction::ViewCommand(GuiViewCommand::FitAll)
    ) {
        // An add-in may have created geometry earlier in this owner poll.
        synchronize_sketch_view(window, owner).map_err(Error)?;
        publish_owner_scene(window, owner).map_err(Error)?;
    }
    dispatch_action(window, owner, &action, |_, result| result).map_err(Error)?;
    encode_wire_reply(&OKResult { ok: true })
}

/// Synchronize owner part/sketch evaluation slots after an external automation wire mutation.
pub(crate) fn sync_after_wire_rpc(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<(), String> {
    let _ = owner.poll_window(32, window)?;
    let _ = super::publish_owner_sketches(window, owner)?;
    let _ = publish_owner_scene(window, owner)?;
    owner.clear_document_loading();
    let _ = window.set_datum_planes(&owner.datum_planes()?)?;
    let _ = synchronize_sketch_view(window, owner)?;
    let _ = super::publish_sketch_preview(window, owner)?;
    Ok(())
}

/// Synchronize owner part/sketch evaluation slots and settle one GUI/AccessKit pass after TCP wire RPC.
pub(crate) fn settle_after_wire_rpc(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<(), String> {
    sync_after_wire_rpc(window, owner)?;
    let _ = settle_gui_frames(window, owner)?;
    Ok(())
}

/// Synchronize `NativeHeadWindow` + `DesktopOwner` 3D Sketch edit state after `sketch3d.edit`/`exitEdit`.
pub(crate) fn dispatch_spatial_sketch_wire_edit(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    sketch_id: Option<u64>,
) -> Result<(), String> {
    use oblikovati_gui::GuiSpatialSketchAction;
    use oblikovati_model::document_sketch::DocumentSketchId;
    let action = match sketch_id {
        Some(raw) => {
            GuiShellAction::SpatialSketch(GuiSpatialSketchAction::Edit(DocumentSketchId(raw)))
        }
        None => GuiShellAction::SpatialSketch(GuiSpatialSketchAction::Finish),
    };
    dispatch_action(window, owner, &action, |_, result| result).map(|_| ())
}

/// Flush pending scene/sketch/GUI updates and present a settled frame before capture.
pub(crate) fn flush_and_capture_png(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    path: &std::path::Path,
) -> Result<[u32; 2], String> {
    sync_after_wire_rpc(window, owner)?;
    settle_and_present_frame(window, owner)?;
    window.capture_window_png_sync(path)
}

fn settle_gui_frames(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<bool, String> {
    for _ in 0..6 {
        let update = super::gui::advance_gui(window, owner, None)?;
        if !update.deferred && update.wake_after != Some(std::time::Duration::ZERO) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn settle_and_present_frame(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Result<(), String> {
    for _ in 0..4 {
        for event in window.events(64)? {
            let _ = super::gui::advance_gui(window, owner, Some(&event))?;
        }
        if settle_gui_frames(window, owner)?
            && window.present()? == super::HeadPresentation::Completed
        {
            return Ok(());
        }
    }
    Err("wire capture: expected settled GUI and completed window presentation".into())
}

/// Dispatch a native menu command ID (`File.Save`, `Edit.Undo`, `Edit.Redo`, etc.) if enabled.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn dispatch_native_menu_command(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    id: &str,
) -> Result<bool, String> {
    let Some(action) = GuiShellAction::from_command_id(id) else {
        return Ok(false);
    };
    if !action.dispatchable(&owner.gui_command_state()?) {
        return Ok(false);
    }
    dispatch_action(window, owner, &action, |_, result| result)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HeadPresentation, work_idle::IdleHeadWork};
    use oblikovati_viewport::ViewportEvent;
    use std::time::Duration;

    struct DummyWindow;
    impl HeadWindow for DummyWindow {
        fn events(&mut self, _: usize) -> Result<Vec<ViewportEvent>, String> {
            Ok(Vec::new())
        }
        fn present(&mut self) -> Result<HeadPresentation, String> {
            Ok(HeadPresentation::Completed)
        }
        fn wait(&mut self, _: Option<Duration>) -> Result<bool, String> {
            Ok(false)
        }
        fn finish(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn native_menu_command_resolves_standard_macos_items_and_ignores_unknown() {
        let mut window = DummyWindow;
        let mut owner = IdleHeadWork;
        for id in ["File.Save", "Edit.Undo", "Edit.Redo"] {
            assert!(GuiShellAction::from_command_id(id).is_some(), "{id}");
            assert!(
                crate::frames::dispatch_native_menu_command(&mut window, &mut owner, id).is_ok(),
                "{id}"
            );
        }
        assert!(
            !crate::frames::dispatch_native_menu_command(&mut window, &mut owner, "Unknown.Menu")
                .unwrap()
        );
    }

    struct SettlingCaptureWindow {
        gui_frames: usize,
        presents: usize,
        captured: bool,
    }
    impl HeadWindow for SettlingCaptureWindow {
        fn events(&mut self, _: usize) -> Result<Vec<ViewportEvent>, String> {
            Ok(Vec::new())
        }
        fn gui_frame(
            &mut self,
            _: Option<&ViewportEvent>,
            _: &oblikovati_gui::GuiCommandState,
        ) -> Result<crate::HeadGuiUpdate, String> {
            self.gui_frames += 1;
            let deferred = self.gui_frames == 1;
            Ok(crate::HeadGuiUpdate {
                deferred,
                wake_after: deferred.then_some(Duration::ZERO),
                ..Default::default()
            })
        }
        fn present(&mut self) -> Result<HeadPresentation, String> {
            self.presents += 1;
            Ok(if self.presents == 1 {
                HeadPresentation::SurfaceChanged
            } else {
                HeadPresentation::Completed
            })
        }
        fn capture_window_png_sync(&mut self, _: &std::path::Path) -> Result<[u32; 2], String> {
            self.captured = true;
            Ok([1280, 720])
        }
        fn wait(&mut self, _: Option<Duration>) -> Result<bool, String> {
            Ok(false)
        }
        fn finish(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn flush_and_capture_settles_deferred_gui_and_surface_change() {
        let mut window = SettlingCaptureWindow {
            gui_frames: 0,
            presents: 0,
            captured: false,
        };
        let mut owner = IdleHeadWork;
        let extent =
            flush_and_capture_png(&mut window, &mut owner, std::path::Path::new("out.png"))
                .unwrap();
        assert_eq!(extent, [1280, 720]);
        assert!(window.captured);
        assert_eq!(window.gui_frames, 3);
        assert_eq!(window.presents, 2);
    }
}
