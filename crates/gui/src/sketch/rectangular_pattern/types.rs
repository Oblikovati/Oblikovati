// SPDX-License-Identifier: GPL-2.0-only
//! Pick modes, pick payloads, and viewport overlay data for 2D Sketch Rectangular Pattern.
use crate::GuiFrameRequest;
use imgui::Ui;
use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;

/// Active viewport pick target for the 2D Sketch Rectangular Pattern dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchPatternPickMode {
    Geometry,
    Direction1,
    Direction2,
    Boundary,
    OccurrenceBasePoint {
        seed: Vec<SketchEntityId>,
    },
    Suppress {
        seed: Vec<SketchEntityId>,
        offsets: Vec<([u32; 2], [f64; 2])>,
    },
}

/// Resolved payload from a sketch viewport click while Rectangular Pattern is open.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchPatternPickPayload {
    Geometry(SketchEntityId),
    Direction1 {
        entity: SketchEntityId,
        direction: [f64; 2],
    },
    Direction2 {
        entity: SketchEntityId,
        direction: [f64; 2],
    },
    Boundary(Vec<SketchEntityId>),
    OccurrenceBasePoint {
        entity: SketchEntityId,
        position: [f64; 2],
    },
    Suppress([u32; 2]),
    BoundaryContextMenu([f32; 2]),
}

/// Monotonically sequenced viewport pick delivered from `DesktopOwner` to `RectangularPatternDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchPatternPick {
    pub sequence: u64,
    pub payload: GuiSketchPatternPickPayload,
}

/// Projected screen-space overlays for 2D sketch rectangular patterns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchPatternOverlay {
    /// Selected boundary regions projected as screen-space polygons.
    pub shaded_boundaries: Vec<Vec<[i32; 2]>>,
    /// Green occurrence base-point markers projected to screen pixels.
    pub occurrence_markers: Vec<[i32; 2]>,
    /// Suppressed occurrence outlines projected as screen-space polylines (dashed).
    pub suppressed_outlines: Vec<Vec<[i32; 2]>>,
    /// Boundary-excluded occurrence outlines projected as screen-space polylines (red dashed).
    pub excluded_outlines: Vec<Vec<[i32; 2]>>,
    /// Spacing annotations `(pixel, text)` for committed associative patterns.
    pub spacing_annotations: Vec<([i32; 2], String)>,
}

/// Combined owner-to-GUI state for 2D Sketch Rectangular Pattern.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchPatternUiState {
    pub pick: Option<GuiSketchPatternPick>,
    pub overlay: GuiSketchPatternOverlay,
}

const SHADED_BOUNDARY_COLOR: [f32; 4] = [0.22, 0.56, 0.88, 0.18];
const SHADED_BOUNDARY_BORDER: [f32; 4] = [0.22, 0.56, 0.88, 0.72];
const MARKER_COLOR: [f32; 4] = [0.16, 0.84, 0.34, 1.0];
const SUPPRESSED_COLOR: [f32; 4] = [0.68, 0.72, 0.80, 0.85];
const EXCLUDED_COLOR: [f32; 4] = [0.92, 0.22, 0.22, 0.92];
const ANNOTATION_COLOR: [f32; 4] = [0.92, 0.94, 0.98, 0.95];

/// Draw shaded boundaries, occurrence markers, dashed outlines, and spacing annotations.
pub(crate) fn draw_overlay(ui: &Ui, request: &GuiFrameRequest) {
    let overlay = &request.commands.sketch_pattern_ui.overlay;
    if overlay.shaded_boundaries.is_empty()
        && overlay.occurrence_markers.is_empty()
        && overlay.suppressed_outlines.is_empty()
        && overlay.excluded_outlines.is_empty()
        && overlay.spacing_annotations.is_empty()
    {
        return;
    }
    let scale = request.layout_scale();
    let to_logical = |px: [i32; 2]| [px[0] as f32 / scale[0], px[1] as f32 / scale[1]];
    let list = ui.get_background_draw_list();

    for poly in &overlay.shaded_boundaries {
        if poly.len() >= 3 {
            let pts: Vec<[f32; 2]> = poly.iter().copied().map(to_logical).collect();
            let mut center = [0.0f32, 0.0f32];
            for p in &pts {
                center[0] += p[0];
                center[1] += p[1];
            }
            center[0] /= pts.len() as f32;
            center[1] /= pts.len() as f32;
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                list.add_triangle(center, a, b, SHADED_BOUNDARY_COLOR)
                    .filled(true)
                    .build();
                list.add_line(a, b, SHADED_BOUNDARY_BORDER)
                    .thickness(1.5)
                    .build();
            }
        }
    }

    for outline in &overlay.suppressed_outlines {
        draw_dashed_polyline(&list, outline, to_logical, SUPPRESSED_COLOR);
    }
    for outline in &overlay.excluded_outlines {
        draw_dashed_polyline(&list, outline, to_logical, EXCLUDED_COLOR);
    }
    for &marker in &overlay.occurrence_markers {
        let p = to_logical(marker);
        list.add_circle(p, 4.0, MARKER_COLOR).filled(true).build();
    }
    for (pos, text) in &overlay.spacing_annotations {
        let p = to_logical(*pos);
        list.add_text(p, ANNOTATION_COLOR, text);
    }
}

fn draw_dashed_polyline(
    list: &imgui::DrawListMut<'_>,
    points: &[[i32; 2]],
    to_logical: impl Fn([i32; 2]) -> [f32; 2],
    color: [f32; 4],
) {
    for (idx, pair) in points.windows(2).enumerate() {
        if idx % 2 == 0 {
            list.add_line(to_logical(pair[0]), to_logical(pair[1]), color)
                .thickness(1.5)
                .build();
        }
    }
}
