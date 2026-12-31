// SPDX-License-Identifier: GPL-2.0-only
//! Application-owned planar geometry and constraints, independent from kernel topology.
mod angle;
mod point_index;

mod arc;
mod arc_length;
mod arc_midpoint;
mod arc_residual;
mod arc_sweep;
mod arc_sweep_preserve;
mod authoring;
mod auto_dimension;
mod auto_dimension_rank;
pub use auto_dimension::{
    AutoDimensionEntry, AutoDimensionOptions, AutoDimensionPlan, plan_auto_dimension,
};
mod bridge_curve;
mod bridge_polygon;
mod center_point;
mod centerline;
mod coincident_snap;
mod curve_format;
mod slot_side;
pub use curve_format::{SketchCurveFormat, SketchCurveFormatChange};
mod circle;
mod circle_residual;
mod circular_compile;
mod circular_frame;
mod circular_pattern;
mod circular_projection;
pub use circular_pattern::SketchCircularPattern;
pub(crate) use circular_pattern::SketchCircularPatternDefinition;
mod pattern_boundary;
pub(crate) use pattern_boundary::{
    SketchPatternBoundary, SketchPatternBoundaryMode, SketchPatternBoundaryRegion, rotate_point,
    seed_centroid,
};
mod earlier_pattern;
pub(crate) use earlier_pattern::{EARLIER_PATTERN_VERSIONS, EarlierRectangularPattern};
mod pattern_record;
pub use pattern_record::SketchPattern;
pub(crate) use pattern_record::SketchPatternMember;
pub(crate) use pattern_record::{PatternDefinition, PatternPlace};
mod compile;
mod constraint;
mod construction;
mod owned_relation;
mod part_helpers;
mod part_helpers_dim;
mod wire_shapes;
mod wire_shapes_helpers;
pub use owned_relation::SketchOwnedRelation;

mod corner_component;
mod corner_predicate;
mod corner_setback;
pub use corner_predicate::{SketchCornerConstruction, SketchCornerSeed, SketchCornerSize};
mod dimensional_authoring;
mod fixed_geometry;
mod geometric_authoring;
mod ground_constraint;
pub use dimensional_authoring::{
    MeasuredDimensionOperands, SeededDimensionOperands, SketchDimensionalConstraintCreation,
};
mod geometric_constraints;
pub use authoring::{SketchPointInput, SketchPrimitiveCreation};
pub use geometric_authoring::SketchGeometricConstraintCreation;
mod dependencies;
mod detach;
mod dimension_measurement;
mod dimension_placement;
mod dimension_preview;
mod dimension_rows;
mod dimension_settings;
mod outside_relations;
pub use dimension_placement::SketchDimensionPlacement;
pub use dimension_settings::{SketchDimensionLimitRecipe, SketchDimensionLimits};
mod axis_collinear;
mod axis_operand;
mod ellipse;
mod ellipse_axis;
pub use axis_operand::SketchAxisOperand;
pub use ellipse::SketchEllipse2D;
mod block_extraction;
mod entity_delete;
mod entity_geometry;
mod entity_order;
mod equation_curve;
mod equation_curve_edit;
mod equation_curve_solve;
pub(crate) mod equation_expr;
pub use equation_curve::{
    SKETCH_ENTITY_EQUATION_CURVE, SketchEquationCoordinateSystem, SketchEquationCurve2D,
    SketchEquationCurveEvaluation, SketchEquationCurveInput, SketchEquationRepresentation,
    evaluate_sketch_equation_curve,
};
pub(crate) use equation_curve::{equation_range, equation_texts, name_literal_units};

mod error;
mod freedom_indicators;
pub use freedom_indicators::FreedomIndicatorKind;
mod geometry;
mod geometry_text;
mod point_ownership;
pub use geometry::require_position;
pub(crate) use geometry_text::geometry_text_path_anchor;
pub use geometry_text::{GeometryTextDirection, GeometryTextPosition, SketchGeometryTextLayout};
mod inference;
mod inspection;
mod joined_relations;
pub(crate) use inference::allows_type;
pub use inference::{SketchDirectionInference, SketchInferenceCandidates, SketchInferencePolicy};
pub(crate) use joined_relations::relate_joined_curves;
mod selection_copy;
mod selection_transform;
mod transient_inference;
mod translation;
pub use inspection::{SketchEntityConstraintState, SketchEntityInspection, SketchMovementOptions};
pub use selection_copy::SketchCopyError;
pub use selection_transform::SketchSelectionTransform;

