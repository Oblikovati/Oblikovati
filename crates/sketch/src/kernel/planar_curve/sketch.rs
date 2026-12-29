// SPDX-License-Identifier: GPL-2.0-only
use super::{PlanarCurveDefinition, PlanarIntersectionOptions};
use crate::sketch::SketchEntityId;
mod natural_tangent;
pub use natural_tangent::natural_fit_tangent;
mod failure;
mod prepare;
pub mod shape;
mod spline;
pub use failure::SketchCurveFailure;
pub use spline::SketchSplineConstructionReport;
/// Go trim uses finite lines; extension uses infinite supports for all line operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchLineDomain {
    Segment,
    Support,
}
/// Explicit tolerances for native intersections and conversion of authored endpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchIntersectionOptionsV1 {
    pub intersection: PlanarIntersectionOptions,
    pub maximum_endpoint_residual: f64,
}
/// Owned analytic curve in source coordinates, with measured authored endpoint errors.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSketchCurve {
    pub entity: SketchEntityId,
    pub definition: PlanarCurveDefinition,
    /// Native construction checks for an authored spline or its named parent.
    pub spline_construction: Option<SketchSplineConstructionReport>,
    /// Distances for authored line, arc, and spline endpoints; absent where no endpoints are authored.
    pub endpoint_residuals: Option<[f64; 2]>,
}

mod preview;
pub(crate) use preview::placement_geometry;
pub use preview::{PlacementPreviewMember, sample_sketch_preview_members};
pub use sampling::SketchSamplingOptionsV1;
mod geometry_text;
pub use geometry_text::sample_geometry_text;
mod presentation;
pub mod sampling;
mod text_font_file;
mod text_outline;
pub use presentation::{
    SketchDisplayEntity, SketchDisplayPrimitive, SketchDisplayReport, sample_sketch_display,
    sample_sketch_entity,
};
pub use text_font_file::read_font_file;
pub use text_outline::sample_sketch_text;
pub(crate) use text_outline::{TextLoop, text_areas};

mod measure;
pub use measure::{
    SketchConicMeasure, SketchCurveMeasure, measure_sketch_curve, resolve_sketch_curve,
    sketch_curve_middle,
};
mod measure_distance;
pub use measure_distance::{NearestPlaces, nearest_places};
mod picking;
pub use picking::{SketchEntityPickWitness, SketchPickQuery, nearest_sketch_entity_candidate};
mod edit_support;
mod extend;
pub use extend::{default_extend_options, plan_sketch_extend};
mod split;
pub use split::{default_split_options, plan_sketch_split};
mod spline_insert;
pub use spline_insert::plan_spline_insertion;
mod trim;
pub use trim::{default_trim_options, plan_sketch_trim};
