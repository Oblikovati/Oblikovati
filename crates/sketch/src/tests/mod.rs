// SPDX-License-Identifier: GPL-2.0-only
//! Unified contract & unit test suite for the `oblikovati-sketch` Bounded Context.

#[allow(dead_code, unused_imports)]
pub(crate) mod legacy {
    pub(crate) mod sketch {
        pub use crate::sketch::*;
    }
    pub(crate) mod document_sketch {
        pub use crate::document_sketch::*;
    }
    pub(crate) mod spatial_sketch {
        pub use crate::spatial_sketch::*;
    }
    pub(crate) mod planar_curve {
        pub use crate::kernel::planar_curve::*;
    }
    pub(crate) mod planar_spline {
        pub use crate::kernel::planar_spline::*;
    }
    pub(crate) mod projection {
        pub use crate::kernel::projection::*;
    }
    pub(crate) mod sketch_region {
        pub use crate::kernel::sketch_region::*;
    }
    pub(crate) mod slices {
        pub use crate::slices::*;
    }
}

#[allow(dead_code, unused_imports)]
mod model_compat {
    pub mod document_sketch {
        pub use crate::tests::legacy::document_sketch::*;
    }
    pub mod expression {
        pub use oblikovati_parameters::*;
    }
    pub mod feature {
        pub use oblikovati_foundation::{
            DatumFeatureId as FeatureId, FeatureReadFootprint, FeatureReadKey,
        };
        pub mod work_axis {
            pub use oblikovati_foundation::WorkAxisReference;
        }
        pub mod work_geometry {
            pub use oblikovati_foundation::WorkPointReference;
        }
        pub mod work_plane {
            pub use crate::tests::legacy::document_sketch::WorkPlaneOrigin;
            pub use oblikovati_foundation::WorkPlaneFaceReference;
        }
    }
    pub mod identity {
        pub use oblikovati_foundation::*;
    }
    pub mod parameter {
        pub use oblikovati_parameters::*;
    }
    pub mod quantity {
        pub use oblikovati_foundation::*;
    }
    pub mod sketch {
        pub use crate::tests::legacy::sketch::*;
    }
    pub mod sketch_settings {
        use crate::{SketchSettingsService, settings::SketchInferenceError};
        pub use oblikovati_api::types::SketchSettings;
        use oblikovati_api::wire::InferenceOptionsView;
        pub fn default_sketch_settings() -> SketchSettings {
            SketchSettingsService::default_settings()
        }
        pub fn inference_options_view(settings: &SketchSettings) -> InferenceOptionsView {
            SketchSettingsService::inference_options_view(settings)
        }
        pub fn with_inference_options(
            settings: &SketchSettings,
            view: &InferenceOptionsView,
        ) -> Result<SketchSettings, SketchInferenceError> {
            SketchSettingsService::with_inference_options(settings, view)
        }
    }
    pub mod spatial_sketch {
        pub use crate::tests::legacy::spatial_sketch::*;
    }
    pub mod units {
        pub use oblikovati_foundation::*;
    }
}

#[allow(dead_code, unused_imports)]
pub(crate) mod martensite_compat {
    pub(crate) use crate::tests::legacy::planar_curve;
    pub(crate) use crate::tests::legacy::planar_curve::*;
    pub(crate) use crate::tests::legacy::planar_spline::*;
    pub(crate) use crate::tests::legacy::projection::*;
    pub(crate) use crate::tests::legacy::sketch_region;
    pub(crate) use crate::tests::legacy::sketch_region::*;
}

mod advanced_sketch_contract;
mod circumcircle;
mod dimension_focus_contract;
mod document_sketch;
mod domain_solve_kernel_contract;
mod go_spline_recipe;
mod mouse_drawing;
mod part_helpers_and_validation;
mod pattern_and_codec_contract;
mod placement_preview;
mod placement_sampling;
mod planar_curve_boundary;
#[path = "planar_intersections.rs"]
mod planar_intersections;
mod planar_pick;
mod planar_spline;
mod polygon_seed;
mod rectangle_seed;
pub(crate) mod shape_fixture;
mod shape_insert;
mod sketch;
mod sketch3d_silhouette_contract;
mod sketch_centerlines;
mod sketch_conditional_affine;
mod sketch_construction_policy;
mod sketch_deletion_selection;
mod sketch_display;
mod sketch_doctor;
mod sketch_ellipse;
mod sketch_entity_delete;
mod sketch_entity_order;
mod sketch_frame_health;
mod sketch_ground;
mod sketch_grounded_points;
mod sketch_inference;
mod sketch_inference_scope;
mod sketch_line_constraints;
mod sketch_line_inference;
mod sketch_nonlinear_drag;
mod sketch_orientation;
mod sketch_point_preference;
mod sketch_polygon_scaling;
mod sketch_projection;
mod sketch_read_index;
mod sketch_spline;
mod sketch_transient_inference;
mod slice_registration_contract;
mod slot_seed;
mod spatial_sketch;
mod spatial_sketch_dimension;
mod spatial_sketch_extend;
mod spatial_sketch_mirror;
mod spatial_sketch_split;
mod spatial_sketch_trim;
mod wire_2d_coverage_contract;
mod wire_2d_ops_coverage_contract;
mod wire_3d_coverage_contract;
