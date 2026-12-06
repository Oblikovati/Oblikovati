// SPDX-License-Identifier: GPL-2.0-only
//! Part Bounded Context: encapsulated `PartDocument` aggregate root, `PartFeatureGraph`,
//! backward-compatible `.opd` codec, and single checkpointed Martensite `PartEvaluationService`.

mod codec;
mod design_view;
mod document;
mod eval;
mod graph;
mod ipart_factory;
mod kernel;
mod model_state;
mod origin_visibility;
mod tolerances;

// --- Clean Bounded-Context Public Facade (37 items <= 40 ceiling, zero leaked Martensite handles) ---
pub use codec::PartCodec;
pub use design_view::{
    PartDesignView, PartDesignViewSection, PartDesignViews, SectionPlaneSpec, SectionViewMode,
};
pub use document::PartDocument;
pub use eval::{
    AssemblyBodySummary, EvaluatedPart, EvaluationStats, FeatureHealth, PartEvaluationService,
};
pub use graph::{
    BooleanOp, ChamferRecipe, ExtendedFeatureKind, ExtrudeRecipe, FilletRecipe, HoleRecipe,
    PartFeatureGraph, PartFeatureKind, PartFeatureNode, PartFeatureProgramRecipe,
    PartFeatureRecipe, ScalarExpr, ShellRecipe, WorkAxisRecipe, WorkPlaneRecipe, WorkPointRecipe,
};
pub use kernel::{
    analytic_body::AnalyticBodyProperties,
    datums::EvaluatedDatum,
    hlr::PartHlrProjection,
    provenance::{BodyTessellation, CheckedSolid, ReferenceEntry},
};
pub use model_state::{ModelStateMember, ModelStateMembers};
pub use origin_visibility::{OriginItem, OriginVisibility};

/// Temporary narrow bridge for legacy horizontal crates (`model`, `martensite`, `persistence`)
/// during the M50 Strangler-Fig cutover; forbidden in all non-legacy crates by `archguard`.
#[doc(hidden)]
pub mod legacy {
    pub mod design_view {
        pub use crate::design_view::*;
    }
    pub mod ipart_factory {
        pub use crate::ipart_factory::*;
    }
    pub mod kernel {
        pub use crate::kernel::{analytic_body, checked_shape, evaluation_failure, prism_types};
    }
    pub mod model_state {
        pub use crate::model_state::*;
    }
    pub mod origin_visibility {
        pub use crate::origin_visibility::*;
    }
}
