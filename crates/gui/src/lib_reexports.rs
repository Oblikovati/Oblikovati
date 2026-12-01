// SPDX-License-Identifier: GPL-2.0-only
//! Public dialog type re-exports for `oblikovati-gui`.

pub use crate::coil_dialog::{
    GuiCoilAction, GuiCoilEditSeed, GuiCoilPreview, GuiCoilPreviewState, GuiCoilRequest,
};
pub use crate::content_center_dialog::{
    GuiContentCenterAction, GuiContentCenterCatalog, GuiContentCenterCategory,
    GuiContentCenterFamily, GuiContentCenterLookFor,
};
pub use crate::decal_dialog::{
    GuiDecalAction, GuiDecalEditSeed, GuiDecalImageCandidate, GuiDecalPreview,
    GuiDecalPreviewState, GuiDecalRequest,
};
pub use crate::derive_dialog::{
    GuiDeriveAction, GuiDeriveEditSeed, GuiDerivePreview, GuiDerivePreviewState, GuiDeriveRequest,
    GuiDeriveSourceSummary,
};
pub use crate::emboss_dialog::{
    GuiEmbossAction, GuiEmbossEditSeed, GuiEmbossPreview, GuiEmbossPreviewState, GuiEmbossRequest,
};
pub use crate::import_dialog::{
    GuiImportAction, GuiImportEditSeed, GuiImportPreview, GuiImportPreviewState, GuiImportRequest,
    GuiImportSourceSummary,
};
pub use crate::ipart_dialog::{GuiIpartAction, GuiIpartParameterCandidate};
pub use crate::revolve_dialog::{
    GuiRevolveAction, GuiRevolveEditSeed, GuiRevolveExtent, GuiRevolvePreview,
    GuiRevolvePreviewState, GuiRevolveRequest,
};
pub use crate::rib_dialog::{
    GuiRibAction, GuiRibEditSeed, GuiRibPreview, GuiRibPreviewState, GuiRibRequest,
    GuiRibSketchCandidate,
};
pub use crate::ruled_surface_dialog::{
    GuiRuledSurfaceAction, GuiRuledSurfaceArrow, GuiRuledSurfaceEditSeed, GuiRuledSurfacePick,
    GuiRuledSurfacePickTarget, GuiRuledSurfacePreview, GuiRuledSurfacePreviewState,
    GuiRuledSurfaceRequest,
};
pub use crate::sketch::acad_import::{
    GuiAcadImportUnit, GuiAcadUnitMode, GuiSketchAcadImportAction, GuiSketchAcadImportStage,
    GuiSketchAcadImportState,
};
pub use crate::sketch::edit_coordinate_system::{
    GuiSketchCoordAction, GuiSketchCoordState, GuiSketchCoordTarget, GuiSketchCoordView,
};
pub use crate::sketch::image_state::*;
pub use crate::sketch::sketch_doctor::{
    GuiCloseLoopPanel, GuiSketchDoctorAction, GuiSketchDoctorChecks, GuiSketchDoctorFinding,
    GuiSketchDoctorHighlight, GuiSketchDoctorKind, GuiSketchDoctorModal, GuiSketchDoctorPanel,
    GuiSketchDoctorStage, GuiSketchDoctorState, GuiSketchDoctorTreatment,
};
pub use crate::unwrap_dialog::{
    GuiUnwrapAction, GuiUnwrapEdgeMode, GuiUnwrapEditSeed, GuiUnwrapFacePick, GuiUnwrapPreview,
    GuiUnwrapPreviewState, GuiUnwrapRequest,
};
