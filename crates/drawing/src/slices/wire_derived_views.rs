// SPDX-License-Identifier: GPL-2.0-only
//! Derived view creation wire handlers (`addProjected`, `addSection`, `addDetail`).

use crate::{
    model::{
        DEFAULT_SECTION_DEPTH_MM, DetailCutoutShape, DetailFenceShape, DrawingBaseViewDefinition,
        DrawingDetailSpec, DrawingDocument, DrawingSectionSpec, ProjectedDirection,
        SectionArrowheadStyle, SectionCutEdges, SectionDepthMode, SectionMethod,
        next_detail_identifier, next_section_identifier, projected_orientation,
    },
    models::DrawingModels,
    slices::wire::{
        decode_json, encode_json, find_view, next_view_name, project_counts, to_view_info, wire_err,
    },
    tolerances::GEOM_EPS,
};
use oblikovati_api::{
    types::FROM_BASE_VIEW_STYLE,
    wire::{
        AddDetailViewArgs, AddProjectedViewArgs, AddSectionViewArgs,
        METHOD_DRAWING_VIEWS_ADD_DETAIL, METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        METHOD_DRAWING_VIEWS_ADD_SECTION, ViewResult,
    },
};
use oblikovati_foundation::DomainError;

pub(super) fn handle_add_projected(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddProjectedViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_PROJECTED, json)?;
    let def = build_projected_def(doc, &args)?;
    commit_derived_view(doc, def, models)
}

pub(super) fn handle_add_section(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddSectionViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_SECTION, json)?;
    let def = build_section_def(doc, &args)?;
    commit_derived_view(doc, def, models)
}

pub(super) fn handle_add_detail(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddDetailViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_DETAIL, json)?;
    let def = build_detail_def(doc, &args)?;
    commit_derived_view(doc, def, models)
}

fn commit_derived_view(
    doc: &mut DrawingDocument,
    def: DrawingBaseViewDefinition,
    models: &DrawingModels<'_>,
) -> Result<String, DomainError> {
    let counts = project_counts(&doc.sheets()[doc.active_sheet()].views, &def, models)?;
    doc.add_view_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addDerivedView", e))?;
    encode_json(&ViewResult {
        view: to_view_info(&def, counts),
    })
}

fn build_projected_def(
    doc: &DrawingDocument,
    args: &AddProjectedViewArgs,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let parent = find_view(doc, doc.active_sheet(), &args.base_view)?;
    let dir = parse_proj_dir(&args.direction)?;
    let orient = projected_orientation(parent.orientation, dir, doc.recipe().standard);
    let name = next_view_name(doc, &args.name);
    let mut view = DrawingBaseViewDefinition::new_projected(
        &name,
        &parent.name,
        orient,
        parent.scale,
        [args.center_xmm, args.center_ymm],
    )
    .map_err(|e| wire_err("addProjected", e))?;
    view.projected_direction = Some(args.direction.clone());
    Ok(view)
}

fn parse_proj_dir(raw: &str) -> Result<ProjectedDirection, DomainError> {
    ProjectedDirection::parse(raw)
        .ok_or_else(|| wire_err("direction", format!("projected direction, got {raw:?}")))
}

fn build_section_def(
    doc: &DrawingDocument,
    args: &AddSectionViewArgs,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let section_type = parse_section_type(&args.section_type)?;
    let p = find_view(doc, doc.active_sheet(), &args.parent_view)?;
    let spec = build_section_spec(doc, p, args)?;
    let name = next_view_name(doc, &args.name);
    let mut view = make_section_view(&name, p, [args.center_xmm, args.center_ymm], spec)?;
    view.section_type = Some(section_type.into());
    Ok(view)
}

fn make_section_view(
    name: &str,
    p: &DrawingBaseViewDefinition,
    center: [f64; 2],
    spec: DrawingSectionSpec,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    DrawingBaseViewDefinition::new_section(name, p, p.scale, FROM_BASE_VIEW_STYLE, center, spec)
        .map_err(|e| wire_err("addSection", e))
}

fn parse_section_type(raw: &str) -> Result<&'static str, DomainError> {
    match raw {
        "" | "none" => Ok("none"),
        "quarter" => Ok("quarter"),
        "half" => Ok("half"),
        "threeQuarter" => Ok("threeQuarter"),
        other => Err(wire_err(
            "sectionType",
            format!("none|quarter|half|threeQuarter, got {other:?}"),
        )),
    }
}

fn build_section_spec(
    doc: &DrawingDocument,
    parent: &DrawingBaseViewDefinition,
    args: &AddSectionViewArgs,
) -> Result<DrawingSectionSpec, DomainError> {
    let id = next_section_id(doc);
    let ends = vec![[args.x1, args.y1], [args.x2, args.y2]];
    let points = args.points.clone().unwrap_or(ends);
    let is_stepped = args.points.is_some();
    let center = [parent.center_x_mm, parent.center_y_mm];
    let from_center = |point: [f64; 2]| [0, 1].map(|k| point[k] - center[k]);
    let line = points.iter().copied().map(from_center).collect();
    let spec = make_section_spec(id, line, args.reverse, section_depth(args));
    if is_stepped {
        check_stepped_line(&points)?;
        let turned = |cause| wire_err("sectionPoints", format!("a line without {cause}"));
        spec.legs(None).map_err(turned)?;
    }
    Ok(spec)
}

