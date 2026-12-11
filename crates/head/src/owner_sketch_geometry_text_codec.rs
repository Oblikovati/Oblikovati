// SPDX-License-Identifier: GPL-2.0-only
//! Draft/model conversions and numeric parsing for Geometry Text.
use super::GeometryTextActiveDraft;
use oblikovati_api::types::{SketchTextStyle, TEXT_ALIGN_BASELINE, TEXT_ALIGN_LEFT};
use oblikovati_gui::{GuiSketchGeometryTextDraft, GuiSketchTextFormatting};
use oblikovati_model::sketch::SketchGeometryTextLayout;

pub(super) fn default_draft(path_is_arc: bool) -> GuiSketchGeometryTextDraft {
    GuiSketchGeometryTextDraft {
        path_is_arc,
        ..Default::default()
    }
}

pub(super) fn draft_from_model(
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    path_is_arc: bool,
) -> GuiSketchGeometryTextDraft {
    let offset_mm = if layout.offset_cm.abs() < 1e-9 {
        "0".into()
    } else {
        format!("{:.3}", layout.offset_cm * 10.0)
    };
    let start_deg = layout.start_angle_rad.to_degrees();
    let start_angle_degrees = if start_deg.abs() < 1e-9 {
        "0".into()
    } else {
        format!("{start_deg:.2}")
    };
    let stretch_percent = if (layout.stretch_percent - layout.stretch_percent.round()).abs() < 1e-6
    {
        format!("{}", layout.stretch_percent.round() as i64)
    } else {
        format!("{:.2}", layout.stretch_percent)
    };
    GuiSketchGeometryTextDraft {
        path_is_arc,
        path_pick_active: false,
        content: style.content.clone(),
        family: if style.family.is_empty() {
            "Tahoma".into()
        } else {
            style.family.clone()
        },
        height_mm: format!("{:.2}", style.height * 10.0),
        h_align: if style.h_align.0.is_empty() {
            TEXT_ALIGN_LEFT
        } else {
            style.h_align.clone()
        },
        direction: crate::runtime::gui_dto_bridge::geometry_text_direction_to_gui(layout.direction),
        position: crate::runtime::gui_dto_bridge::geometry_text_position_to_gui(layout.position),
        fit_to_path: layout.fit_to_path,
        offset_mm,
        stretch_percent,
        start_angle_degrees,
        formatting: Box::new(GuiSketchTextFormatting {
            line_spacing: style.line_spacing.clone(),
            runs: style.formatting_runs.clone(),
            stacked_fractions: style.stacked_fractions.clone(),
            linked_fields: style.linked_fields.clone(),
        }),
        character_runs: layout
            .character_runs
            .iter()
            .cloned()
            .map(crate::runtime::gui_dto_bridge::geometry_text_run_to_gui)
            .collect(),
        nested_format_open: false,
        nested_format_draft: None,
    }
}

pub(super) fn build_model_payload(
    active: &GeometryTextActiveDraft,
) -> Result<(SketchTextStyle, SketchGeometryTextLayout), String> {
    let fields = &active.fields;
    let height_mm = parse_finite(&fields.height_mm, "size in mm")?;
    if height_mm <= 0.01 {
        return Err("Enter a size greater than .01 mm.".into());
    }
    let offset_mm = parse_finite_or_zero(&fields.offset_mm, "offset in mm")?;
    let stretch_percent = parse_finite(&fields.stretch_percent, "stretch percent")?;
    if stretch_percent <= 0.0 {
        return Err("The expression evaluates out of the expected range.".into());
    }
    let start_angle_deg = if fields.path_is_arc {
        parse_finite_or_zero(&fields.start_angle_degrees, "start angle in degrees")?
    } else {
        0.0
    };
    let style = SketchTextStyle {
        content: fields.content.clone(),
        family: fields.family.trim().into(),
        height: height_mm / 10.0,
        rotation: 0.0,
        h_align: fields.h_align.clone(),
        v_align: TEXT_ALIGN_BASELINE,
        line_spacing: fields.formatting.line_spacing.clone(),
        formatting_runs: fields.formatting.runs.clone(),
        stacked_fractions: fields.formatting.stacked_fractions.clone(),
        linked_fields: fields.formatting.linked_fields.clone(),
        ..Default::default()
    };
    let layout = SketchGeometryTextLayout {
        path: active.path,
        direction: crate::runtime::gui_dto_bridge::geometry_text_direction_from_gui(
            fields.direction,
        ),
        position: crate::runtime::gui_dto_bridge::geometry_text_position_from_gui(fields.position),
        fit_to_path: fields.fit_to_path,
        offset_cm: offset_mm / 10.0,
        stretch_percent,
        start_angle_rad: start_angle_deg.to_radians(),
        character_runs: fields
            .character_runs
            .iter()
            .cloned()
            .map(crate::runtime::gui_dto_bridge::geometry_text_run_from_gui)
            .collect(),
    };
    Ok((style, layout))
}

fn parse_finite(raw: &str, label: &str) -> Result<f64, String> {
    let cleaned = raw
        .trim()
        .trim_end_matches("mm")
        .trim_end_matches("deg")
        .trim_end_matches('°')
        .trim_end_matches('%')
        .trim();
    cleaned
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("geometry text {label} {raw:?}: expected a finite number"))
}

fn parse_finite_or_zero(raw: &str, label: &str) -> Result<f64, String> {
    if raw.trim().is_empty() {
        return Ok(0.0);
    }
    parse_finite(raw, label)
}
