// SPDX-License-Identifier: GPL-2.0-only
//! Entity-level color, line style, and line weight resolution for sketch display (#4308).

use super::types::{SketchLineStyle, SketchOverlayPalette, ViewportSketchDisplay};
use crate::kernel::planar_curve::sketch::SketchDisplayEntity;
use crate::sketch::{SketchEntityConstraintState, SketchEntityId, uniform_sketch_text_color};
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, Rgba, SketchTextStyle};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BlockLineOverride<'a> {
    pub instance_line_type: Option<&'a str>,
    pub instance_line_weight: Option<f32>,
    pub definition_line_type: Option<&'a str>,
    pub definition_line_weight: Option<f32>,
}

pub(super) fn entity_color_for(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    selected: bool,
    is_text: bool,
    instance_color: Option<&Color>,
    palette: &SketchOverlayPalette,
    show_format: bool,
) -> Rgba {
    if selected {
        return palette.selected.clone();
    }
    if let Some(color) = instance_color {
        return api_color(color);
    }
    if show_format
        && let Some(color) = sketch
            .geometry
            .entity_format_overrides()
            .get(&entity)
            .map(|format| &format.override_color)
            .filter(|color| color.source == OVERRIDE_COLOR_SOURCE)
    {
        return api_color(color);
    }
    if let Some(color) = &sketch.line_color {
        return color.clone();
    }
    if is_text {
        return palette.geometry.clone();
    }
    match sketch.entity_states.get(&entity) {
        Some(SketchEntityConstraintState::Projected) => palette.projected.clone(),
        Some(SketchEntityConstraintState::Construction) => palette.construction.clone(),
        Some(SketchEntityConstraintState::OverConstrained) => palette.over_constrained.clone(),
        Some(SketchEntityConstraintState::FullyConstrained) => palette.fully_constrained.clone(),
        Some(SketchEntityConstraintState::UnderConstrained) | None => palette.geometry.clone(),
    }
}

pub(super) fn entity_line_style_with_override(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    show_format: bool,
    block_override: Option<BlockLineOverride<'_>>,
) -> SketchLineStyle {
    if show_format {
        if let Some(line) = block_override
            .and_then(|o| o.instance_line_type)
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            return format_line_style(line, entity.construction, entity.centerline);
        }
        if let Some(format) = sketch
            .geometry
            .entity_format_overrides()
            .get(&entity.entity)
        {
            let line = format.line_type.0.trim();
            if !line.is_empty() {
                return format_line_style(line, entity.construction, entity.centerline);
            }
        }
        if let Some(line) = block_override
            .and_then(|o| o.definition_line_type)
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            return format_line_style(line, entity.construction, entity.centerline);
        }
    }
    curve_role_line_style(entity.construction, entity.centerline)
}

pub(super) fn curve_role_line_style(construction: bool, centerline: bool) -> SketchLineStyle {
    if centerline {
        return SketchLineStyle::DotDash;
    }
    if construction {
        return SketchLineStyle::Dash;
    }
    SketchLineStyle::Solid
}

pub(super) fn format_line_style(
    name: &str,
    construction: bool,
    centerline: bool,
) -> SketchLineStyle {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "" | "default" | "by layer" | "continuous" => {
            curve_role_line_style(construction, centerline)
        }
        "dashed" | "hidden" | "dash space" => SketchLineStyle::Dash,
        "dot" | "dotted" => SketchLineStyle::Dot,
        _ if lower.starts_with("dashed") || lower.starts_with("hidden") => SketchLineStyle::Dash,
        _ if lower.starts_with("dot") => SketchLineStyle::Dot,
        _ => SketchLineStyle::DotDash,
    }
}

pub(super) fn entity_line_width_with_override(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    show_format: bool,
    block_override: Option<BlockLineOverride<'_>>,
) -> f64 {
    if !show_format {
        return 1.0;
    }
    if let Some(weight) = block_override
        .and_then(|o| o.instance_line_weight)
        .filter(|weight| *weight > 0.0)
    {
        return (1.0 + f64::from(weight) * 2.0).clamp(1.0, 10.0);
    }
    if let Some(format) = sketch
        .geometry
        .entity_format_overrides()
        .get(&entity.entity)
        .filter(|format| format.line_weight > 0.0)
    {
        return (1.0 + format.line_weight * 2.0).clamp(1.0, 10.0);
    }
    block_override
        .and_then(|o| o.definition_line_weight)
        .filter(|weight| *weight > 0.0)
        .map_or(1.0, |weight| {
            (1.0 + f64::from(weight) * 2.0).clamp(1.0, 10.0)
        })
}

pub(super) fn sketch_text_color(style: &SketchTextStyle) -> Result<Option<&Color>, String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    uniform_sketch_text_color(&style.content, runs).ok_or_else(|| {
        "sketch text color: expected one color until per-run glyph layout is available (Martensite #576)".into()
    })
}

pub(super) fn geometry_text_color(style: &SketchTextStyle) -> Option<&Color> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    uniform_sketch_text_color(&style.content, runs)
        .unwrap_or_else(|| runs.iter().find_map(|run| run.color.as_deref()))
}

pub(super) fn api_color(color: &Color) -> Rgba {
    Rgba {
        r: f32::from(color.r) / 255.0,
        g: f32::from(color.g) / 255.0,
        b: f32::from(color.b) / 255.0,
        a: color.opacity as f32,
    }
}
