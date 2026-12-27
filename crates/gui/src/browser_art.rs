// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::icons::{GuiRibbonIcons, IconGlyph, IconSize};
use imgui::{StyleColor, TextureId, Ui};

pub(crate) fn tree_label_anchor(ui: &Ui) -> [f32; 2] {
    let [left, top] = ui.item_rect_min();
    [
        left + ui.current_font_size() + 2. * ui.clone_style().frame_padding[0],
        top,
    ]
}

pub(crate) fn prefix(ui: &Ui, view: &BrowserView, glyph: IconGlyph, corner: [f32; 2]) {
    if let Some(icons) = &view.icons {
        row_icon(ui, icons, glyph, corner);
    }
}

/// The picture before the name of a row; `corner` comes from `tree_label_anchor`.
pub(crate) fn row_icon(ui: &Ui, icons: &GuiRibbonIcons, glyph: IconGlyph, [x, y]: [f32; 2]) {
    let y = y + (ui.text_line_height() - 16.) * 0.5;
    let image = TextureId::new(icons.key(glyph, IconSize::Small).raw());
    ui.get_window_draw_list()
        .add_image(image, [x, y], [x + 16., y + 16.])
        .build();
}

pub(super) fn rollback_marker(ui: &Ui, text: &str) {
    let [left, top] = ui.cursor_screen_pos();
    let width = ui.content_region_avail()[0];
    let color = crate::theme::strong_border(ui);
    let draw = ui.get_window_draw_list();
    let mut x = left;
    while x < left + width {
        draw.add_line([x, top + 2.], [(x + 4.).min(left + width), top + 2.], color)
            .build();
        x += 7.;
    }
    ui.dummy([0., 4.]);
    ui.plain_text(text);
}

pub(crate) fn strike_feature_name(ui: &Ui, name: &str, start: f32) {
    let top = ui.item_rect_min()[1];
    let bottom = ui.item_rect_max()[1];
    let end = start + ui.calc_text_size(name)[0];
    let height = (top + bottom) * 0.5;
    ui.get_window_draw_list()
        .add_line(
            [start, height],
            [end, height],
            ui.style_color(StyleColor::TextDisabled),
        )
        .thickness((ui.current_font_size() / 13.).max(1.))
        .build();
}

const FEATURE_GLYPHS: &[(&str, IconGlyph)] = &[
    ("Extrusion", IconGlyph::Extrude),
    ("Sweep", IconGlyph::Sweep),
    ("Loft", IconGlyph::Loft),
    ("Revolution", IconGlyph::Revolve),
    ("Revolve", IconGlyph::Revolve),
    ("Coil", IconGlyph::Coil),
    ("Emboss", IconGlyph::Emboss),
    ("Rib", IconGlyph::Rib),
    ("Decal", IconGlyph::Decal),
    ("Imported Model", IconGlyph::Import),
    ("Imported Reference", IconGlyph::Import),
    ("Unwrap", IconGlyph::Unwrap),
    ("Derived Part", IconGlyph::Derive),
    ("Hole", IconGlyph::Hole),
    ("Fillet", IconGlyph::Fillet),
    ("Chamfer", IconGlyph::Chamfer),
    ("Shell", IconGlyph::Shell),
    ("Split", IconGlyph::Split),
    ("Trim", IconGlyph::TrimSurface),
    ("Surface Trim", IconGlyph::TrimSurface),
    ("Sculpt", IconGlyph::Sculpt),
    ("Finish", IconGlyph::Finish),
    ("iMate", IconGlyph::IMate),
    ("Extend Surface", IconGlyph::ExtendSurface),
    ("Boundary Patch", IconGlyph::BoundaryPatch),
    ("Circular Pattern", IconGlyph::CircularPattern),
    ("Mirror", IconGlyph::Mirror),
    ("Fit Mesh Face", IconGlyph::FitMeshFace),
    ("Freeform", IconGlyph::FreeformBox),
    ("Simplify", IconGlyph::Simplify),
    ("Rectangular Pattern", IconGlyph::RectangularPattern),
    ("Sketch Driven Pattern", IconGlyph::SketchDrivenPattern),
    ("Copy Object", IconGlyph::CopyObject),
    ("Composite", IconGlyph::CopyObject),
    ("Bend Part", IconGlyph::BendPart),
    ("Repair Bodies", IconGlyph::RepairBodies),
    ("Delete Face", IconGlyph::DeleteFace),
    ("Replace Face", IconGlyph::ReplaceFace),
    ("Move Body", IconGlyph::MoveBodies),
    ("Direct Edit", IconGlyph::DirectEdit),
    ("Work Plane", IconGlyph::WorkPlane),
    ("Work Axis", IconGlyph::WorkAxis),
    ("Work Point", IconGlyph::WorkPoint),
    ("Delete Body", IconGlyph::Delete),
    ("Work Feature", IconGlyph::WorkCoordinateSystem),
    ("User Coordinate System", IconGlyph::WorkCoordinateSystem),
];

pub(crate) fn feature_glyph(kind: &str) -> Option<IconGlyph> {
    FEATURE_GLYPHS
        .iter()
        .find_map(|&(name, glyph)| (name == kind).then_some(glyph))
}

pub(crate) const ORIGIN_ROWS: [&str; 7] = [
    oblikovati_command_core::OriginItem::ALL[0].label(),
    oblikovati_command_core::OriginItem::ALL[1].label(),
    oblikovati_command_core::OriginItem::ALL[2].label(),
    oblikovati_command_core::OriginItem::ALL[3].label(),
    oblikovati_command_core::OriginItem::ALL[4].label(),
    oblikovati_command_core::OriginItem::ALL[5].label(),
    oblikovati_command_core::OriginItem::ALL[6].label(),
];
