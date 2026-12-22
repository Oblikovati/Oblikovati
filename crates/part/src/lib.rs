// SPDX-License-Identifier: GPL-2.0-only
//! Part Bounded Context: encapsulated `PartDocument` aggregate root, real migrated
//! `PartFeatureGraph`, lossless `.opd`/`.obk`/`.ipt` `PartCodec`, and single checkpointed
//! Martensite `PartEvaluationService`.

mod codec;
mod compat_math;
mod design_view;
mod document;
mod eval;
mod eval_source;
mod feature;
mod features;
mod ipart_factory;
mod kernel;
mod model_state;
mod origin_visibility;
mod prism_name;
mod shape_generator;
mod sketch_placement;
mod sketch_projection;
mod surfacing;
#[cfg(test)]
mod tests;
mod tolerances;

// Internal private module aliases preserving moved `crate::*` paths without importing `oblikovati_sketch::legacy`.
mod vec3 {
    pub(crate) use crate::compat_math::{
        add, cross, dist, dist_sq, dot, lerp, norm, norm_sq, normalize, scale, sub,
    };
}
mod dependency {
    pub(crate) use oblikovati_foundation::{DependencyError, DependencyGraph};
}
mod named_view {
    pub(crate) use oblikovati_foundation::{NamedViewCamera, NamedViews};
}
mod quantity {
    pub(crate) use oblikovati_foundation::{Dimension, Quantity};
}
mod units {
    pub(crate) use oblikovati_foundation::{UnitsOfMeasure, category_name, parse_category};
}
mod parameter {
    pub(crate) use oblikovati_parameters::{ParameterCollection, ParameterError};
}
mod expression {
    pub(crate) use oblikovati_parameters::Expression;
}
mod identity {
    pub(crate) use crate::prism_name::{
        SketchPrismReferenceRole, sketch_prism_output_reference_name, sketch_prism_reference_name,
    };
    pub(crate) use oblikovati_foundation::{
        DerivedReferenceName, DocumentGuid, ExactReferenceBindings, PreparedExactReferenceBindings,
        RecipeIdAllocator, ReferenceEnvelope, SemanticReferenceName, topology_reference_document,
    };
}
mod sketch {
    pub(crate) use crate::compat_math::{
        normalize_direction, point_difference, require_unit, same_components,
    };
    pub(crate) use oblikovati_sketch::{
        OwnedSketchGeometry, Sketch2D, SketchEntityId, SketchError, SketchPlane,
        SketchPlaneOptions, SketchPlaneRecipe, SketchPoint2D,
    };
}
mod document_sketch {
    pub(crate) use oblikovati_sketch::{
        DocumentSketchId, DocumentSketches, PlacedSketch, SketchAxisResolver, SketchFrameOrigin,
        SketchFrameTopologyOrigin, SketchImage, SketchPlacement, SketchPlaneLookupError,
        SketchPlaneResolver, SketchSolveDiagnostics, WrappedCylinderPlacement,
    };
}
mod spatial_sketch {
    pub(crate) use oblikovati_sketch::Sketch3D as SpatialSketch;
}
mod history {
    pub(crate) use crate::eval_source::{PartEvalSnapshot as DocumentSnapshot, SnapshotReplay};
    pub(crate) type DocumentEditHistory = dyn oblikovati_foundation::HasEvaluationScope;
    pub(crate) type PreparedPrivateEdit<'a> = dyn crate::eval_source::PartPreparedCandidate + 'a;
    pub(crate) type PreparedDependentRefresh<'a> =
        dyn crate::eval_source::PartPreparedCandidate + 'a;
    pub(crate) use crate::sketch_placement::{
        DocumentSketchPlacementError, ResolvedDocumentSketch,
    };
    pub(crate) use oblikovati_foundation::{
        EvaluationScope, EvaluationTransition, PreparedChoice, PreparedMapped, PreparedPublication,
        PreparedValue, PublicationToken,
    };
}

// --- Clean Bounded-Context Public Facade (40 items <= 40 ceiling, zero leaked Martensite handles) ---
pub use codec::PartCodec;
pub use design_view::{
    PartDesignView, PartDesignViewSection, PartDesignViews, SectionPlaneSpec, SectionViewMode,
};
pub use document::{PartDocument, PartFeatureGraph};
pub use eval::{
    AssemblyBodySummary, EvaluatedPart, EvaluationStats, PartEvaluationService, PickedFace,
    SurfacePick, VisibleSpan,
};
pub use feature::{
    AuthoredFeature, FeatureEvaluationStatus, FeatureHealthRecord,
    part::{
        PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, PartFeatureProgramRecipe,
    },
    sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
};
pub use features::{PartFeatureKind, PartFeatureSlice};
pub use ipart_factory::IpartFactory;
pub use kernel::{
    AnalyticBodyProperties, DrawingProjection, DrawingProjectionFrame, EncodedShapes,
    EvaluationFailure, ExportFormat, FacetLimits, MassItem, MassSystem, NamedEdgeHit,
    NamedFaceMesh, NamedSurfaceHit, PrismMeshOptions, PrismResolution, PrismResolutionPolicy,
    SketchRegionBoundary, StepSchema, compose_mass_system,
};
pub use model_state::{ModelStateMember, ModelStateMembers};
pub use origin_visibility::{OriginItem, OriginVisibility};
pub use shape_generator::ShapeGeneratorStudy;

/// Temporary narrow bridge for legacy horizontal crates (`model`, `martensite`, `persistence`)
/// during the M50 Strangler-Fig cutover; forbidden in all non-legacy crates by `archguard`.
#[doc(hidden)]
pub mod legacy {
    pub mod codec {
        pub use crate::codec::sections::*;
    }
    pub mod design_view {
        pub use crate::design_view::*;
    }
    pub mod eval_source {
        pub use crate::eval_source::*;
    }
    pub mod feature {
        pub use crate::feature::*;
    }
    pub mod ipart_factory {
        pub use crate::ipart_factory::*;
    }
    pub mod kernel {
        pub use crate::kernel::*;
    }
    pub mod model_state {
        pub use crate::model_state::*;
    }
    pub mod origin_visibility {
        pub use crate::origin_visibility::*;
    }
    pub mod prism_name {
        pub use crate::prism_name::*;
    }
    pub mod shape_generator {
        pub use crate::shape_generator::*;
    }
    pub mod sketch_placement {
        pub use crate::sketch_placement::*;
    }
    pub mod sketch_projection {
        pub use crate::sketch_projection::*;
    }
    pub mod surfacing {
        pub use crate::surfacing::*;
    }
}
