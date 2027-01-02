// SPDX-License-Identifier: GPL-2.0-only
//! Shared value types for `Workspace`: headless `CameraState` and typed `WorkspaceError`.

use oblikovati_api::types::{
    BASE_ENVIRONMENT, DisplayModeEnum, Environment, ORTHOGRAPHIC_PROJECTION, ProjectionTypeEnum,
    SHADED_WITH_EDGES_RENDERING, UPDATE_CHANNEL_STABLE, UpdateChannel,
};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_storage::{SavedPicture, ViewOptics};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub(crate) type ProducerDigestProvider = Box<dyn FnMut() -> Result<String, String>>;

/// Certification scope achieved by the `#4171` affine + nonlinear drag solver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CertifiedMoveScope {
    /// Exact rational affine KKT optimum with interval-verified rounded residuals.
    GlobalAffine,
    /// Nonlinear feasible target reached within tolerance.
    ExactFeasibleTarget,
    /// Strict local constrained minimum verified by LICQ, KKT stationarity, and positive reduced Hessian.
    LocalStrictMinimum { min_reduced_eigenvalue: f64 },
}

/// Read-only certified sketch move plan stored between `sketch.planMove` and `sketch.commitMove` (#4171).
#[derive(Clone, Debug)]
pub(crate) struct PendingSketchMovePlan {
    pub(crate) doc_id: DocumentId,
    pub(crate) doc_generation: u64,
    pub(crate) sketch: oblikovati_sketch::DocumentSketchId,
    pub(crate) certified: oblikovati_sketch::Sketch2D,
    /// The images that move, and how far in centimeters. No relation can hold an image.
    pub(crate) moved_images: (Vec<oblikovati_sketch::SketchEntityId>, [f64; 2]),
    pub(crate) changed: bool,
    pub(crate) scope: CertifiedMoveScope,
    pub(crate) max_constraint_residual: f64,
    pub(crate) kkt_residual: f64,
    pub(crate) tolerance: f64,
    pub(crate) parameter_updates: Vec<(String, String)>,
    pub(crate) dimension_changes: Vec<oblikovati_api::wire::SketchMoveDimensionChange>,
    pub(crate) geometric_changes: Vec<oblikovati_api::wire::SketchMoveGeometricChange>,
    pub(crate) requires_dim_approval: bool,
    pub(crate) requires_geom_approval: bool,
}

/// Auxiliary host, visual, and session state held inside [`crate::workspace_state::WorkspaceState`].
#[derive(Default)]
pub(crate) struct WorkspaceAuxState {
    pub(crate) in_place: Option<crate::in_place_session::InPlaceSession>,
    pub(crate) studio_lighting: crate::host::studio_lighting::StudioLightingState,
    pub(crate) live_clipping: crate::host::live_clipping::LiveClippingState,
    pub(crate) host_ext: crate::host::HostExtState,
    pub(crate) addin_events: crate::addin_events::AddInEventQueue,
    pub(crate) appearance_edit: Option<crate::appearance_editing::AppearanceEdit>,
    /// The drawing as it was at Copy Sheet, with the index of the sheet.
    pub(crate) copied_sheet: Option<(oblikovati_drawing::DrawingDocument, usize)>,
    pub(crate) copied_geometry: Option<crate::workspace_sketch_clipboard::CopiedGeometry>,
    /// A part with only the surfaces and curves of the last Copy or Cut.
    pub(crate) copied_objects: Option<oblikovati_part::PartDocument>,
    pub(crate) veiled: crate::workspace_simplify::VeiledComponents,
    /// The parts that use their own axes and not their construction plane, in this session.
    pub(crate) world_axes: std::collections::BTreeSet<DocumentId>,
    pub(crate) pickable: Option<crate::workspace_reference_layers::PickablePart>,
    pub(crate) sketch_pictures: crate::sketch_pictures::SketchPictureStore,
}

/// Auxiliary sketch session maps held inside [`WorkspaceSessionScalars`].
#[derive(Default)]
pub(crate) struct SketchSessionScalars {
    pub(crate) pending_sketch_moves: BTreeMap<String, PendingSketchMovePlan>,
    pub(crate) next_move_token: u64,
    pub(crate) sketch_wire_sessions: BTreeMap<DocumentId, oblikovati_sketch::SketchWireSession>,
    pub(crate) refused_dimension: Option<crate::workspace_sketch_choice::RefusedDimension>,
    pub(crate) measure: Option<crate::workspace_sketch_measure::SketchMeasure>,
}

