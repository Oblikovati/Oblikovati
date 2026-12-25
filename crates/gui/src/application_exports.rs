// SPDX-License-Identifier: GPL-2.0-only
//! Re-exports of application workspace, viewport orientation, and document creation GUI types.

pub use crate::application::document_creation::{
    template_previews::GuiTemplateSheet,
    templates::{
        GuiDocumentTemplate, GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind,
        GuiTemplateMaterial, GuiTemplateMaterialEntry, GuiTemplateUnits,
    },
};
pub use crate::application::document_opening::GuiInspectedFile;
pub use crate::application::document_tabs::tiles::{GuiWindowArrangement, GuiWindowTile};
pub use crate::application::document_tabs::windows::{GuiDocumentWindow, active_window_name};
pub use crate::application::home_recent_documents::{GuiRecentAction, GuiRecentDocument};
pub use crate::application::quick_access_toolbar::plane_selection::{
    GuiOriginPlane, GuiOriginPlaneKind,
};
pub use crate::application::viewport_orientation::{
    GuiCubeFace, GuiNavigationMode, GuiOrientCommand, GuiOrientationLayout, GuiViewAxes,
    GuiViewCommand, GuiViewProjection, GuiViewStep,
};
pub use crate::application::workspace_layout::{
    body_properties::{GuiAppearanceChoice, GuiBodyPhysical},
    browser_origin::GuiOriginAxis,
    object_visibility::GuiOverlayCategory,
};
pub use crate::declarative::icon_bank_cache::{
    install_portable_icon_bank, take_newly_composed_icon_bank,
};
