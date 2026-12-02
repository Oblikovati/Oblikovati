// SPDX-License-Identifier: GPL-2.0-only
//! Entity-level color, line style, and line weight resolution for sketch display.
use crate::ViewportSketchDisplay;
use martensite_tkservice::aspect::AspectTypeOfLine;
use oblikovati_martensite::planar_curve::sketch::SketchDisplayEntity;
use oblikovati_model::theme::Rgba;

pub(super) fn entity_color_for(
    sketch: &ViewportSketchDisplay,
    entity: oblikovati_model::sketch::SketchEntityId,
    selected: bool,
    is_text: bool,
    instance_color: Option<&oblikovati_api::types::Color>,
    palette: &crate::ViewportSketchPalette,
    show_format: bool,
) -> Rgba {
    if selected {
        return palette.selected.clone();
    }
    if let Some(color) = instance_color {
        return super::api_color(color);
    }
    if show_format
        && let Some(color) = sketch
            .geometry
            .entity_format_overrides()
            .get(&entity)
            .map(|format| &format.override_color)
            .filter(|color| color.source == oblikovati_api::types::OVERRIDE_COLOR_SOURCE)
    {
        return super::api_color(color);
    }
    if let Some(color) = &sketch.line_color {
        return color.clone();
    }
    if is_text {
        return palette.geometry.clone();
    }
    match sketch.entity_states.get(&entity) {
        Some(oblikovati_model::sketch::SketchEntityConstraintState::Projected) => {
            palette.projected.clone()
        }
        Some(oblikovati_model::sketch::SketchEntityConstraintState::Construction) => {
            palette.construction.clone()
        }
        Some(oblikovati_model::sketch::SketchEntityConstraintState::OverConstrained) => {
            palette.over_constrained.clone()
        }
        Some(oblikovati_model::sketch::SketchEntityConstraintState::FullyConstrained) => {
            palette.fully_constrained.clone()
        }
        Some(oblikovati_model::sketch::SketchEntityConstraintState::UnderConstrained) | None => {
            palette.geometry.clone()
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BlockLineOverride<'a> {
    pub instance_line_type: Option<&'a str>,
    pub instance_line_weight: Option<f32>,
    pub definition_line_type: Option<&'a str>,
    pub definition_line_weight: Option<f32>,
}

#[cfg(test)]
pub(super) fn entity_line_style(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    show_format: bool,
) -> AspectTypeOfLine {
    entity_line_style_with_override(sketch, entity, show_format, None)
}

pub(super) fn entity_line_style_with_override(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    show_format: bool,
    block_override: Option<BlockLineOverride<'_>>,
) -> AspectTypeOfLine {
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

pub(in crate::renderer) fn curve_role_line_style(
    construction: bool,
    centerline: bool,
) -> AspectTypeOfLine {
    if centerline {
        return AspectTypeOfLine::Dotdash;
    }
    if construction {
        return AspectTypeOfLine::Dash;
    }
    AspectTypeOfLine::Solid
}

pub(super) fn format_line_style(
    name: &str,
    construction: bool,
    centerline: bool,
) -> AspectTypeOfLine {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "" | "default" | "by layer" | "continuous" => {
            curve_role_line_style(construction, centerline)
        }
        "dashed" | "hidden" | "dash space" => AspectTypeOfLine::Dash,
        "dot" | "dotted" => AspectTypeOfLine::Dot,
        _ if lower.starts_with("dashed") || lower.starts_with("hidden") => AspectTypeOfLine::Dash,
        _ if lower.starts_with("dot") => AspectTypeOfLine::Dot,
        _ => AspectTypeOfLine::Dotdash,
    }
}

#[cfg(test)]
pub(super) fn entity_line_width(
    sketch: &ViewportSketchDisplay,
    entity: &SketchDisplayEntity,
    show_format: bool,
) -> f64 {
    entity_line_width_with_override(sketch, entity, show_format, None)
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