/// Scalar flags and auxiliary session maps held inside [`crate::workspace_state::WorkspaceState`].
pub(crate) struct WorkspaceSessionScalars {
    pub(crate) active_document: Option<DocumentId>,
    /// The documents in the order of their last activation; the last one is in front.
    pub(crate) activation_order: Vec<DocumentId>,
    pub(crate) next_document_id: u64,
    pub(crate) camera_projection: ProjectionTypeEnum,
    pub(crate) document_cameras: BTreeMap<DocumentId, (CameraState, ProjectionTypeEnum)>,
    /// The picture for the next save of each document; `None` removes the saved picture.
    pub(crate) document_pictures: BTreeMap<DocumentId, Option<SavedPicture>>,
    pub(crate) display_mode: DisplayModeEnum,
    /// The display modes of the documents that are not in front.
    pub(crate) document_modes: BTreeMap<DocumentId, DisplayModeEnum>,
    pub(crate) shadows: oblikovati_api::wire::ShadowSettings,
    pub(crate) active_environment: Environment,
    pub(crate) update_channel: UpdateChannel,
    pub(crate) express_documents: BTreeSet<DocumentId>,
    /// Open only for the assemblies that use them; see `workspace_background`.
    pub(crate) background_documents: BTreeSet<DocumentId>,
    pub(crate) producer_digest_provider: Option<ProducerDigestProvider>,
    pub(crate) sketch: SketchSessionScalars,
    /// A changed parameter waits for an update by the user.
    pub(crate) defers_updates: bool,
}

impl Default for WorkspaceSessionScalars {
    fn default() -> Self {
        Self {
            active_document: None,
            activation_order: Vec::new(),
            next_document_id: 1,
            camera_projection: ORTHOGRAPHIC_PROJECTION,
            document_cameras: BTreeMap::new(),
            document_pictures: BTreeMap::new(),
            display_mode: SHADED_WITH_EDGES_RENDERING,
            document_modes: BTreeMap::new(),
            shadows: oblikovati_api::wire::ShadowSettings::default(),
            active_environment: BASE_ENVIRONMENT,
            update_channel: UPDATE_CHANNEL_STABLE,
            express_documents: BTreeSet::new(),
            background_documents: BTreeSet::new(),
            producer_digest_provider: None,
            sketch: SketchSessionScalars::default(),
            defers_updates: false,
        }
    }
}

impl WorkspaceSessionScalars {
    pub(crate) fn forget_document(&mut self, id: DocumentId) {
        self.document_cameras.remove(&id);
        self.document_modes.remove(&id);
        self.document_pictures.remove(&id);
    }

    pub(crate) fn note_active(&mut self, id: DocumentId) {
        self.active_document = Some(id);
        self.background_documents.remove(&id);
        self.activation_order.retain(|known| *known != id);
        self.activation_order.push(id);
    }

    /// The user goes back to the document that was in front before the closed one.
    pub(crate) fn next_after_close(&mut self, closed: DocumentId) -> Option<DocumentId> {
        self.activation_order.retain(|known| *known != closed);
        self.active_document = self.activation_order.last().copied();
        self.active_document
    }
}

/// Headless camera state owned by [`crate::Workspace`] so canonical `view.*` wire methods work
/// without a viewport.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraState {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub fov_degrees: f64,
    pub orthographic: bool,
    /// The scales and the clipping planes of the view. They are a part of the camera, thus the
    /// history of the view, the windows of a document and its file keep them together (#4405).
    #[serde(default)]
    pub optics: ViewOptics,
}

/// The view angle of a document without a camera of its own, in degrees. The scenarios of the view
/// tools show it (view-zoom-02, view-yaw-pitch-02). A file keeps the angle that it has.
const NEW_VIEW_ANGLE: f64 = 44.0;

impl Default for CameraState {
    fn default() -> Self {
        Self {
            eye: [10.0, 10.0, 10.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fov_degrees: NEW_VIEW_ANGLE,
            orthographic: true,
            optics: ViewOptics::default(),
        }
    }
}

/// Typed error returned by [`crate::Workspace`] lifecycle, I/O, and evaluation operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkspaceError {
    NotFound(String),
    Invalid(String),
    Io(String),
    Codec(String),
    Identity(String),
    Domain(String),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(m)
            | Self::Invalid(m)
            | Self::Io(m)
            | Self::Codec(m)
            | Self::Identity(m)
            | Self::Domain(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for WorkspaceError {}

impl From<DomainError> for WorkspaceError {
    fn from(value: DomainError) -> Self {
        Self::Domain(value.to_string())
    }
}