mod equal_offset;
mod grounded;
mod line_residual;
pub(crate) mod offset_chain;
mod offset_corner;
mod offset_dimension;
mod offset_place;
mod plane;
pub(crate) use compile::nominal_size;
pub use plane::{normalize_direction, point_difference};
pub use recipe_compare::same_components;
mod loose_corner;
mod recipe;
mod recipe_compare;
mod residual;
mod scalar_length;
mod settled;
mod shared_contact;
mod smooth;

mod solve;
mod source;
mod spline;
mod symmetric_residual;
pub use entity_delete::{SketchDeletionSelection, SketchEntityDeletion};
pub use spline::{
    SketchOffsetSpline2D, SketchSpline2D, SketchSplineHandle2D, SketchSplineHandleMode,
    SketchSplineInsertion, SketchSplineKind,
};
mod tangent;
mod tangent_distance;
mod tangent_distance_compile;
mod tangent_distance_residual;
mod tangent_residual;
mod text;
mod text_field_values;
mod text_fields;
mod text_font;
mod text_presentation;
mod variables;
pub use angle::AngleTurn;
pub use arc::SketchArc2D;
pub use circle::SketchCircle2D;
pub use constraint::{
    DistanceMeasure, LineRelation, PlanarConstraint, SketchConstraint, SketchConstraintId,
};
pub use error::SketchError;
pub use geometry::{SketchEntityId, SketchLine2D, SketchPoint2D};
pub use plane::{
    SketchFrameAlignment, SketchFrameAxis, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe,
};
pub use recipe::{SKETCH_RECIPE_VERSION, SketchRecipe};
mod entity_format;
pub use entity_format::SketchEntityFormatEntry;
pub use solve::{SketchResidualRow, SketchSolveOutcome};
pub use source::SketchRelationId;
pub use tangent::{CircleContact, LineContactSide};
pub use tangent_distance::{TangentDistanceContact, TangentDistanceOptions, TangentLean};
pub use text::{
    SketchText2D, sketch_text_width_factor, uniform_sketch_text_color, uniform_sketch_text_width,
};
pub(crate) use text_field_values::bind_text_fields;
pub use text_field_values::{SketchTextParameterBinding, resolve_document_sketch_text};

pub use text_fields::resolve_sketch_text_display;
pub use text_font::SketchTextFont;
pub use text_presentation::SketchTextDisplayDecline;

