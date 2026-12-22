// SPDX-License-Identifier: GPL-2.0-only
use super::*;

pub(super) fn apply_home_requests(
    home: &mut crate::application::home_recent_documents::HomeWorkspace,
    files: &mut crate::files::GuiDocumentFiles,
) -> Option<String> {
    let requests = std::mem::take(&mut home.requests);
    if requests.new_document {
        files.request_new();
    }
    if requests.open_document {
        files.request_open();
    }
    requests.file_properties
}
/// The toolbar and ribbon ask; the owners that can answer are the engine's other parts.
pub(super) fn apply_quick_access(
    toolbar: &mut crate::application::quick_access_toolbar::QuickAccessToolbar,
    files: &mut crate::files::GuiDocumentFiles,
    sketch_support: (
        &mut crate::application::quick_access_toolbar::plane_selection::PlaneSelection,
        &mut crate::application::workspace_layout::WorkspaceLayout,
    ),
    parameters: (
        &mut crate::parameters::GuiParameterEditor,
        &crate::GuiCommandState,
    ),
    selected: &mut Vec<GuiShellAction>,
) {
    let (planes, workspace) = sketch_support;
    let requests = toolbar.take_requests();
    if requests.new_document {
        files.request_new();
    }
    if requests.open_document {
        files.request_open();
    }
    if requests.open_parameters {
        parameters.0.open(parameters.1.document);
    }
    let _ = workspace;
    if requests.choose_plane
        || requests.choose_plane_for_extrude
        || selected.contains(&GuiShellAction::ChooseSketchPlane)
        || selected.contains(&GuiShellAction::ChooseSketchPlaneForExtrude)
    {
        if let Some(plane) = workspace.take_selected_origin_plane() {
            planes.active = false;
            selected.push(GuiShellAction::StartSketchOn(plane));
        } else {
            planes.active = true;
        }
    }
}
