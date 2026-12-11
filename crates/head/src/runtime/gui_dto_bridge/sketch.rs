// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions for 2D Sketch GUI view-model DTOs (#4308).

use oblikovati_gui::declarative::view_models::sketch::{
    GuiFreedomIndicatorKind, GuiGeometryTextCharacterRun, GuiGeometryTextDirection,
    GuiGeometryTextPosition, GuiSketchCircularPattern, GuiSketchCurveFormat,
    GuiSketchEquationCoordinateSystem, GuiSketchEquationRepresentation, GuiSketchImageOrientation,
    GuiSketchPatternBoundaryInclusion, GuiSketchPatternBoundaryMode, GuiSketchRectangularPattern,
    GuiSketchRectangularPatternBoundary, GuiSketchRectangularPatternDefinition,
    GuiSketchRectangularPatternMember, GuiSketchRectangularPatternOptions,
    GuiSketchRectangularPatternRequest, GuiSketchTextFieldProjection, GuiSketchTextFieldSpan,
};
use oblikovati_model::{
    document_sketch::SketchImageOrientation,
    history::SketchRectangularPatternRequest,
    sketch::{
        FreedomIndicatorKind, GeometryTextCharacterRun, GeometryTextDirection,
        GeometryTextPosition, SketchCircularPattern, SketchCurveFormat,
        SketchEquationCoordinateSystem, SketchEquationRepresentation,
        SketchPatternBoundaryInclusion, SketchPatternBoundaryMode, SketchRectangularPattern,
        SketchRectangularPatternBoundary, SketchRectangularPatternOptions,
        SketchTextFieldProjection,
    },
};

pub(crate) fn sketch_curve_format_from_gui(fmt: GuiSketchCurveFormat) -> SketchCurveFormat {
    match fmt {
        GuiSketchCurveFormat::Construction => SketchCurveFormat::Construction,
        GuiSketchCurveFormat::Centerline => SketchCurveFormat::Centerline,
    }
}

pub(crate) fn freedom_indicator_kind_to_gui(kind: FreedomIndicatorKind) -> GuiFreedomIndicatorKind {
    match kind {
        FreedomIndicatorKind::Translation => GuiFreedomIndicatorKind::Translation,
        FreedomIndicatorKind::Rotation => GuiFreedomIndicatorKind::Rotation,
    }
}

pub(crate) fn sketch_image_orientation_to_gui(
    o: SketchImageOrientation,
) -> GuiSketchImageOrientation {
    GuiSketchImageOrientation {
        quarter_turns_ccw: o.quarter_turns_ccw,
        flip_horizontal: o.flip_horizontal,
    }
}

pub(crate) fn sketch_image_orientation_from_gui(
    o: GuiSketchImageOrientation,
) -> SketchImageOrientation {
    SketchImageOrientation {
        quarter_turns_ccw: o.quarter_turns_ccw,
        flip_horizontal: o.flip_horizontal,
    }
}

pub(crate) fn sketch_equation_rep_to_gui(
    r: SketchEquationRepresentation,
) -> GuiSketchEquationRepresentation {
    match r {
        SketchEquationRepresentation::Parametric => GuiSketchEquationRepresentation::Parametric,
        SketchEquationRepresentation::Explicit => GuiSketchEquationRepresentation::Explicit,
    }
}

pub(crate) fn sketch_equation_rep_from_gui(
    r: GuiSketchEquationRepresentation,
) -> SketchEquationRepresentation {
    match r {
        GuiSketchEquationRepresentation::Parametric => SketchEquationRepresentation::Parametric,
        GuiSketchEquationRepresentation::Explicit => SketchEquationRepresentation::Explicit,
    }
}

pub(crate) fn sketch_equation_coord_to_gui(
    c: SketchEquationCoordinateSystem,
) -> GuiSketchEquationCoordinateSystem {
    match c {
        SketchEquationCoordinateSystem::Cartesian => GuiSketchEquationCoordinateSystem::Cartesian,
        SketchEquationCoordinateSystem::Polar => GuiSketchEquationCoordinateSystem::Polar,
    }
}

