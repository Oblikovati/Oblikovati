// SPDX-License-Identifier: GPL-2.0-only
//! Shared fastener clearance tables, parsers, and cross-section diagram helpers for Hole and Slot dialogs.

use crate::{GuiHoleSeatKind, GuiHoleTermination};
use imgui::{DrawListMut, Ui};
use oblikovati_model::feature::hole::{HoleFastenerFit, HoleOriginPlane, HoleTerminationSurface};

pub(crate) const CLEARANCE_STANDARDS: &[&str] =
    &["ANSI Unified Screw Threads", "ISO Metric profile"];

pub(crate) const CLEARANCE_FASTENER_TYPES: &[&str] = &[
    "Hex Head Bolt",
    "Socket Head Cap Screw",
    "Flat Head Machine Screw",
];

pub(crate) const CLEARANCE_SIZES: &[&str] = &[
    "#0", "#2", "#4", "#6", "#8", "#10", "1/4", "5/16", "3/8", "1/2",
];

pub(crate) fn fit_label(fit: HoleFastenerFit) -> &'static str {
    match fit {
        HoleFastenerFit::Close => "Close",
        HoleFastenerFit::Normal => "Normal",
        HoleFastenerFit::Loose => "Loose",
    }
}

pub(crate) fn termination_label(termination: GuiHoleTermination) -> &'static str {
    match termination {
        GuiHoleTermination::Distance => "Distance",
        GuiHoleTermination::ThroughAll => "Through All",
        GuiHoleTermination::ToSurface => "To Surface",
    }
}

pub(crate) fn surface_label(surface: &HoleTerminationSurface) -> &'static str {
    match surface {
        HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xy) => "1 Surface (XY Plane)",
        HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xz) => "1 Surface (XZ Plane)",
        HoleTerminationSurface::OriginPlane(HoleOriginPlane::Yz) => "1 Surface (YZ Plane)",
        HoleTerminationSurface::WorkPlane(_) => "1 Surface (Work Plane)",
        HoleTerminationSurface::Face(_) => "1 Surface",
    }
}

pub(crate) fn parse_browser_plane(reference: &str) -> Option<HoleTerminationSurface> {
    let trimmed = reference.trim();
    if let Some(raw_id) = trimmed.strip_prefix("datum/v1/")
        && let Ok(id) = raw_id.parse::<u64>()
        && id != 0
    {
        return Some(HoleTerminationSurface::WorkPlane(
            oblikovati_model::feature::FeatureId(id),
        ));
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("xy") {
        Some(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xy))
    } else if lower.contains("xz") {
        Some(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xz))
    } else if lower.contains("yz") {
        Some(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Yz))
    } else {
        None
    }
}

pub(crate) fn parse_length_mm(text: &str) -> Option<f64> {
    let trimmed = text.trim().replace(',', ".");
    let (num_str, factor) = if let Some(s) = trimmed.strip_suffix("mm") {
        (s.trim(), 1.0)
    } else if let Some(s) = trimmed.strip_suffix("cm") {
        (s.trim(), 10.0)
    } else if let Some(s) = trimmed.strip_suffix("in") {
        (s.trim(), 25.4)
    } else {
        (trimmed.as_str(), 1.0)
    };
    let value: f64 = num_str.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value * factor)
}

pub(crate) fn parse_rotation_deg(text: &str) -> Option<f64> {
    let trimmed = text
        .trim()
        .replace(',', ".")
        .replace('\u{00b0}', "")
        .replace("deg", "");
    let value: f64 = trimmed.trim().parse().ok()?;
    value.is_finite().then_some(value)
}

pub(crate) fn parse_angle_deg(text: &str) -> Option<f64> {
    let value = parse_rotation_deg(text)?;
    (value > 0.0 && value < 180.0).then_some(value)
}

pub(crate) fn common_clearance_dimensions(
    size: &str,
    fit: HoleFastenerFit,
) -> Option<(&'static str, &'static str, &'static str)> {
    match (size, fit) {
        ("#4", HoleFastenerFit::Close) => Some(("3.05 mm", "5.84 mm", "2.85 mm")),
        ("#4", HoleFastenerFit::Normal) => Some(("3.26 mm", "5.84 mm", "2.85 mm")),
        ("#4", HoleFastenerFit::Loose) => Some(("3.45 mm", "6.10 mm", "3.18 mm")),
        ("#6", HoleFastenerFit::Close) => Some(("3.66 mm", "6.80 mm", "3.50 mm")),
        ("#6", HoleFastenerFit::Normal) => Some(("3.80 mm", "6.80 mm", "3.50 mm")),
        ("#6", HoleFastenerFit::Loose) => Some(("4.04 mm", "7.10 mm", "3.80 mm")),
        ("#8", HoleFastenerFit::Close) => Some(("4.39 mm", "7.90 mm", "4.20 mm")),
        ("#8", HoleFastenerFit::Normal) => Some(("4.50 mm", "7.90 mm", "4.20 mm")),
        ("#8", HoleFastenerFit::Loose) => Some(("4.75 mm", "8.30 mm", "4.50 mm")),
        _ => None,
    }
}

