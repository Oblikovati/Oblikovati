// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati Sketch Bounded Context: real production 2D/3D parametric sketch engine,
//! validated `SketchPlane`, direct Martensite Shared Kernel curve/profile/spline/projection ops,
//! canonical `.opd` sketch codecs (`model.planarSketches`, `sketchSettings`, legacy import),
//! and exhaustive vertical `FeatureSlice` registrations for all 45 tools and 13 constraints.

mod codec;
mod document_sketch;
mod kernel;
mod presentation;
mod reservations;
mod settings;
mod sketch;
mod slices;
mod spatial_sketch;
mod tolerances;
#[cfg(test)]
use num_bigint as _;

// Internal private module aliases preserving moved `crate::*` paths across the migrated engine.
mod vec3 {
    pub(crate) use oblikovati_foundation::Vec3;
    pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        Vec3::dot(a, b)
    }
    pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        Vec3::cross(a, b)
    }
    pub(crate) fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        Vec3::add(a, b)
    }
    pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        Vec3::sub(a, b)
    }
    pub(crate) fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
        Vec3::scale(v, s)
    }
    pub(crate) fn norm(v: [f64; 3]) -> f64 {
        Vec3::norm(v)
    }
    pub(crate) fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
        Vec3::dist(a, b)
    }
    pub(crate) fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
        Vec3::lerp(a, b, t)
    }
}
mod sketch_settings {
    pub(crate) use crate::settings::SketchSettings;
}
mod quantity {
    pub(crate) use oblikovati_foundation::{Dimension, Quantity};
}
mod units {
    pub(crate) use oblikovati_foundation::UnitsOfMeasure;
}
mod identity {
    pub(crate) use oblikovati_foundation::{
        DocumentGuid, RecipeIdAllocator, RecipeIdError, ReferenceEnvelope,
        topology_reference_document,
    };
}
mod parameter {
    pub(crate) use oblikovati_parameters::{
        DimensionExpressionContext, ParameterCollection, ParameterError,
    };
}
mod expression {
    pub(crate) use oblikovati_parameters::{ConditionalValue, conditional_expression};
}
mod feature {
    pub(crate) use oblikovati_foundation::{
        DatumFeatureId as FeatureId, FeatureReadFootprint, FeatureReadKey,
    };
    pub(crate) mod work_axis {
        pub use oblikovati_foundation::WorkAxisReference;
    }
    pub(crate) mod work_geometry {
        pub use oblikovati_foundation::WorkPointReference;
    }
    pub(crate) mod work_plane {
        pub(crate) use crate::document_sketch::WorkPlaneOrigin;
        pub use oblikovati_foundation::WorkPlaneFaceReference;
    }
}

// --- Clean Bounded-Context Public Facade (35 items <= 35 ceiling) ---
pub use codec::{LegacySketchCandidate, RestoredDocumentSketches, SketchCodec};
pub use document_sketch::{
    DocumentSketchId, DocumentSketches, PlacedSketch, SketchAxisResolver, SketchFrameOrigin,
    SketchFrameTopologyOrigin, SketchImage, SketchPlacement, SketchPlaneLookupError,
    SketchPlaneResolver, SketchReadinessError, SketchSolveDiagnostics, WorkPlaneOrigin,
    WrappedCylinderPlacement,
};
pub use kernel::{PlanarSplineDefinition, PlanarSplineSample, SketchKernelService};
pub use settings::{SketchInferenceError, SketchSettingsService};
pub use sketch::{
    OwnedSketchGeometry, Sketch2D, SketchEntityId, SketchError, SketchPlane, SketchPlaneOptions,
    SketchPlaneRecipe, SketchPoint2D,
};
pub use slices::{SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice};
pub use spatial_sketch::SpatialSketch as Sketch3D;

/// Transitional Strangler-Fig bridge for staying legacy crates (`model`, `persistence`,
/// `martensite`, `session`, `automation`, `viewport`, `gui`, `head`); retired in M50 T10.
#[doc(hidden)]
pub mod legacy {
    pub mod sketch {
        pub use crate::sketch::*;
    }
    pub mod document_sketch {
        pub use crate::document_sketch::*;
    }
    pub mod spatial_sketch {
        pub use crate::spatial_sketch::*;
    }
    pub mod reservations {
        pub use crate::reservations::*;
    }
    pub mod planar_curve {
        pub use crate::kernel::planar_curve::*;
    }
    pub mod planar_spline {
        pub use crate::kernel::planar_spline::*;
    }
    pub mod presentation {
        pub use crate::presentation::*;
    }
    pub mod projection {
        pub use crate::kernel::projection::*;
    }
    pub mod sketch_region {
        pub use crate::kernel::sketch_region::*;
    }
    pub mod slices {
        pub use crate::slices::*;
    }
}
