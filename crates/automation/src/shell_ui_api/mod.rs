// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3D UI/host/shell `Oblikovati.API` namespaces backed by headless session state (#4217).

pub mod command_line;
pub mod host_services;
pub mod messaging;
pub mod options_ext;
pub mod parallel_envs;
pub mod scene_gizmos;
pub mod surfaces;
mod surfaces_ext;
pub mod ui_commands;

use crate::brep_host::TransientBrepStore;
use oblikovati_api::Error;
use oblikovati_model::{identity::GuidSource, keymap::Keymap};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Combined headless state for all Wave 3D UI/host/shell namespaces.
#[derive(Default)]
pub(crate) struct ShellUiState {
    messaging: messaging::MessagingState,
    surfaces: surfaces::SurfacesState,
    ui_commands: ui_commands::UiCommandsState,
    scene_gizmos: scene_gizmos::SceneGizmosState,
    host_services: host_services::HostServicesState,
    options: options_ext::HeadlessOptionsState,
}

impl ShellUiState {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        source: &mut dyn GuidSource,
        version: &str,
        transient_brep: &mut TransientBrepStore<'_>,
        keymap: Option<&Keymap>,
        has_injected_sketch_prefs: bool,
        has_injected_part_prefs: bool,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        let reply = self
            .messaging
            .dispatch(method, request)
            .or_else(|| self.surfaces.dispatch(method, request))
            .or_else(|| self.ui_commands.dispatch(files, method, request))
            .or_else(|| {
                self.scene_gizmos
                    .dispatch(files, source, version, method, request)
            })
            .or_else(|| {
                self.host_services
                    .dispatch(files, transient_brep, keymap, method, request)
            })
            .or_else(|| {
                self.options.dispatch(
                    has_injected_sketch_prefs,
                    has_injected_part_prefs,
                    method,
                    request,
                )
            });
        if let Some(ref outcome) = reply {
            match outcome {
                Ok(_) => self
                    .host_services
                    .record_log("info", method, true, String::new()),
                Err(err) => self
                    .host_services
                    .record_log("error", method, false, err.0.clone()),
            }
        }
        reply
    }
}