pub(crate) fn default_clearance_fallback(
    fit: HoleFastenerFit,
) -> (&'static str, &'static str, &'static str) {
    match fit {
        HoleFastenerFit::Close => ("4.80 mm", "8.80 mm", "4.60 mm"),
        HoleFastenerFit::Normal => ("5.10 mm", "9.00 mm", "4.80 mm"),
        HoleFastenerFit::Loose => ("5.40 mm", "9.40 mm", "5.10 mm"),
    }
}

pub(crate) const DIAGRAM_OUTLINE: [f32; 4] = [0.82, 0.86, 0.92, 1.0];
pub(crate) const DIAGRAM_DIM: [f32; 4] = [0.46, 0.78, 0.96, 1.0];

pub(crate) fn draw_diagram_frame(ui: &Ui, height: f32, invalid: bool) -> ([f32; 2], f32) {
    let width = ui.content_region_avail()[0].max(160.0);
    let origin = ui.cursor_screen_pos();
    ui.dummy([width, height]);
    let dl = ui.get_window_draw_list();
    let bg = [0.13, 0.14, 0.16, 1.0];
    let border = if invalid {
        [0.86, 0.25, 0.25, 1.0]
    } else {
        [0.28, 0.30, 0.35, 1.0]
    };
    let p_max = [origin[0] + width, origin[1] + height];
    dl.add_rect(origin, p_max, bg)
        .filled(true)
        .rounding(3.0)
        .build();
    dl.add_rect(origin, p_max, border)
        .rounding(3.0)
        .thickness(1.0)
        .build();
    (origin, width)
}

pub(crate) struct CrossSectionParams<'a> {
    pub origin_y: f32,
    pub cx: f32,
    pub top_y: f32,
    pub bot_y: f32,
    pub bore_half: f32,
    pub seat_half: f32,
    pub seat_y: f32,
    pub spotface_y: f32,
    pub tip_drop: f32,
    pub text_top_offset: f32,
    pub text_side_offset: f32,
    pub point_text_x_offset: f32,
    pub seat: GuiHoleSeatKind,
    pub termination: GuiHoleTermination,
    pub pointed_bottom: bool,
    pub seat_span: &'a str,
    pub seat_depth: &'a str,
    pub seat_angle: &'a str,
    pub point_angle: &'a str,
}

