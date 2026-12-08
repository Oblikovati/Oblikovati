// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::addin_discovery::{NativeAddInDirectoryReader, addin_directory, discover_addins};
use crate::runtime::native_automation::NativeAutomation;
use crate::{HeadWork, NativeAddInDesktop, ScriptDocumentOwner};
use std::path::PathBuf;
pub(super) fn run_startup_with_automation(
    window: &mut NativeHeadWindow,
    mut owner: NativeDesktopOwner,
    options: HeadOptions,
    documents: &[PathBuf],
    listen: Option<&str>,
) -> Result<HeadSummary, String> {
    let (libraries, engine, mut automation) = match prepare_startup_profile(window, listen) {
        Ok(profile) => profile,
        Err(cause) => return crate::frames::retire_head_run(Err(cause), &mut owner, window),
    };
    window.set_software_update_snapshot(automation.snapshot(false));
    automation.start_background_update_check();
    if libraries.is_empty() {
        return run_plain_scripts(window, owner, engine, options, documents, &mut automation);
    }
    let outcome = run_addin_frames(
        window,
        &mut owner,
        options,
        documents,
        libraries,
        engine,
        &mut automation,
    );
    crate::frames::retire_head_run(outcome, &mut owner, window)
}

fn prepare_startup_profile(
    window: &mut NativeHeadWindow,
    listen: Option<&str>,
) -> Result<
    (
        Vec<PathBuf>,
        oblikovati_script::IsolatedLuaEngine,
        NativeAutomation,
    ),
    String,
> {
    let libraries = startup_libraries(window)?;
    let engine = native_script_engine()?;
    let automation = NativeAutomation::new(listen, window.wake.clone())?;
    Ok((libraries, engine, automation))
}

fn run_plain_scripts(
    window: &mut NativeHeadWindow,
    owner: NativeDesktopOwner,
    engine: oblikovati_script::IsolatedLuaEngine,
    options: HeadOptions,
    documents: &[PathBuf],
    automation: &mut NativeAutomation,
) -> Result<HeadSummary, String> {
    let mut scripts =
        crate::DesktopScripts::new(owner, engine, oblikovati_script::ScriptLimits::gui());
    let outcome = crate::startup::open_startup_documents(&mut scripts, documents)
        .and_then(|()| run_scripts_with_automation(window, options, &mut scripts, automation));
    crate::frames::retire_head_run(outcome, &mut scripts, window)
}

fn run_scripts_with_automation<D: ScriptDocumentOwner>(
    window: &mut NativeHeadWindow,
    options: HeadOptions,
    scripts: &mut crate::DesktopScripts<D>,
    automation: &mut NativeAutomation,
) -> Result<HeadSummary, String> {
    crate::frames::run_frames_with_hook(window, options, scripts, |win, host| {
        step_automation_hook(win, host, automation)
    })
}

fn step_automation_hook<D: ScriptDocumentOwner>(
    window: &mut dyn HeadWindow,
    scripts: &mut crate::DesktopScripts<D>,
    automation: &mut NativeAutomation,
) -> Result<bool, String> {
    let mut changed = false;
    let dirty = has_dirty_docs(scripts);
    if let Some((snap, _detail)) = automation.poll_background_update(dirty) {
        window.set_software_update_snapshot(snap);
        changed = true;
    }
    #[cfg(target_os = "macos")]
    {
        changed |= drain_macos_native_lifecycle(window, scripts)?;
    }
    changed |= drain_declarative_updater_events(window, dirty, automation)?;
    let mut sync_capture = |win: &mut dyn HeadWindow, owner: &mut D, path: &std::path::Path| {
        crate::frames::flush_and_capture_png(win, owner, path)
    };
    let rpc = automation.drain_rpc(window, scripts.document_owner_mut(), &mut sync_capture)?;
    if let Some(snap) = rpc.latest_update_snapshot {
        window.set_software_update_snapshot(snap);
    }
    if rpc.request_exit {
        let _ = window.request_close()?;
    }
    Ok(changed || rpc.changed)
}

fn drain_declarative_updater_events(
    window: &mut dyn HeadWindow,
    dirty: bool,
    automation: &mut NativeAutomation,
) -> Result<bool, String> {
    let mut changed = false;
    for event in window.take_declarative_events() {
        let eff = automation.handle_declarative_event(&event, dirty);
        if let Some(snap) = eff.snapshot {
            window.set_software_update_snapshot(snap);
            changed = true;
        }
        if eff.open_modal {
            window.open_software_update_modal();
            changed = true;
        }
        if eff.request_exit {
            let _ = window.request_close()?;
            changed = true;
        }
    }
    Ok(changed)
}

