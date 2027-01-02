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
    let ov = instance_color.or_else(|| format_override_color(sketch, entity, show_format));
    if let Some(color) = ov {
        return api_color(color);
    }
    default_entity_color(sketch, entity, is_text, palette)
}

fn default_entity_color(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    is_text: bool,
    palette: &SketchOverlayPalette,
) -> Rgba {
    if let Some(color) = &sketch.line_color {
        return color.clone();
    }
    if is_text {
        return palette.geometry.clone();
    }
    constraint_state_color(sketch.entity_states.get(&entity).copied(), palette)
}

fn format_override_color(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    show_format: bool,
) -> Option<&Color> {
    show_format
        .then(|| sketch.geometry.entity_format_overrides().get(&entity))
        .flatten()
        .map(|format| &format.override_color)
        .filter(|color| color.source == OVERRIDE_COLOR_SOURCE)
}

fn constraint_state_color(
    state: Option<SketchEntityConstraintState>,
    palette: &SketchOverlayPalette,
) -> Rgba {
    match state {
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
    if show_format && let Some(line) = override_line_type(sketch, entity.entity, block_override) {
        return format_line_style(line, entity.construction, entity.centerline);
    }
    curve_role_line_style(entity.construction, entity.centerline)
}

/// The pattern of the line type when the sketch has it from a definition file.
pub(super) fn loaded_pattern<'a>(
    sketch: &'a ViewportSketchDisplay,
    entity: SketchEntityId,
    show_format: bool,
    block_override: Option<BlockLineOverride<'a>>,
) -> Option<&'a [f64]> {
    let name = override_line_type(sketch, entity, block_override).filter(|_| show_format)?;
    let loaded = sketch
        .line_types
        .iter()
        .find(|loaded| loaded.name == name)?;
    Some(&loaded.pattern)
}

fn non_empty_trimmed(s: &str) -> Option<&str> {
    let t = s.trim();
    (!t.is_empty()).then_some(t)
}

fn override_line_type<'a>(
    sketch: &'a ViewportSketchDisplay,
    entity: SketchEntityId,
    block_override: Option<BlockLineOverride<'a>>,
) -> Option<&'a str> {
    let instance = block_override
        .and_then(|o| o.instance_line_type)
        .and_then(non_empty_trimmed);
    let entity_ov = sketch
        .geometry
        .entity_format_overrides()
        .get(&entity)
        .and_then(|f| non_empty_trimmed(&f.line_type.0));
    let def = block_override
        .and_then(|o| o.definition_line_type)
        .and_then(non_empty_trimmed);
    instance.or(entity_ov).or(def)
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
    weight_width(effective_line_weight(sketch, entity.entity, block_override))
}

/// The width in pixels of a line with this weight in millimeters.
pub(super) fn weight_width(weight: Option<f64>) -> f64 {
    weight.map_or(1.0, |w| (1.0 + w * 2.0).clamp(1.0, 10.0))
}

pub(super) fn positive_weight(weight: Option<f64>) -> Option<f64> {
    weight.filter(|&w| w > 0.0)
}

fn block_weight(
    block_override: Option<BlockLineOverride<'_>>,
    pick: impl FnOnce(BlockLineOverride<'_>) -> Option<f32>,
) -> Option<f64> {
    positive_weight(block_override.and_then(pick).map(f64::from))
}

fn effective_line_weight(
    sketch: &ViewportSketchDisplay,
    entity: SketchEntityId,
    block_override: Option<BlockLineOverride<'_>>,
) -> Option<f64> {
    let inst = block_weight(block_override, |o| o.instance_line_weight);
    let ent = positive_weight(
        sketch
            .geometry
            .entity_format_overrides()
            .get(&entity)
            .map(|f| f.line_weight),
    );
    let def = block_weight(block_override, |o| o.definition_line_weight);
    inst.or(ent).or(def)
}

pub(super) fn sketch_text_color(style: &SketchTextStyle) -> Result<Option<&Color>, String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    uniform_sketch_text_color(&style.content, runs)
        .ok_or_else(|| "sketch text color: expected one color for all characters".into())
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
