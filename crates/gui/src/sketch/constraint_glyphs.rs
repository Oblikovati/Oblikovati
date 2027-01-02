// SPDX-License-Identifier: GPL-2.0-only
//! Small marks beside constrained geometry, drawn while a sketch shows its constraints.
use crate::{GuiAccessibleRole, GuiAccessibleWidget, GuiFrameRequest};
use std::collections::BTreeMap;

/// One relation's mark at its window pixel; example: `H` beside a horizontal line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiConstraintGlyph {
    pub sketch: oblikovati_foundation::DocumentSketchId,
    pub constraint: oblikovati_foundation::SketchConstraintId,
    pub related: Vec<oblikovati_foundation::SketchLocalEntityId>,
    pub pixel: [i32; 2],
    pub text: String,
    pub selected: bool,
    /// The cursor is on this mark; the host decides which one of the marks at one place it is.
    pub hovered: bool,
}
/// Where the frame shows one dimension label or relation mark of the open sketch, in framebuffer
/// pixels; the host uses it to select and to drag the mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiSketchMark {
    pub sketch: u64,
    pub constraint: u64,
    pub bounds: [f32; 4],
    /// The user can drag the label of a dimension.
    pub dimension: bool,
}
const PADDING: f32 = 2.;
/// Beside the point it describes, so the mark never hides the geometry it marks.
const OFFSET: f32 = 8.;
/// Between two marks at one place.
const GAP: f32 = 2.;
/// Draw behind every panel, as dimension annotations are, and append where the marks are.
pub(crate) fn draw_constraint_glyphs(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    marks: &mut Vec<GuiSketchMark>,
) {
    let scale = request.layout_scale();
    // Relations of one corner have one place. Side by side, the user sees and clicks each of them.
    let mut next_free = BTreeMap::new();
    for glyph in &request.commands.constraint_glyphs {
        let beside = next_free.entry(glyph.pixel).or_insert(0.);
        let bounds = draw_glyph(ui, glyph, scale, *beside);
        *beside += bounds[2] - bounds[0] + GAP;
        marks.push(GuiSketchMark {
            sketch: glyph.sketch.0,
            constraint: glyph.constraint.0,
            bounds: framebuffer_bounds(bounds, scale),
            dimension: false,
        });
    }
}

/// Tell screen readers the name and the state of each mark. The marks come after all panels,
/// because the host publishes only a limited number of widgets.
pub(crate) fn describe_glyphs(
    request: &GuiFrameRequest,
    marks: &[GuiSketchMark],
    widgets: &mut Vec<GuiAccessibleWidget>,
) {
    let marks = marks.iter().filter(|mark| !mark.dimension);
    let glyphs = request.commands.constraint_glyphs.iter().zip(marks);
    widgets.extend(glyphs.map(|(glyph, mark)| GuiAccessibleWidget {
        role: GuiAccessibleRole::Button,
        label: format!("{} constraint", relation_name(&glyph.text)),
        bounds: mark.bounds,
        enabled: true,
        focused: false,
        checked: Some(glyph.selected),
        value: None,
    }));
}

const RELATION_NAMES: &[(&str, &str)] = &[
    ("C", "Coincident"),
    ("Mid", "Midpoint"),
    ("Fix", "Fix"),
    ("H", "Horizontal"),
    ("V", "Vertical"),
    ("Col", "Collinear"),
    ("Perp", "Perpendicular"),
    ("//", "Parallel"),
    ("=", "Equal"),
    ("Con", "Concentric"),
    ("T", "Tangent"),
    ("G2", "Smooth"),
    ("Sym", "Symmetric"),
    ("Proj", "Projected"),
    ("Face", "On Face"),
    ("X", "Parallel to X Axis"),
    ("Y", "Parallel to Y Axis"),
    ("Z", "Parallel to Z Axis"),
    ("XY", "Parallel to XY Plane"),
    ("YZ", "Parallel to YZ Plane"),
    ("XZ", "Parallel to XZ Plane"),
];

/// A mark without a known name keeps its text.
fn relation_name(text: &str) -> &str {
    RELATION_NAMES
        .iter()
        .find_map(|&(code, name)| (code == text).then_some(name))
        .unwrap_or(text)
}

/// Window coordinates in framebuffer pixels, as the widgets of the frame have them.
pub(crate) fn framebuffer_bounds(bounds: [f32; 4], scale: [f32; 2]) -> [f32; 4] {
    std::array::from_fn(|side| bounds[side] * scale[side % 2])
}

fn glyph_colors(ui: &imgui::Ui, selected: bool) -> ([f32; 4], [f32; 4]) {
    if selected {
        ([0.85, 0.16, 0.16, 1.0], [1.0, 1.0, 1.0, 1.0])
    } else {
        (
            ui.style_color(imgui::StyleColor::PopupBg),
            ui.style_color(imgui::StyleColor::Text),
        )
    }
}

/// The lower and the upper corner of the box around `text` at `at`.
fn glyph_box(ui: &imgui::Ui, text: &str, at: [f32; 2]) -> [[f32; 2]; 2] {
    let size = ui.calc_text_size(text);
    let high = [0, 1].map(|axis| at[axis] + size[axis] + PADDING);
    [at.map(|side| side - PADDING), high]
}

/// Draw the mark `beside` window units to the right of its usual place, and give its bounds.
fn draw_glyph(
    ui: &imgui::Ui,
    glyph: &GuiConstraintGlyph,
    scale: [f32; 2],
    beside: f32,
) -> [f32; 4] {
    let corner = [0, 1].map(|axis| glyph.pixel[axis] as f32 / scale[axis] + OFFSET);
    let at = [corner[0] + beside, corner[1]];
    let list = ui.get_background_draw_list();
    let (background, text_color) = glyph_colors(ui, glyph.selected);
    let [box_min, box_max] = glyph_box(ui, &glyph.text, at);
    list.add_rect(box_min, box_max, background)
        .filled(true)
        .build();
    if glyph.hovered {
        list.add_rect(box_min, box_max, text_color).build();
    }
    list.add_text(at, text_color, &glyph.text);
    [box_min[0], box_min[1], box_max[0], box_max[1]]
}