/// Ordered sketch ownership; shared endpoints use the same local point identity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch2D {
    entity_order: Vec<SketchEntityId>,
    defining_points: std::collections::BTreeSet<SketchEntityId>,
    construction_curves: std::collections::BTreeSet<SketchEntityId>,
    center_points: std::collections::BTreeSet<SketchEntityId>,
    centerlines: std::collections::BTreeSet<SketchEntityId>,
    entity_formats:
        std::collections::BTreeMap<SketchEntityId, oblikovati_api::types::SketchEntityFormat>,
    points: Vec<SketchPoint2D>,
    lines: Vec<SketchLine2D>,
    circles: Vec<SketchCircle2D>,
    arcs: Vec<SketchArc2D>,
    ellipses: Vec<SketchEllipse2D>,
    splines: Vec<SketchSpline2D>,
    spline_handles: Vec<SketchSplineHandle2D>,
    offset_splines: Vec<SketchOffsetSpline2D>,
    texts: Vec<SketchText2D>,
    equation_curves: Vec<SketchEquationCurve2D>,
    constraints: Vec<SketchConstraint>,
    owned_relations: std::collections::BTreeMap<SketchConstraintId, SketchEntityId>,
    pattern_point_links: Vec<SketchPatternPointLink>,
    pattern_offsets: Vec<SketchPatternOffset>,
    rectangular_patterns: Vec<SketchRectangularPattern>,
    circular_patterns: Vec<SketchCircularPattern>,
    pattern_radius_links: Vec<SketchPatternRadiusLink>,
    reference_dimensions: std::collections::BTreeSet<SketchConstraintId>,
    dimension_drive_limits: std::collections::BTreeMap<SketchConstraintId, SketchDimensionLimits>,
    dimension_text_points: std::collections::BTreeMap<SketchConstraintId, [f64; 2]>,
}
impl Sketch2D {
    /// Inspect all points in stable insertion order; example: `sketch.points()`.
    pub fn points(&self) -> &[SketchPoint2D] {
        &self.points
    }
    /// Inspect analytic line endpoints; example: `sketch.lines()`.
    pub fn lines(&self) -> &[SketchLine2D] {
        &self.lines
    }
    /// Inspect authored constraints without bypassing validation; example: `sketch.constraints()`.
    pub fn constraints(&self) -> &[SketchConstraint] {
        &self.constraints
    }
    /// Collect all authored point-to-point coincidence pairs without exposing constraint enums.
    /// The ends of a collapsed slot side are in the center of the slot, thus they are pairs too.
    ///
    /// # Example
    /// ```no_run
    /// let sketch = oblikovati_sketch::Sketch2D::default(); assert!(sketch.coincident_point_pairs().is_empty());
    /// ```
    pub fn coincident_point_pairs(&self) -> Vec<[SketchEntityId; 2]> {
        let authored = self.constraints.iter().filter_map(|c| match c.relation {
            PlanarConstraint::Coincident { points } => Some(points),
            _ => None,
        });
        authored.chain(self.collapsed_side_joints()).collect()
    }
    /// Add an ellipse by center, major-axis direction, and `[major, minor]` radii.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_ellipse_xy(oblikovati_sketch::SketchEntityId(2), oblikovati_sketch::SketchEntityId(1), [2.0, 0.0], [2.0, 1.0]);
    /// ```
    pub fn add_ellipse_xy(
        &mut self,
        id: SketchEntityId,
        center: SketchEntityId,
        major_axis: [f64; 2],
        radii: [f64; 2],
    ) -> Result<(), SketchError> {
        self.add_ellipse(SketchEllipse2D::new(id, center, major_axis, radii)?)
    }
    /// Add a point-to-point coincidence constraint without exposing `PlanarConstraint`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_coincident_points(1, oblikovati_sketch::SketchEntityId(1), oblikovati_sketch::SketchEntityId(2));
    /// ```
    pub fn add_coincident_points(
        &mut self,
        constraint_id: u64,
        a: SketchEntityId,
        b: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(constraint_id),
            PlanarConstraint::Coincident { points: [a, b] },
        )
    }
    /// Ground a point at its current coordinates without exposing `PlanarConstraint`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_ground_point(1, oblikovati_sketch::SketchEntityId(1));
    /// ```
    pub fn add_ground_point(
        &mut self,
        constraint_id: u64,
        point: SketchEntityId,
    ) -> Result<(), SketchError> {
        let pt = *self.point(point)?;
        self.add_constraint(
            SketchConstraintId(constraint_id),
            PlanarConstraint::Ground { points: vec![pt] },
        )
    }
    /// Fix a point at its current coordinates without exposing `PlanarConstraint`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_fix_point(1, oblikovati_sketch::SketchEntityId(1));
    /// ```
    pub fn add_fix_point(
        &mut self,
        constraint_id: u64,
        point: SketchEntityId,
    ) -> Result<(), SketchError> {
        let pt = *self.point(point)?;
        self.add_constraint(
            SketchConstraintId(constraint_id),
            PlanarConstraint::Fix {
                point,
                position: pt.position,
            },
        )
    }
    /// Constrain a point to lie on a circle or arc without exposing `PlanarConstraint`.
    ///
    /// # Example
    /// ```no_run
    /// let mut s = oblikovati_sketch::Sketch2D::default(); let _ = s.add_point_on_circular_curve(1, oblikovati_sketch::SketchEntityId(2), oblikovati_sketch::SketchEntityId(10));
    /// ```
    pub fn add_point_on_circular_curve(
        &mut self,
        constraint_id: u64,
        point: SketchEntityId,
        curve: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.add_constraint(
            SketchConstraintId(constraint_id),
            PlanarConstraint::PointOnCircularCurve { point, curve },
        )
    }
    /// Resolve a point by local identity; example: `sketch.point(SketchEntityId(7))`.
    pub fn point(&self, id: SketchEntityId) -> Result<&SketchPoint2D, SketchError> {
        self.points
            .iter()
            .find(|point| point.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!("sketch point {id:?}: expected an existing point"))
            })
    }
    /// Resolve a line by local identity; example: `sketch.line(SketchEntityId(8))`.
    pub fn line(&self, id: SketchEntityId) -> Result<&SketchLine2D, SketchError> {
        self.lines.iter().find(|line| line.id == id).ok_or_else(|| {
            SketchError::Definition(format!("sketch line {id:?}: expected an existing line"))
        })
    }
}

