// SPDX-License-Identifier: GPL-2.0-only
//! Unified integration test binary for the `oblikovati-sketch` Bounded Context.
#![allow(unused_crate_dependencies)]

#[allow(dead_code, unused_imports)]
mod model_compat {
    pub mod document_sketch {
        pub use oblikovati_sketch::legacy::document_sketch::*;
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
            pub use oblikovati_foundation::WorkPlaneFaceReference;
            pub use oblikovati_sketch::legacy::document_sketch::WorkPlaneOrigin;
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
        pub use oblikovati_sketch::legacy::sketch::*;
    }
    pub mod sketch_settings {
        pub use oblikovati_api::types::SketchSettings;
        use oblikovati_api::wire::InferenceOptionsView;
        use oblikovati_sketch::{SketchInferenceError, SketchSettingsService};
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
        pub use oblikovati_sketch::legacy::spatial_sketch::*;
    }
    pub mod units {
        pub use oblikovati_foundation::*;
    }
}

#[allow(dead_code, unused_imports)]
mod martensite_compat {
    pub use oblikovati_sketch::legacy::planar_curve;
    pub use oblikovati_sketch::legacy::planar_curve::*;
    pub use oblikovati_sketch::legacy::planar_spline::*;
    pub use oblikovati_sketch::legacy::projection::*;
    pub use oblikovati_sketch::legacy::sketch_region;
    pub use oblikovati_sketch::legacy::sketch_region::*;
}

mod advanced_sketch_contract;
mod circumcircle;
mod dimension_focus_contract;
mod document_sketch;
mod domain_solve_kernel_contract;
mod go_spline_recipe;
mod part_helpers_and_validation;
mod pattern_and_codec_contract;
mod placement_preview;
mod planar_curve_boundary;
#[path = "planar_intersections.rs"]
mod planar_intersections;
mod planar_pick;
mod planar_spline;
mod polygon_seed;
mod rectangle_seed;
mod sketch;
mod sketch3d_silhouette_contract;
mod sketch_centerlines;
mod sketch_conditional_affine;
mod sketch_construction_policy;
mod sketch_curve_incidences;
mod sketch_deletion_selection;
mod sketch_display;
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