pub(crate) fn draw_cross_section_profile(dl: &DrawListMut<'_>, p: &CrossSectionParams<'_>) {
    let outline = DIAGRAM_OUTLINE;
    let dim = DIAGRAM_DIM;
    let line = |a: [f32; 2], b: [f32; 2], thickness: f32| {
        dl.add_line(a, b, outline).thickness(thickness).build();
    };
    match p.seat {
        GuiHoleSeatKind::None => {
            line(
                [p.cx - p.seat_half, p.top_y],
                [p.cx - p.bore_half, p.top_y],
                1.2,
            );
            line(
                [p.cx + p.bore_half, p.top_y],
                [p.cx + p.seat_half, p.top_y],
                1.2,
            );
            line(
                [p.cx - p.bore_half, p.top_y],
                [p.cx - p.bore_half, p.bot_y],
                1.5,
            );
            line(
                [p.cx + p.bore_half, p.top_y],
                [p.cx + p.bore_half, p.bot_y],
                1.5,
            );
        }
        GuiHoleSeatKind::Counterbore | GuiHoleSeatKind::Spotface => {
            let sy = if p.seat == GuiHoleSeatKind::Spotface {
                p.spotface_y
            } else {
                p.seat_y
            };
            line([p.cx - p.seat_half, p.top_y], [p.cx - p.seat_half, sy], 1.5);
            line([p.cx + p.seat_half, p.top_y], [p.cx + p.seat_half, sy], 1.5);
            line([p.cx - p.seat_half, sy], [p.cx - p.bore_half, sy], 1.5);
            line([p.cx + p.bore_half, sy], [p.cx + p.seat_half, sy], 1.5);
            line([p.cx - p.bore_half, sy], [p.cx - p.bore_half, p.bot_y], 1.5);
            line([p.cx + p.bore_half, sy], [p.cx + p.bore_half, p.bot_y], 1.5);
            dl.add_text(
                [p.cx - 18.0, p.origin_y + p.text_top_offset],
                dim,
                p.seat_span,
            );
            dl.add_text(
                [p.cx + p.seat_half + p.text_side_offset, p.top_y + 2.0],
                dim,
                p.seat_depth,
            );
        }
        GuiHoleSeatKind::Countersink => {
            line(
                [p.cx - p.seat_half, p.top_y],
                [p.cx - p.bore_half, p.seat_y],
                1.5,
            );
            line(
                [p.cx + p.seat_half, p.top_y],
                [p.cx + p.bore_half, p.seat_y],
                1.5,
            );
            line(
                [p.cx - p.bore_half, p.seat_y],
                [p.cx - p.bore_half, p.bot_y],
                1.5,
            );
            line(
                [p.cx + p.bore_half, p.seat_y],
                [p.cx + p.bore_half, p.bot_y],
                1.5,
            );
            dl.add_text(
                [p.cx - 18.0, p.origin_y + p.text_top_offset],
                dim,
                p.seat_span,
            );
            let angle_text = format_angle_callout(p.seat_angle);
            dl.add_text(
                [p.cx + p.seat_half + p.text_side_offset, p.top_y + 2.0],
                dim,
                &angle_text,
            );
        }
    }
    if p.termination == GuiHoleTermination::Distance {
        if p.pointed_bottom {
            let tip_y = p.bot_y + p.tip_drop;
            line([p.cx - p.bore_half, p.bot_y], [p.cx, tip_y], 1.5);
            line([p.cx + p.bore_half, p.bot_y], [p.cx, tip_y], 1.5);
            let point_text = format_angle_callout(p.point_angle);
            dl.add_text(
                [p.cx + p.bore_half + p.point_text_x_offset, p.bot_y - 4.0],
                dim,
                &point_text,
            );
        } else {
            line(
                [p.cx - p.bore_half, p.bot_y],
                [p.cx + p.bore_half, p.bot_y],
                1.5,
            );
        }
    } else {
        dl.add_line([p.cx - p.bore_half, p.bot_y], [p.cx - 3.0, p.bot_y], dim)
            .thickness(1.0)
            .build();
        dl.add_line([p.cx + 3.0, p.bot_y], [p.cx + p.bore_half, p.bot_y], dim)
            .thickness(1.0)
            .build();
    }
}