pub(crate) fn sketch_equation_coord_from_gui(
    c: GuiSketchEquationCoordinateSystem,
) -> SketchEquationCoordinateSystem {
    match c {
        GuiSketchEquationCoordinateSystem::Cartesian => SketchEquationCoordinateSystem::Cartesian,
        GuiSketchEquationCoordinateSystem::Polar => SketchEquationCoordinateSystem::Polar,
    }
}

pub(crate) fn sketch_pattern_boundary_mode_from_gui(
    m: GuiSketchPatternBoundaryMode,
) -> SketchPatternBoundaryMode {
    match m {
        GuiSketchPatternBoundaryMode::Geometry => SketchPatternBoundaryMode::Geometry,
        GuiSketchPatternBoundaryMode::Centroids => SketchPatternBoundaryMode::Centroids,
        GuiSketchPatternBoundaryMode::BasePoint => SketchPatternBoundaryMode::BasePoint,
    }
}

pub(crate) fn sketch_pattern_boundary_mode_to_gui(
    m: SketchPatternBoundaryMode,
) -> GuiSketchPatternBoundaryMode {
    match m {
        SketchPatternBoundaryMode::Geometry => GuiSketchPatternBoundaryMode::Geometry,
        SketchPatternBoundaryMode::Centroids => GuiSketchPatternBoundaryMode::Centroids,
        SketchPatternBoundaryMode::BasePoint => GuiSketchPatternBoundaryMode::BasePoint,
    }
}

pub(crate) fn sketch_pattern_boundary_inclusion_to_gui(
    i: SketchPatternBoundaryInclusion,
) -> GuiSketchPatternBoundaryInclusion {
    match i {
        SketchPatternBoundaryInclusion::Geometry => GuiSketchPatternBoundaryInclusion::Geometry,
        SketchPatternBoundaryInclusion::Centroids => GuiSketchPatternBoundaryInclusion::Centroids,
        SketchPatternBoundaryInclusion::OccurrenceBasePoints => {
            GuiSketchPatternBoundaryInclusion::OccurrenceBasePoints
        }
    }
}

pub(crate) fn sketch_pattern_boundary_inclusion_from_gui(
    i: GuiSketchPatternBoundaryInclusion,
) -> SketchPatternBoundaryInclusion {
    match i {
        GuiSketchPatternBoundaryInclusion::Geometry => SketchPatternBoundaryInclusion::Geometry,
        GuiSketchPatternBoundaryInclusion::Centroids => SketchPatternBoundaryInclusion::Centroids,
        GuiSketchPatternBoundaryInclusion::OccurrenceBasePoints => {
            SketchPatternBoundaryInclusion::OccurrenceBasePoints
        }
    }
}

pub(crate) fn rect_pattern_boundary_to_gui(
    b: SketchRectangularPatternBoundary,
) -> GuiSketchRectangularPatternBoundary {
    GuiSketchRectangularPatternBoundary {
        regions: b.regions,
        inclusion: sketch_pattern_boundary_inclusion_to_gui(b.inclusion),
        base_point: b.base_point,
        base_point_entity: b.base_point_entity,
    }
}

pub(crate) fn rect_pattern_boundary_from_gui(
    b: GuiSketchRectangularPatternBoundary,
) -> SketchRectangularPatternBoundary {
    SketchRectangularPatternBoundary {
        regions: b.regions,
        inclusion: sketch_pattern_boundary_inclusion_from_gui(b.inclusion),
        base_point: b.base_point,
        base_point_entity: b.base_point_entity,
    }
}

pub(crate) fn rect_pattern_options_to_gui(
    o: SketchRectangularPatternOptions,
) -> GuiSketchRectangularPatternOptions {
    GuiSketchRectangularPatternOptions {
        symmetric: o.symmetric,
        direction2_enabled: o.direction2_enabled,
        count_values: o.count_values,
        boundary: o.boundary.map(rect_pattern_boundary_to_gui),
        boundary_excluded: o.boundary_excluded,
    }
}