/// The view shows the cuts in one plane, thus each segment is a cut along the first one or a step
/// across it.
fn check_stepped_line(points: &[[f64; 2]]) -> Result<(), DomainError> {
    let sides: Vec<[f64; 2]> = points
        .windows(2)
        .map(|s| [0, 1].map(|k| s[1][k] - s[0][k]))
        .collect();
    let Some(first) = sides.first().copied() else {
        return stepped_line_err("two or more points", points);
    };
    if !sides.iter().all(|s| s[0].hypot(s[1]) > GEOM_EPS) {
        return stepped_line_err("finite points that are apart", points);
    }
    if !sides.iter().all(|s| is_parallel_or_square(first, *s)) {
        return stepped_line_err(
            "each segment parallel or at a right angle to the first one",
            points,
        );
    }
    Ok(())
}

fn stepped_line_err(expected: &str, points: &[[f64; 2]]) -> Result<(), DomainError> {
    Err(wire_err(
        "sectionPoints",
        format!("{expected}, got {points:?}"),
    ))
}

fn is_parallel_or_square(first: [f64; 2], side: [f64; 2]) -> bool {
    let limit = GEOM_EPS * side[0].hypot(side[1]).max(1.0) * first[0].hypot(first[1]);
    let along = first[0] * side[0] + first[1] * side[1];
    let across = first[0] * side[1] - first[1] * side[0];
    along.abs() <= limit || across.abs() <= limit
}

fn next_section_id(doc: &DrawingDocument) -> String {
    let views = &doc.sheets()[doc.active_sheet()].views;
    let used = views
        .iter()
        .filter_map(|v| v.section.as_ref().map(|s| s.identifier.as_str()));
    next_section_identifier(used)
}

fn section_depth(args: &AddSectionViewArgs) -> (SectionDepthMode, f64) {
    if !args.full_depth && args.section_depth_mm > 0.0 {
        (SectionDepthMode::Distance, args.section_depth_mm)
    } else {
        (SectionDepthMode::Full, DEFAULT_SECTION_DEPTH_MM)
    }
}

fn make_section_spec(
    id: String,
    line: Vec<[f64; 2]>,
    rev: bool,
    depth: (SectionDepthMode, f64),
) -> DrawingSectionSpec {
    let mut spec = base_section_spec(id, line, rev);
    spec.depth_mode = depth.0;
    spec.depth_distance_mm = depth.1;
    spec
}

fn base_section_spec(id: String, line: Vec<[f64; 2]>, rev: bool) -> DrawingSectionSpec {
    DrawingSectionSpec {
        identifier: id,
        sketch_name: String::new(),
        line_points_mm: line,
        reversed: rev,
        show_entire_line: true,
        depth_mode: SectionDepthMode::Full,
        depth_distance_mm: DEFAULT_SECTION_DEPTH_MM,
        include_slice: false,
        slice_whole_part: false,
        method: SectionMethod::Projected,
        cut_edges: SectionCutEdges::Smooth,
        view_projection: SectionMethod::Projected,
        first_arrowhead: SectionArrowheadStyle::ByStyle,
        second_arrowhead: SectionArrowheadStyle::ByStyle,
        scale_from_base: true,
    }
}

fn build_detail_def(
    doc: &DrawingDocument,
    args: &AddDetailViewArgs,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let p = find_view(doc, doc.active_sheet(), &args.parent_view)?;
    if !args.radius_mm.is_finite() || args.radius_mm <= 0.0 {
        return Err(wire_err("detailRadius", "positive finite mm"));
    }
    let scale = if args.scale > 0.0 {
        args.scale
    } else {
        p.scale * 2.0
    };
    let spec = build_detail_spec(doc, p, args);
    let name = next_view_name(doc, &args.name);
    make_detail_view(&name, p, scale, [args.center_xmm, args.center_ymm], spec)
}

fn make_detail_view(
    name: &str,
    p: &DrawingBaseViewDefinition,
    scale: f64,
    center: [f64; 2],
    spec: DrawingDetailSpec,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    DrawingBaseViewDefinition::new_detail(
        name,
        &p.name,
        p.orientation,
        scale,
        FROM_BASE_VIEW_STYLE,
        center,
        spec,
        p.source_model.clone(),
    )
    .map_err(|e| wire_err("addDetail", e))
}

fn build_detail_spec(
    doc: &DrawingDocument,
    parent: &DrawingBaseViewDefinition,
    args: &AddDetailViewArgs,
) -> DrawingDetailSpec {
    DrawingDetailSpec {
        identifier: next_detail_id(doc),
        fence_shape: DetailFenceShape::Circular,
        cutout_shape: DetailCutoutShape::Smooth,
        fence_center_mm: detail_fence_center(parent, args),
        fence_extents_mm: [args.radius_mm, args.radius_mm],
        attach_fence: false,
        full_boundary: true,
        connection_line: false,
        scale_from_base: false,
    }
}

fn detail_fence_center(p: &DrawingBaseViewDefinition, a: &AddDetailViewArgs) -> [f64; 2] {
    [
        a.boundary_xmm - p.center_x_mm,
        a.boundary_ymm - p.center_y_mm,
    ]
}

fn next_detail_id(doc: &DrawingDocument) -> String {
    let views = &doc.sheets()[doc.active_sheet()].views;
    let used = views
        .iter()
        .filter_map(|v| v.detail.as_ref().map(|d| d.identifier.as_str()));
    next_detail_identifier(used)
}
