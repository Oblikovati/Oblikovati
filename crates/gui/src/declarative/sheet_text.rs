// SPDX-License-Identifier: GPL-2.0-only
//! One line of text on a sheet: where its pieces are, and how it looks (#4399, #4434).

use super::drawing_sheet::SheetPlacement;
use super::operation_dialogs::format_text::style_name;
use crate::declarative::accessible_values::record_drawn_value;
use crate::{GuiAccessibleRole as Role, ui_scale::sketch_content_font, widget_abi};
use imgui::Ui;
use oblikovati_foundation::SheetText;

/// A drafting height is the height of a capital letter, and a font has also space for descenders.
const FONT_PER_LETTER: f64 = 1.4;
/// Below this height a text is a smudge that costs time.
const SMALLEST_TEXT_PIXELS: f32 = 2.;

struct Piece<'a> {
    text: &'a str,
    bold: bool,
    italic: bool,
    width: f32,
}

/// The pieces of a line in the window, before its turn.
pub(super) struct TextLayout<'a> {
    text: &'a SheetText,
    pieces: Vec<Piece<'a>>,
    /// The upper left corner before the turn.
    corner: [f32; 2],
    /// The point of the window that stays in its place during the turn.
    pivot: [f32; 2],
    height: f32,
}

impl<'a> TextLayout<'a> {
    pub(super) fn of(ui: &Ui, place: SheetPlacement, text: &'a SheetText) -> Self {
        let height = (text.height_mm * FONT_PER_LETTER * place.pixels_per_mm) as f32;
        let pieces = pieces(ui, text, height);
        let width: f32 = pieces.iter().map(|piece| piece.width).sum();
        let pivot = place.to_window(text.position_mm);
        let [x, y] = pivot;
        let corner = if text.centred {
            [x - 0.5 * width, y - 0.5 * height]
        } else {
            [x - text.shift as f32 * width, y - height]
        };
        Self {
            text,
            pieces,
            corner,
            pivot,
            height,
        }
    }

    pub(super) fn draw(&self, ui: &Ui, ink: [f32; 4]) {
        if self.height < SMALLEST_TEXT_PIXELS {
            return;
        }
        let turn = self.text.clockwise_deg as f32;
        widget_abi::turned(ui, self.pivot, turn, || self.draw_pieces(ui, ink));
        let bounds = self.bounds();
        let style = self.pieces.iter().find(|piece| piece.bold || piece.italic);
        let style = style.map_or("regular", |piece| style_name(piece.bold, piece.italic));
        record_drawn_value(Role::StaticText, &self.text.text, style, bounds);
    }

    fn draw_pieces(&self, ui: &Ui, ink: [f32; 4]) {
        let mut x = self.corner[0];
        for piece in &self.pieces {
            let _face = face(ui, self.text, (piece.bold, piece.italic));
            widget_abi::sized_text(ui, [x, self.corner[1]], self.height, ink, piece.text);
            x += piece.width;
        }
    }

    /// The upper left and the lower right corner of the turned line.
    pub(super) fn bounds(&self) -> [[f32; 2]; 2] {
        let corners = self.turned_corners();
        let side = |k: usize, pick: fn(f32, f32) -> f32| {
            corners.iter().map(|c| c[k]).fold(corners[0][k], pick)
        };
        [
            [side(0, f32::min), side(1, f32::min)],
            [side(0, f32::max), side(1, f32::max)],
        ]
    }

    fn turned_corners(&self) -> [[f32; 2]; 4] {
        let width: f32 = self.pieces.iter().map(|piece| piece.width).sum();
        let (sin, cos) = (self.text.clockwise_deg as f32).to_radians().sin_cos();
        let from = [0, 1].map(|k| self.corner[k] - self.pivot[k]);
        [
            [0., 0.],
            [width, 0.],
            [0., self.height],
            [width, self.height],
        ]
        .map(|[right, down]| {
            let [x, y] = [from[0] + right, from[1] + down];
            [
                self.pivot[0] + x * cos - y * sin,
                self.pivot[1] + x * sin + y * cos,
            ]
        })
    }

    pub(super) fn contains(&self, [x, y]: [f32; 2]) -> bool {
        let [min, max] = self.bounds();
        (min[0]..=max[0]).contains(&x) && (min[1]..=max[1]).contains(&y)
    }
}

/// The text of a note has a face with bold and italic letters, and each other text has the face of
/// the window.
fn face<'ui>(
    ui: &'ui Ui,
    text: &SheetText,
    (bold, italic): (bool, bool),
) -> Option<imgui::FontStackToken<'ui>> {
    if text.item.is_empty() && text.styles.is_empty() {
        return None;
    }
    sketch_content_font(ui, bold, italic).map(|font| ui.push_font(font))
}

fn pieces<'a>(ui: &Ui, text: &'a SheetText, height: f32) -> Vec<Piece<'a>> {
    let whole = [(text.text.len(), false, false)];
    let styles = if text.styles.is_empty() {
        &whole[..]
    } else {
        &text.styles
    };
    let mut start = 0;
    styles
        .iter()
        .copied()
        .map(|(length, bold, italic)| {
            let piece = text.text.get(start..start + length).unwrap_or_default();
            start += length;
            measure_piece(ui, text, piece, height, (bold, italic))
        })
        .collect()
}

fn measure_piece<'a>(
    ui: &Ui,
    text: &SheetText,
    piece: &'a str,
    height: f32,
    (bold, italic): (bool, bool),
) -> Piece<'a> {
    let _face = face(ui, text, (bold, italic));
    let width = ui.calc_text_size(piece)[0] * (height / ui.current_font_size());
    Piece {
        text: piece,
        bold,
        italic,
        width,
    }
}