mod entity_edit;
pub use entity_edit::SketchEntityEditError;
mod line_split;

mod commit;
mod relation_shape;
mod turned_relations;
pub(crate) use commit::*;
pub(crate) use relation_shape::relation_shape;
mod line_endpoint;
mod projected_curve;
pub use line_endpoint::{SketchLineEnd, SketchLineEndpointReport};
mod rectangular_pattern;
pub use rectangular_pattern::SketchRectangularPattern;
pub(crate) use rectangular_pattern::{
    SketchPatternDirection, SketchRectangularPatternDefinition, length_of,
};
mod pattern_radius_link;
pub use pattern_radius_link::SketchPatternRadiusLink;
mod pattern_offset;
pub use pattern_offset::{SketchPatternOffset, SketchPatternOffsetTerm};
mod pattern_point_link;
pub use pattern_point_link::SketchPatternPointLink;
mod rectangle_seed;
pub use rectangle_seed::SketchRectangleSeed;

mod polygon_seed;
pub use polygon_seed::SketchPolygonSeed;

mod construction_backend;
pub use construction_backend::{
    CircumcircleOptions, PlanarCircumcircle, SketchCircleConstruction, SketchConstructionPolicy,
    SolvedCircularSeed,
};

mod slot_seed;
pub use slot_seed::{SketchSlotLayout, SketchSlotPlacement};
mod path_member;
pub use path_member::SketchPathMember;
pub mod chain_layout;
mod placement_recipe;
pub use placement_recipe::PlacementPrimitive;
pub use placement_recipe::{
    SketchPlacementBinding, SketchPlacementGeometry, SketchPlacementMember, SketchPlacementRecipe,
};

mod read_index;
pub use entity_geometry::OwnedSketchGeometry;
pub use read_index::SketchReadIndex;

mod frozen;

mod equation_evidence;
pub use equation_evidence::{SketchResidualTarget, SketchTargetSource};

pub mod interval_equations;
mod linear_equations;
pub use interval_equations::{SketchIntervalEquation, SketchIntervalError, SketchIntervalTarget};
mod conditional_root;

mod conditional_affine;

mod parameter_bound;
mod parameter_stamp;
pub use parameter_bound::{ConditionalParameterBound, conditional_parameter_bound};

mod extend;
pub use extend::SketchExtendEdit;
mod split;
pub use split::SketchSplitEdit;
mod trim;
pub use trim::SketchTrimEdit;

#[cfg(test)]
mod nominal_readers_tests;

// Names that only the tests use.
#[cfg(test)]
pub(crate) use conditional_affine::{
    CertifiedDragKind, ConstrainedDragOutcome, DEFAULT_AFFINE_DRAG_LIMITS, SketchAffineError,
    SketchDragDecline, SketchDragOutcome,
};
#[cfg(test)]
pub(crate) use conditional_root::FixedCoordinateAssumption;
#[cfg(test)]
pub(crate) use ellipse::SketchEllipseEvaluation;
#[cfg(test)]
pub(crate) use inference::{SketchEndpointInference, SketchLinePlacementInference};
#[cfg(test)]
pub(crate) use line_split::SketchLineSplitReport;
#[cfg(test)]
pub(crate) use placement_recipe::SketchCircularPlacementCheck;
#[cfg(test)]
pub(crate) use selection_copy::{SketchCopyOperation, SketchCopyReport};
#[cfg(test)]
pub(crate) use transient_inference::{SketchInferenceFreeze, SketchTransientInference};
