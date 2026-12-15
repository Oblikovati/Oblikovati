// SPDX-License-Identifier: GPL-2.0-only
//! Drawing view specs, sketches, centerlines, and pure sheet helpers (#4308).

use super::{
    CENTERLINE_OVERSHOOT_MM, DEFAULT_OVERLAY_DESIGN_VIEW, DEFAULT_OVERLAY_LABEL_FORMAT,
    DEFAULT_OVERLAY_MODEL_STATE, GuiDetailCutoutShape, GuiDetailFenceShape,
    GuiDrawingBaseViewDefinition, GuiDrawingBreakOrientation, GuiDrawingBreakOutDepthMode,
    GuiDrawingBreakStyle, GuiDrawingOverlayLayer, GuiDrawingSheetRecipe, GuiSectionArrowheadStyle,
    GuiSectionCutEdges, GuiSectionDepthMode, GuiSectionMethod,
};
use oblikovati_api::types::{
    ALPHABETICAL_BORDER_LABEL, BorderLabelMode, DimensionUnit, DraftingStandard, DrawingViewStyle,
    HIDDEN_LINE_VIEW_STYLE, NO_BORDER_LABEL, NUMERIC_BORDER_LABEL,
};
use std::collections::BTreeSet;

const CENTERLINE_PERIOD_MM: f64 = 16.0;
const CENTERLINE_STROKES_MM: [[f64; 2]; 2] = [[0.0, 10.0], [12.5, 13.5]];
const MIN_SLICE_LINE_MM: f64 = 0.5;
const MIN_CROP_EXTENT_MM: f64 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakSpec {
    pub name: String,
    pub style: GuiDrawingBreakStyle,
    pub orientation: GuiDrawingBreakOrientation,
    pub start_offset_mm: f64,
    pub end_offset_mm: f64,
    pub gap_mm: f64,
    pub display_amplitude: f64,
    pub symbols: u8,
    pub propagate_to_parent: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingCropBoundary {
    Rectangular { min_mm: [f64; 2], max_mm: [f64; 2] },
    Circular { center_mm: [f64; 2], radius_mm: f64 },
}

impl GuiDrawingCropBoundary {
    pub fn validate(&self) -> Result<(), String> {
        self.clone().normalized().map(|_| ())
    }

    pub fn normalized(self) -> Result<Self, String> {
        match self {
            Self::Rectangular { min_mm, max_mm } => {
                let lo = [min_mm[0].min(max_mm[0]), min_mm[1].min(max_mm[1])];
                let hi = [min_mm[0].max(max_mm[0]), min_mm[1].max(max_mm[1])];
                if hi[0] - lo[0] < MIN_CROP_EXTENT_MM || hi[1] - lo[1] < MIN_CROP_EXTENT_MM {
                    return Err("crop rectangle: expected positive width and height".into());
                }
                Ok(Self::Rectangular {
                    min_mm: lo,
                    max_mm: hi,
                })
            }
            Self::Circular {
                center_mm,
                radius_mm,
            } => {
                if !radius_mm.is_finite() || radius_mm < MIN_CROP_EXTENT_MM {
                    return Err("crop circle: expected finite positive radius".into());
                }
                Ok(Self::Circular {
                    center_mm,
                    radius_mm,
                })
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingCropSpec {
    pub name: String,
    pub boundary: GuiDrawingCropBoundary,
    pub source_sketch: Option<String>,
    pub display_cut_lines: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakOutSpec {
    pub name: String,
    pub boundary: GuiDrawingCropBoundary,
    pub source_sketch: String,
    pub depth_mode: GuiDrawingBreakOutDepthMode,
    pub depth_mm: f64,
    pub depth_point_mm: Option<[f64; 2]>,
    pub target_part: Option<String>,
    pub section_all_parts: bool,
    pub components_within_section_cut: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuiDrawingViewSketchEntity {
    Line {
        start_mm: [f64; 2],
        end_mm: [f64; 2],
    },
    Circle {
        center_mm: [f64; 2],
        radius_mm: f64,
    },
    Rectangle {
        min_mm: [f64; 2],
        max_mm: [f64; 2],
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingViewSketchSpec {
    pub name: String,
    pub entities: Vec<GuiDrawingViewSketchEntity>,
}

impl GuiDrawingViewSketchSpec {
    pub fn closed_crop_boundary(&self) -> Option<GuiDrawingCropBoundary> {
        self.entities.iter().find_map(|entity| match *entity {
            GuiDrawingViewSketchEntity::Circle {
                center_mm,
                radius_mm,
            } => GuiDrawingCropBoundary::Circular {
                center_mm,
                radius_mm,
            }
            .normalized()
            .ok(),
            GuiDrawingViewSketchEntity::Rectangle { min_mm, max_mm } => {
                GuiDrawingCropBoundary::Rectangular { min_mm, max_mm }
                    .normalized()
                    .ok()
            }
            GuiDrawingViewSketchEntity::Line { .. } => None,
        })
    }

    pub fn has_closed_profile(&self) -> bool {
        self.closed_crop_boundary().is_some()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingDetailSpec {
    pub identifier: String,
    pub fence_shape: GuiDetailFenceShape,
    pub cutout_shape: GuiDetailCutoutShape,
    pub fence_center_mm: [f64; 2],
    pub fence_extents_mm: [f64; 2],
    pub attach_fence: bool,
    pub full_boundary: bool,
    pub connection_line: bool,
    pub scale_from_base: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSectionSpec {
    pub identifier: String,
    pub sketch_name: String,
    pub line_points_mm: Vec<[f64; 2]>,
    pub reversed: bool,
    pub show_entire_line: bool,
    pub depth_mode: GuiSectionDepthMode,
    pub depth_distance_mm: f64,
    pub include_slice: bool,
    pub slice_whole_part: bool,
    pub method: GuiSectionMethod,
    pub cut_edges: GuiSectionCutEdges,
    pub view_projection: GuiSectionMethod,
    pub first_arrowhead: GuiSectionArrowheadStyle,
    pub second_arrowhead: GuiSectionArrowheadStyle,
    pub scale_from_base: bool,
}

impl GuiDrawingSectionSpec {
    pub fn line_direction(&self) -> [f64; 2] {
        let first = self.line_points_mm[0];
        let last = self.line_points_mm[self.line_points_mm.len() - 1];
        let dx = last[0] - first[0];
        let dy = last[1] - first[1];
        let len = dx.hypot(dy).max(1.0e-9);
        [dx / len, dy / len]
    }

    pub fn arrow_direction(&self) -> [f64; 2] {
        let [ux, uy] = self.line_direction();
        let sign = if self.reversed { -1.0 } else { 1.0 };
        [sign * uy, -sign * ux]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSliceSpec {
    pub name: String,
    pub source_view: String,
    pub source_sketch: String,
    pub slice_line_mm: [[f64; 2]; 2],
    pub slice_whole_part: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingOverlaySpec {
    pub name: String,
    pub model_state: String,
    pub design_view: String,
    pub tangent_edges: bool,
    pub foreshortened: bool,
    pub user_work_features: bool,
    pub show_label: bool,
    pub label_format: String,
    pub style: DrawingViewStyle,
    pub layer: GuiDrawingOverlayLayer,
}

impl GuiDrawingOverlaySpec {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            model_state: DEFAULT_OVERLAY_MODEL_STATE.into(),
            design_view: DEFAULT_OVERLAY_DESIGN_VIEW.into(),
            tangent_edges: false,
            foreshortened: false,
            user_work_features: false,
            show_label: false,
            label_format: DEFAULT_OVERLAY_LABEL_FORMAT.into(),
            style: HIDDEN_LINE_VIEW_STYLE,
            layer: GuiDrawingOverlayLayer::AsOverlay,
        }
    }

    pub fn rendered_label(&self) -> String {
        if !self.show_label {
            return String::new();
        }
        let tpl = if self.label_format.is_empty() {
            DEFAULT_OVERLAY_LABEL_FORMAT
        } else {
            &self.label_format
        };
        tpl.replace("<MODEL STATE>", &self.model_state)
            .replace("<DESIGN VIEW>", &self.design_view)
            .replace("<VIEW>", &self.name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSheetSketchEntity {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    Circle {
        center: [f64; 2],
        radius_mm: f64,
    },
    Rectangle {
        corner_a: [f64; 2],
        corner_b: [f64; 2],
    },
    HatchRegion {
        x_mm: f64,
        y_mm: f64,
        width_mm: f64,
        height_mm: f64,
        pattern: String,
        scale_mm: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSheetSketch {
    pub name: String,
    pub entities: Vec<GuiDrawingSheetSketchEntity>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiDrawingStandardPreset {
    pub standard: DraftingStandard,
    pub wire_name: &'static str,
    pub text_height_mm: f64,
    pub arrow_size_mm: f64,
    pub decimal_places: i64,
    pub dimension_unit: DimensionUnit,
    pub dimension_line_mm: f64,
    pub visible_line_mm: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiDrawingCenterlines {
    origin: [f64; 2],
    length: [f64; 2],
    center: [f64; 2],
}

impl GuiDrawingCenterlines {
    pub fn from_view_bounds([lo, hi]: [[f64; 2]; 2]) -> Self {
        Self {
            origin: [
                lo[0] - CENTERLINE_OVERSHOOT_MM,
                lo[1] - CENTERLINE_OVERSHOOT_MM,
            ],
            length: [
                hi[0] - lo[0] + 2.0 * CENTERLINE_OVERSHOOT_MM,
                hi[1] - lo[1] + 2.0 * CENTERLINE_OVERSHOOT_MM,
            ],
            center: [lo[0].midpoint(hi[0]), lo[1].midpoint(hi[1])],
        }
    }

    pub fn visible_segments(&self, sheet: [f64; 2], mm_per_pixel: f64) -> Vec<[[f64; 2]; 2]> {
        let mut out = Vec::new();
        for axis in [0usize, 1] {
            let cross = 1 - axis;
            if !(0.0..=sheet[cross]).contains(&self.center[cross]) {
                continue;
            }
            let base = self.origin[axis];
            let lo = (-base).max(0.0);
            let hi = self.length[axis].min(sheet[axis] - base);
            if lo >= hi {
                continue;
            }
            let at = |dist: f64| {
                let mut pt = self.center;
                pt[axis] = base + dist;
                pt
            };
            if CENTERLINE_PERIOD_MM < mm_per_pixel {
                out.push([at(lo), at(hi)]);
                continue;
            }
            let first = (lo / CENTERLINE_PERIOD_MM).floor() as usize;
            let last = (hi / CENTERLINE_PERIOD_MM).ceil() as usize;
            for cycle in first..last {
                let offset = cycle as f64 * CENTERLINE_PERIOD_MM;
                for [a, b] in CENTERLINE_STROKES_MM {
                    let s = (offset + a).max(lo);
                    let e = (offset + b).min(hi);
                    if s < e {
                        out.push([at(s), at(e)]);
                    }
                }
            }
        }
        out
    }
}

/// Format a positive drawing scale cleanly as a ratio, e.g. `format_scale(0.5) == "1:2"`.
pub fn format_scale(scale: f64) -> String {
    if !scale.is_finite() || scale <= 0.0 {
        return "1:1".into();
    }
    let fmt_num = |val: f64| {
        let rounded = val.round();
        if (val - rounded).abs() < 1.0e-6 {
            format!("{}", rounded as i64)
        } else {
            format!("{val:.4}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        }
    };
    if scale >= 1.0 {
        format!("{}:1", fmt_num(scale))
    } else {
        format!("1:{}", fmt_num(1.0 / scale))
    }
}

/// Label a zero-based border zone, e.g. `border_zone_label(0, ALPHABETICAL_BORDER_LABEL) == "A"`.
pub fn border_zone_label(index: u64, mode: BorderLabelMode) -> String {
    if mode == NUMERIC_BORDER_LABEL {
        return (u128::from(index) + 1).to_string();
    }
    if mode == ALPHABETICAL_BORDER_LABEL {
        let mut n = index;
        let mut chars = Vec::new();
        loop {
            chars.push(char::from(b'A' + (n % 26) as u8));
            if n < 26 {
                return chars.into_iter().rev().collect();
            }
            n = n / 26 - 1;
        }
    }
    let _ = NO_BORDER_LABEL;
    String::new()
}

pub fn next_detail_identifier<'a>(existing: impl Iterator<Item = &'a str>) -> String {
    next_alpha_identifier(existing)
}

pub fn next_section_identifier<'a>(existing: impl Iterator<Item = &'a str>) -> String {
    next_alpha_identifier(existing)
}

fn next_alpha_identifier<'a>(existing: impl Iterator<Item = &'a str>) -> String {
    let used: BTreeSet<&str> = existing.collect();
    for idx in 0..702usize {
        let cand = if idx < 26 {
            ((b'A' + idx as u8) as char).to_string()
        } else {
            let adj = idx - 26;
            format!(
                "{}{}",
                (b'A' + (adj / 26) as u8) as char,
                (b'A' + (adj % 26) as u8) as char
            )
        };
        if !used.contains(cand.as_str()) {
            return cand;
        }
    }
    "A".into()
}

pub fn next_overlay_name(views: &[GuiDrawingBaseViewDefinition]) -> String {
    let mut idx = views.len().saturating_add(1).max(2);
    loop {
        let cand = format!("VIEW:{idx}");
        let taken = views
            .iter()
            .any(|v| v.name == cand || v.overlays.iter().any(|ov| ov.name == cand));
        if !taken {
            return cand;
        }
        idx += 1;
    }
}

pub fn next_view_sketch_name(sheet: &GuiDrawingSheetRecipe) -> String {
    let mut idx = 1usize;
    loop {
        let cand = format!("Sketch{idx}");
        let taken = sheet.views.iter().any(|v| {
            v.sketches.iter().any(|s| s.name == cand)
                || v.section
                    .as_ref()
                    .is_some_and(|sec| sec.sketch_name == cand)
        });
        if !taken {
            return cand;
        }
        idx += 1;
    }
}

pub fn extract_slice_line(sketch: &GuiDrawingViewSketchSpec) -> Option<[[f64; 2]; 2]> {
    sketch.entities.iter().find_map(|entity| match *entity {
        GuiDrawingViewSketchEntity::Line { start_mm, end_mm } => {
            ((end_mm[0] - start_mm[0]).hypot(end_mm[1] - start_mm[1]) >= MIN_SLICE_LINE_MM)
                .then_some([start_mm, end_mm])
        }
        _ => None,
    })
}

pub fn are_related_views(
    views: &[GuiDrawingBaseViewDefinition],
    target: &str,
    candidate: &str,
) -> bool {
    let pair = (
        views.iter().find(|v| v.name == target),
        views.iter().find(|v| v.name == candidate),
    );
    match pair {
        (Some(lhs), Some(rhs)) if target != candidate => {
            let shared = lhs.parent_view.is_some() && lhs.parent_view == rhs.parent_view;
            lhs.parent_view.as_deref() == Some(candidate)
                || rhs.parent_view.as_deref() == Some(target)
                || shared
        }
        _ => false,
    }
}