pub(crate) fn format_angle_callout(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains('\u{00b0}') {
        trimmed.to_owned()
    } else {
        let cleaned = trimmed.trim_end_matches("deg").trim();
        format!("{cleaned}\u{00b0}")
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn consume_fastener_pick<P: Clone + PartialEq>(
    editing_is_none: bool,
    termination: GuiHoleTermination,
    browser_plane: Option<&str>,
    termination_surface: &mut Option<HoleTerminationSurface>,
    incoming_pick: Option<&P>,
    consumed_pick: &mut Option<P>,
    selected_model_face: Option<&Vec<u8>>,
    face: &mut Option<Vec<u8>>,
    apply_pick: impl FnOnce(&P, &mut Option<Vec<u8>>),
) {
    if let Some(plane_ref) = browser_plane
        && termination == GuiHoleTermination::ToSurface
        && let Some(surface) = parse_browser_plane(plane_ref)
    {
        *termination_surface = Some(surface);
    }
    if editing_is_none {
        if let Some(pick) = incoming_pick
            && consumed_pick.as_ref() != Some(pick)
        {
            *consumed_pick = Some(pick.clone());
            apply_pick(pick, face);
        } else if face.is_none()
            && let Some(model_face) = selected_model_face
        {
            *face = Some(model_face.clone());
        }
    }
}

/// Draw the collapsible "Input Geometry -> Positions" section shared by Hole and Slot dialogs.
pub(crate) fn draw_input_geometry_positions(ui: &Ui, open: &mut bool, has_pos: bool) {
    let header_label = if *open {
        "v Input Geometry"
    } else {
        "> Input Geometry"
    };
    if crate::widget_abi::selectable(ui, header_label, false, false) {
        *open = !*open;
    }
    if !*open {
        return;
    }
    crate::theme::property_label(ui, "Positions");
    crate::feature_properties::draw_pick_pill(
        ui,
        if has_pos {
            "1 Position"
        } else {
            "Select positions"
        },
        has_pos,
    );
}

/// Draw the 4-way Seat selector row (`None`, `C'bore`, `Spotface`, `C'sink`).
/// Returns `Some(new_seat)` when the user selects a different seat.
pub(crate) fn draw_seat_selector(
    ui: &Ui,
    current: GuiHoleSeatKind,
    invalid: bool,
    row_w: f32,
    btn_h: f32,
) -> Option<GuiHoleSeatKind> {
    ui.text("Seat");
    let seat_bad = invalid && current != GuiHoleSeatKind::None;
    let mut picked = None;
    for (idx, (seat, label, share)) in [
        (GuiHoleSeatKind::None, "None", 0.20_f32),
        (GuiHoleSeatKind::Counterbore, "C'bore", 0.25),
        (GuiHoleSeatKind::Spotface, "Spotface", 0.31),
        (GuiHoleSeatKind::Countersink, "C'sink", 0.24),
    ]
    .into_iter()
    .enumerate()
    {
        if idx > 0 {
            ui.same_line_with_spacing(0.0, 3.0);
        }
        let selected = current == seat;
        if crate::feature_properties::feature_controls::toggle_button(
            ui,
            label,
            selected,
            selected && seat_bad,
            [row_w * share, btn_h],
        ) && !selected
        {
            picked = Some(seat);
        }
    }
    picked
}

/// Draw Standard / Fastener Type / Size / Fit combos for clearance holes and slots.
/// Returns `true` if any fastener field changed.
pub(crate) fn draw_clearance_fastener_controls(
    ui: &Ui,
    id_prefix: &str,
    fastener: &mut Option<oblikovati_model::feature::hole::HoleFastenerSpec>,
    default_spec: fn() -> oblikovati_model::feature::hole::HoleFastenerSpec,
) -> bool {
    use crate::feature_properties::feature_controls::draw_combo_row;
    let mut spec = fastener.clone().unwrap_or_else(default_spec);
    let mut changed = false;
    changed |= draw_combo_row(
        ui,
        "Standard",
        &format!("##{id_prefix}-std"),
        &mut spec.standard,
        CLEARANCE_STANDARDS,
    );
    changed |= draw_combo_row(
        ui,
        "Fastener Type",
        &format!("##{id_prefix}-fastener"),
        &mut spec.fastener_type,
        CLEARANCE_FASTENER_TYPES,
    );
    changed |= draw_combo_row(
        ui,
        "Size",
        &format!("##{id_prefix}-size"),
        &mut spec.size,
        CLEARANCE_SIZES,
    );
    let mut fit_text = fit_label(spec.fit).to_owned();
    if draw_combo_row(
        ui,
        "Fit",
        &format!("##{id_prefix}-fit"),
        &mut fit_text,
        &["Close", "Normal", "Loose"],
    ) {
        spec.fit = match fit_text.as_str() {
            "Close" => HoleFastenerFit::Close,
            "Loose" => HoleFastenerFit::Loose,
            _ => HoleFastenerFit::Normal,
        };
        changed = true;
    }
    *fastener = Some(spec);
    changed
}

/// Draw Termination combo + optional To Surface pick pill.
pub(crate) fn draw_termination_controls(
    ui: &Ui,
    combo_id: &str,
    termination: &mut GuiHoleTermination,
    termination_surface: Option<&HoleTerminationSurface>,
) {
    let mut term_text = termination_label(*termination).to_owned();
    if crate::feature_properties::feature_controls::draw_combo_row(
        ui,
        "Termination",
        combo_id,
        &mut term_text,
        &["Distance", "Through All", "To Surface"],
    ) {
        *termination = match term_text.as_str() {
            "Distance" => GuiHoleTermination::Distance,
            "To Surface" => GuiHoleTermination::ToSurface,
            _ => GuiHoleTermination::ThroughAll,
        };
    }
    if *termination == GuiHoleTermination::ToSurface {
        crate::theme::property_label(ui, "Surface");
        let pill = termination_surface
            .map(surface_label)
            .unwrap_or("Select surface");
        crate::feature_properties::draw_pick_pill(ui, pill, termination_surface.is_some());
    }
}

/// Draw a labeled 2-option toggle row (`false_label` / `true_label`).
pub(crate) fn draw_bool_toggle_row(
    ui: &Ui,
    label: &str,
    false_label: &str,
    true_label: &str,
    value: &mut bool,
) {
    use crate::feature_properties::feature_controls::toggle_button;
    crate::theme::property_label(ui, label);
    let half = ((ui.content_region_avail()[0] - 4.0) * 0.5).max(40.0);
    if toggle_button(ui, false_label, !*value, false, [half, 20.0]) {
        *value = false;
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if toggle_button(ui, true_label, *value, false, [half, 20.0]) {
        *value = true;
    }
}
