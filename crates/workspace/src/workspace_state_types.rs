// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary state containers and sketch-move types owned by [`crate::workspace_state::WorkspaceState`].

use crate::types::CameraState;
use oblikovati_api::types::{
    BASE_ENVIRONMENT, DisplayModeEnum, Environment, ORTHOGRAPHIC_PROJECTION, ProjectionTypeEnum,
    SHADED_WITH_EDGES_RENDERING, UPDATE_CHANNEL_STABLE, UpdateChannel,
};
use oblikovati_foundation::{DocumentId, GuidSource, SystemGuidSource};
use std::collections::{BTreeMap, BTreeSet};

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

/// Viewport rendering, projection, shadow, and lighting state owned by [`crate::workspace_state::WorkspaceState`].
pub(crate) struct DisplayWorkspaceState {
    pub(crate) camera_projection: ProjectionTypeEnum,
    pub(crate) document_cameras: BTreeMap<DocumentId, (CameraState, ProjectionTypeEnum)>,
    pub(crate) display_mode: DisplayModeEnum,
    pub(crate) shadows: oblikovati_api::wire::ShadowSettings,
    pub(crate) studio_lighting: crate::host::studio_lighting::StudioLightingState,
}

impl Default for DisplayWorkspaceState {
    fn default() -> Self {
        Self {
            camera_projection: ORTHOGRAPHIC_PROJECTION,
            document_cameras: BTreeMap::new(),
            display_mode: SHADED_WITH_EDGES_RENDERING,
            shadows: oblikovati_api::wire::ShadowSettings::default(),
            studio_lighting: Default::default(),
        }
    }
}

/// Session identity, environment, updater, and express-mode state owned by [`crate::workspace_state::WorkspaceState`].
pub(crate) struct SessionMetaState {
    pub(crate) next_document_id: u64,
    pub(crate) active_environment: Environment,
    pub(crate) update_channel: UpdateChannel,
    pub(crate) express_documents: BTreeSet<DocumentId>,
    pub(crate) producer_digest_provider: Option<ProducerDigestProvider>,
    pub(crate) guid_source: Box<dyn GuidSource>,
}

impl Default for SessionMetaState {
    fn default() -> Self {
        Self {
            next_document_id: 1,
            active_environment: BASE_ENVIRONMENT,
            update_channel: UPDATE_CHANNEL_STABLE,
            express_documents: BTreeSet::new(),
            producer_digest_provider: None,
            guid_source: Box::new(SystemGuidSource),
        }
    }
}

/// Interactive sketch drag-plan and wire-session state owned by [`crate::workspace_state::WorkspaceState`].
#[derive(Default)]
pub(crate) struct SketchWorkspaceState {
    pub(crate) pending_sketch_moves: BTreeMap<String, PendingSketchMovePlan>,
    pub(crate) next_move_token: u64,
    pub(crate) sketch_wire_sessions: BTreeMap<DocumentId, oblikovati_sketch::SketchWireSession>,
}