#[cfg(target_os = "macos")]
fn drain_macos_native_lifecycle<D: ScriptDocumentOwner>(
    window: &mut dyn HeadWindow,
    scripts: &mut crate::DesktopScripts<D>,
) -> Result<bool, String> {
    let mut changed = false;
    let opened = oblikovati_viewport::drain_macos_open_documents();
    if !opened.is_empty() {
        crate::startup::open_startup_documents(scripts, &opened)?;
        changed = true;
    }
    for cmd in oblikovati_viewport::drain_macos_menu_commands() {
        if cmd == "Help.CheckForUpdates" {
            window.open_software_update_modal();
            changed = true;
        } else {
            changed |= crate::frames::dispatch_native_menu_command(
                window,
                scripts.document_owner_mut(),
                &cmd,
            )?;
        }
    }
    Ok(changed)
}

fn has_dirty_docs<D: ScriptDocumentOwner>(scripts: &mut crate::DesktopScripts<D>) -> bool {
    scripts
        .gui_command_state()
        .is_ok_and(|state| state.documents.iter().any(|doc| doc.dirty))
}
fn startup_libraries(window: &mut NativeHeadWindow) -> Result<Vec<PathBuf>, String> {
    let override_path = std::env::var_os("OBK_ADDINS_DIR");
    let directory = addin_directory(override_path.as_deref(), std::env::current_exe());
    let libraries = match discover_addins(&NativeAddInDirectoryReader, &directory) {
        Ok(libraries) => libraries,
        Err(cause) => {
            window.show_command_notice(crate::DesktopCommandNotice::AddInStartupFailed {
                library: directory,
                cause,
            })?;
            Vec::new()
        }
    };
    Ok(libraries)
}
fn run_addin_frames<D: ScriptDocumentOwner>(
    window: &mut NativeHeadWindow,
    owner: &mut D,
    options: HeadOptions,
    documents: &[PathBuf],
    libraries: Vec<PathBuf>,
    engine: oblikovati_script::IsolatedLuaEngine,
    automation: &mut NativeAutomation,
) -> Result<HeadSummary, String> {
    let mut services = NativeAddInDesktop::new(
        owner,
        Default::default(),
        NativeOwnerWake(window.wake.clone()),
    )?;
    // The application trusts extensions in its selected add-in directory, as in Go startup.
    let startup = unsafe { services.begin_startup(libraries) };
    let mut scripts = native_catalog_console(services, engine);
    let outcome = startup
        .and_then(|()| crate::startup::open_startup_documents(&mut scripts, documents))
        .and_then(|()| run_scripts_with_automation(window, options, &mut scripts, automation));
    crate::frames::combine_retirement(outcome, scripts.finish())
}

fn native_catalog_console<D: ScriptDocumentOwner>(
    services: D,
    engine: oblikovati_script::IsolatedLuaEngine,
) -> crate::DesktopScripts<D> {
    crate::DesktopScripts::with_methods(
        services,
        engine,
        oblikovati_script::ScriptLimits::gui(),
        native_catalog_methods(),
    )
}

pub(super) fn native_catalog_methods() -> Vec<String> {
    let mut methods = oblikovati_automation::file_host_methods();
    methods.extend([
        oblikovati_api::wire::METHOD_ADD_INS_LIST.into(),
        oblikovati_api::wire::METHOD_ADD_INS_GET.into(),
    ]);
    methods.sort();
    methods.dedup();
    methods
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_console_inventory_adds_only_read_only_catalog_methods() {
        let mut expected = oblikovati_automation::file_host_methods();
        expected.extend([
            oblikovati_api::wire::METHOD_ADD_INS_LIST.into(),
            oblikovati_api::wire::METHOD_ADD_INS_GET.into(),
        ]);
        expected.sort();
        expected.dedup();
        assert_eq!(super::native_catalog_methods(), expected);
    }

    #[test]
    fn native_console_inventory_exposes_all_v0_168_addin_ui_methods() {
        use oblikovati_api::wire::*;
        let methods = super::native_catalog_methods();
        for method in [
            METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
            METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
            METHOD_UI_EXIT_PARALLEL_ENVIRONMENT,
            METHOD_UI_SET_WORKSPACE_LAYOUT,
            METHOD_UI_GET_WORKSPACE_LAYOUT,
            METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS,
            METHOD_DOCKABLE_WINDOWS_APPEND_LOG,
            METHOD_TASK_PANEL_UPDATE,
            METHOD_DIALOGS_SHOW_MODAL,
            METHOD_DIALOGS_UPDATE_MODAL,
            METHOD_DIALOGS_CLOSE_MODAL,
            METHOD_CLIENT_GRAPHICS_SET_LEGEND,
            METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
            METHOD_CLIENT_GRAPHICS_LIST_LEGENDS,
            METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS,
        ] {
            assert!(
                methods.iter().any(|entry| entry == method),
                "native_catalog_methods missing {method}"
            );
        }
    }
}