pub(crate) fn rect_pattern_options_from_gui(
    o: GuiSketchRectangularPatternOptions,
) -> SketchRectangularPatternOptions {
    SketchRectangularPatternOptions {
        symmetric: o.symmetric,
        direction2_enabled: o.direction2_enabled,
        count_values: o.count_values,
        boundary: o.boundary.map(rect_pattern_boundary_from_gui),
        boundary_excluded: o.boundary_excluded,
    }
}

pub(crate) fn rect_pattern_request_from_gui(
    r: GuiSketchRectangularPatternRequest,
) -> SketchRectangularPatternRequest {
    SketchRectangularPatternRequest {
        seed: r.seed,
        counts: r.counts,
        directions: r.directions,
        spacing: r.spacing,
        fitted: r.fitted,
        suppressed: r.suppressed,
        associative: r.associative,
        options: rect_pattern_options_from_gui(r.options),
    }
}

pub(crate) fn rect_pattern_to_gui(p: SketchRectangularPattern) -> GuiSketchRectangularPattern {
    GuiSketchRectangularPattern {
        id: p.id,
        definition: GuiSketchRectangularPatternDefinition {
            seed: p.definition.seed,
            counts: p.definition.counts,
            directions: p.definition.directions,
            spacing: p.definition.spacing,
            fitted: p.definition.fitted,
            suppressed: p.definition.suppressed,
            options: rect_pattern_options_to_gui(p.definition.options),
        },
        members: p
            .members
            .into_iter()
            .map(|m| GuiSketchRectangularPatternMember {
                index: m.index,
                entities: m.entities,
            })
            .collect(),
    }
}

pub(crate) fn circular_pattern_to_gui(p: SketchCircularPattern) -> GuiSketchCircularPattern {
    GuiSketchCircularPattern { id: p.id }
}

pub(crate) fn geometry_text_direction_to_gui(d: GeometryTextDirection) -> GuiGeometryTextDirection {
    match d {
        GeometryTextDirection::Forward => GuiGeometryTextDirection::Forward,
        GeometryTextDirection::Reverse => GuiGeometryTextDirection::Reverse,
    }
}

pub(crate) fn geometry_text_direction_from_gui(
    d: GuiGeometryTextDirection,
) -> GeometryTextDirection {
    match d {
        GuiGeometryTextDirection::Forward => GeometryTextDirection::Forward,
        GuiGeometryTextDirection::Reverse => GeometryTextDirection::Reverse,
    }
}

pub(crate) fn geometry_text_position_to_gui(p: GeometryTextPosition) -> GuiGeometryTextPosition {
    match p {
        GeometryTextPosition::First => GuiGeometryTextPosition::First,
        GeometryTextPosition::Second => GuiGeometryTextPosition::Second,
    }
}

pub(crate) fn geometry_text_position_from_gui(p: GuiGeometryTextPosition) -> GeometryTextPosition {
    match p {
        GuiGeometryTextPosition::First => GeometryTextPosition::First,
        GuiGeometryTextPosition::Second => GeometryTextPosition::Second,
    }
}

pub(crate) fn geometry_text_run_to_gui(r: GeometryTextCharacterRun) -> GuiGeometryTextCharacterRun {
    GuiGeometryTextCharacterRun {
        start: r.start,
        end: r.end,
        family: r.family,
        height_cm: r.height_cm,
    }
}

pub(crate) fn geometry_text_run_from_gui(
    r: GuiGeometryTextCharacterRun,
) -> GeometryTextCharacterRun {
    GeometryTextCharacterRun {
        start: r.start,
        end: r.end,
        family: r.family,
        height_cm: r.height_cm,
    }
}

pub(crate) fn text_field_projection_to_gui(
    p: SketchTextFieldProjection,
) -> GuiSketchTextFieldProjection {
    GuiSketchTextFieldProjection {
        content: p.content,
        fields: p
            .fields
            .into_iter()
            .map(|span| GuiSketchTextFieldSpan {
                authored: span.authored,
                display: span.display,
            })
            .collect(),
    }
}
