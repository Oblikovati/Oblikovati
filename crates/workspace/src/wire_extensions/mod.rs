// SPDX-License-Identifier: GPL-2.0-only
//! Session state of wire methods that have no other owner in the workspace (#4308): color styles,
//! client graphics, highlight sets, add-in surfaces and messages, gizmos, help, logs, sheet-metal
//! rules, and point clouds. A method has one owner: the document, preference, and view handlers in
//! `host` are first, and this module gets only the methods that they do not have.

mod shell_ui;
mod unsupported;
mod views_styles;
mod w3a;

use oblikovati_api::{Error, types::Point};
use oblikovati_parameters::ParameterSheet;
use std::collections::{BTreeMap, BTreeSet};

/// Read-only document lookup boundary implemented by the workspace host.
pub(crate) trait WorkspaceWireDocAccess {
    /// Active part document identifier, or an error if the active document is not a part.
    fn active_part_document(&self) -> Result<u64, Error>;
    /// Active sheet-metal part document identifier and its parameter sheet.
    fn active_sheet_metal_part(&self) -> Result<(u64, &ParameterSheet), Error>;
}

/// Combined stateful wire extensions hosted by [`crate::WorkspaceHost`].
#[derive(Default)]
pub(crate) struct WorkspaceWireExtensions {
    views_styles: views_styles::ViewsStylesState,
    messaging: shell_ui::messaging::MessagingState,
    pub(crate) panels: shell_ui::panels::PanelStore,
    surfaces: shell_ui::surfaces::SurfacesState,
    browser_panes: shell_ui::browser_panes::BrowserPanesState,
    scene_gizmos: shell_ui::scene_gizmos::SceneGizmosState,
    pub(crate) host_services: shell_ui::host_services::HostServicesState,
    sheet_metal: BTreeMap<u64, w3a::sheet_metal::SheetMetalRuleState>,
    point_clouds: BTreeMap<u64, Vec<w3a::point_clouds::PointCloudRecord>>,
}

impl WorkspaceWireExtensions {
    const METHOD_GROUPS: &'static [&'static [&'static str]] = &[
        &views_styles::STYLES_METHODS,
        &views_styles::CLIENT_GRAPHICS_METHODS,
        &views_styles::HIGHLIGHT_SET_METHODS,
        &shell_ui::messaging::ERROR_METHODS,
        &shell_ui::messaging::PROGRESS_METHODS,
        &shell_ui::messaging::BALLOON_TIP_METHODS,
        &shell_ui::messaging::PROMPT_METHODS,
        &shell_ui::panels::DOCKABLE_WINDOW_METHODS,
        &shell_ui::panels::TASK_PANEL_METHODS,
        &shell_ui::panels::MODAL_DIALOG_METHODS,
        &shell_ui::surfaces::MINI_TOOLBAR_METHODS,
        &shell_ui::surfaces::DIALOG_METHODS,
        &shell_ui::browser_panes::BROWSER_METHODS,
        &shell_ui::scene_gizmos::TRIAD_METHODS,
        &shell_ui::scene_gizmos::MANIPULATOR_METHODS,
        &shell_ui::host_services::ADDIN_METHODS,
        &shell_ui::host_services::HELP_METHODS,
        &shell_ui::host_services::LOG_METHODS,
        &w3a::sheet_metal::SHEET_METAL_METHODS,
        &w3a::point_clouds::POINT_CLOUD_METHODS,
    ];

    /// Append every wire method that this module serves to `target`. The methods of
    /// [`unsupported`] are not in the list, because a call to them always fails.
    pub(crate) fn extend_supported_methods(target: &mut BTreeSet<String>) {
        for &method in Self::METHOD_GROUPS.iter().copied().flatten() {
            target.insert(method.to_owned());
        }
    }

    /// Append one wire-call record to the log that `logs.tail` reads.
    pub(crate) fn record_log(&mut self, level: &str, method: &str, ok: bool, message: String) {
        self.host_services.record_log(level, method, ok, message);
    }

    /// Dispatch any wire extension method against `docs`.
    pub(crate) fn dispatch_all(
        &mut self,
        docs: &dyn WorkspaceWireDocAccess,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.dispatch_part_records(docs, method, request)
            .or_else(|| self.views_styles.dispatch(method, request))
            .or_else(|| self.messaging.dispatch(method, request))
            .or_else(|| self.panels.dispatch(method, request))
            .or_else(|| self.surfaces.dispatch(method, request))
            .or_else(|| self.browser_panes.dispatch(method, request))
            .or_else(|| self.scene_gizmos.dispatch(method, request))
            .or_else(|| self.host_services.dispatch(method, request))
            .or_else(|| unsupported::refuse(method).map(Err))
    }

    /// Fit a plane to the point cloud `name` of `part`; the host makes the work plane from it.
    pub(crate) fn fitted_cloud_plane(
        &self,
        part: u64,
        name: &str,
    ) -> Result<(Point, Point), Error> {
        let clouds = self.point_clouds.get(&part).map(Vec::as_slice);
        w3a::point_clouds::fitted_plane(clouds.unwrap_or_default(), name)
    }

    fn dispatch_part_records(
        &mut self,
        docs: &dyn WorkspaceWireDocAccess,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        if w3a::sheet_metal::SHEET_METAL_METHODS.contains(&method) {
            let rules = &mut self.sheet_metal;
            return Some(w3a::sheet_metal::dispatch(docs, rules, method, request));
        }
        if w3a::point_clouds::POINT_CLOUD_METHODS.contains(&method) {
            let clouds = &mut self.point_clouds;
            return Some(w3a::point_clouds::dispatch(docs, clouds, method, request));
        }
        None
    }
}
