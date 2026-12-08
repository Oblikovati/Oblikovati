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

/// Flush pending scene/sketch/GUI updates and present one frame before a synchronous capture.
pub(crate) fn flush_and_capture_png(
    window: &mut dyn HeadWindow,
    owner: &mut dyn HeadWork,
    path: &std::path::Path,
) -> Result<[u32; 2], String> {
    sync_after_wire_rpc(window, owner)?;
    let _ = super::gui::advance_gui(window, owner, None)?;
    let _ = window.present()?;
    window.capture_window_png_sync(path)
}
