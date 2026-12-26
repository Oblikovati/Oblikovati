// SPDX-License-Identifier: GPL-2.0-only
//! ASCII DXF exporter for the active sheet of a [`DrawingDocument`].

use crate::{
    model::{DrawingDocument, DrawingSheetRecipe},
    slices::{
        DrawingSheetModel,
        followed_dimensions::followed_dimensions,
        followed_ordinates::shown_ordinates,
        sheet_drawing::{
            SheetPen, draw_annotations, draw_callouts, draw_dimension, draw_frame, draw_ordinates,
            draw_parts_lists, draw_sheet_sketches, draw_view, rectangle,
        },
        wire::wire_err,
        wire_view_geom::{ViewArc, view_geometry},
    },
};
use oblikovati_foundation::{DomainError, SheetInk, SheetText};
use std::{collections::BTreeMap, fmt::Write as _};

/// Rendered ASCII DXF document text and exact emitted entity count.
pub(super) struct ExportedDxf {
    pub content: String,
    pub entity_count: usize,
}

/// Draw each view and return the corners of its picture by the name of the view.
fn draw_views(
    writer: &mut DxfWriter,
    sheet: &DrawingSheetRecipe,
    model: &DrawingSheetModel<'_>,
) -> BTreeMap<String, [[f64; 2]; 2]> {
    let mut bounds = BTreeMap::new();
    for (index, view) in sheet.views.iter().enumerate() {
        let shown = super::sheet_drawing::shown_curves(model.projected.get(index));
        let corners = draw_view(writer, view, &view_geometry(view, shown));
        bounds.extend(corners.map(|corners| (view.name.clone(), corners)));
    }
    bounds
}

/// Draw the edge of the paper and the border with the title block.
fn draw_paper(
    writer: &mut DxfWriter,
    doc: &DrawingDocument,
    index: usize,
) -> Result<(), DomainError> {
    let size = doc.sheets()[index].dimensions_mm();
    let size = size.map_err(|e| wire_err("exportDXF", e))?;
    rectangle(writer, SheetInk::Border, [0.0, 0.0], size);
    draw_frame(writer, doc, index, size);
    Ok(())
}

fn draw_dimensions(
    writer: &mut DxfWriter,
    doc: &DrawingDocument,
    index: usize,
    model: &DrawingSheetModel<'_>,
) {
    for now in followed_dimensions(doc, index, &model.models) {
        draw_dimension(writer, doc, &now.dimension, SheetInk::Dimension);
    }
}

/// Build an ASCII DXF representation of `doc`'s active sheet.
pub(super) fn build_active_sheet_dxf(
    doc: &DrawingDocument,
    model: &DrawingSheetModel<'_>,
    version: &str,
) -> Result<ExportedDxf, DomainError> {
    let index = doc.active_sheet();
    let (doc, lost) = shown_ordinates(doc, index, &model.models);
    let doc = &*doc;
    let sheet = &doc.sheets()[index];
    let mut writer = DxfWriter::new(acad_version_code(version));
    draw_paper(&mut writer, doc, index)?;
    let bounds = draw_views(&mut writer, sheet, model);
    draw_callouts(&mut writer, &sheet.views, &bounds);
    draw_sheet_sketches(&mut writer, sheet);
    draw_annotations(&mut writer, doc, index, &bounds);
    draw_parts_lists(&mut writer, sheet, model);
    draw_dimensions(&mut writer, doc, index, model);
    draw_ordinates(&mut writer, doc, index, &lost);
    Ok(writer.finish())
}

fn acad_version_code(version: &str) -> &'static str {
    match version.trim().to_ascii_uppercase().as_str() {
        "R12" | "AC1009" => "AC1009",
        "R2010" | "AC1024" => "AC1024",
        "R2018" | "AC1032" => "AC1032",
        _ => "AC1015",
    }
}

fn layer(ink: SheetInk) -> &'static str {
    match ink {
        SheetInk::Border => "BORDER",
        SheetInk::Hidden => "HIDDEN",
        SheetInk::Visible | SheetInk::Symbol => "VISIBLE",
        SheetInk::Sketch => "SKETCH",
        SheetInk::Annotation => "ANNOTATIONS",
        SheetInk::Overlay => "OVERLAY",
        SheetInk::Dimension | SheetInk::Lost | SheetInk::Selected => "DIMENSIONS",
    }
}

struct DxfWriter {
    buf: String,
    entities: usize,
}

impl DxfWriter {
    fn new(acad_ver: &str) -> Self {
        let mut buf = String::with_capacity(4096);
        let _ = writeln!(
            buf,
            "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\n{acad_ver}\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES"
        );
        Self { buf, entities: 0 }
    }

    fn finish(mut self) -> ExportedDxf {
        let _ = writeln!(self.buf, "0\nENDSEC\n0\nEOF");
        ExportedDxf {
            content: self.buf,
            entity_count: self.entities,
        }
    }
}

impl SheetPen for DxfWriter {
    fn line(&mut self, ink: SheetInk, a: [f64; 2], b: [f64; 2]) {
        let _ = writeln!(
            self.buf,
            "0\nLINE\n8\n{}\n10\n{:.6}\n20\n{:.6}\n11\n{:.6}\n21\n{:.6}",
            layer(ink),
            a[0],
            a[1],
            b[0],
            b[1]
        );
        self.entities += 1;
    }

    fn arc(&mut self, ink: SheetInk, arc: ViewArc) {
        let kind = if arc.is_full_circle { "CIRCLE" } else { "ARC" };
        let [x, y] = arc.center_mm;
        let _ = writeln!(
            self.buf,
            "0\n{kind}\n8\n{}\n10\n{x:.6}\n20\n{y:.6}\n40\n{:.6}",
            layer(ink),
            arc.radius_mm
        );
        if !arc.is_full_circle {
            let angles = [arc.start_angle_rad, arc.start_angle_rad + arc.sweep_rad];
            let [start, end] = angles.map(|angle| angle.to_degrees().rem_euclid(360.0));
            let _ = writeln!(self.buf, "50\n{start:.6}\n51\n{end:.6}");
        }
        self.entities += 1;
    }

    fn polyline(&mut self, ink: SheetInk, points: &[[f64; 2]]) {
        if points.len() < 2 {
            return;
        }
        let _ = writeln!(
            self.buf,
            "0\nLWPOLYLINE\n8\n{}\n90\n{}\n70\n0",
            layer(ink),
            points.len()
        );
        for [x, y] in points {
            let _ = writeln!(self.buf, "10\n{x:.6}\n20\n{y:.6}");
        }
        self.entities += 1;
    }

    fn text(&mut self, text: SheetText) {
        let clean = text.text.replace(['\r', '\n'], " ");
        let [x, y] = text.position_mm;
        let _ = writeln!(
            self.buf,
            "0\nTEXT\n8\n{}\n10\n{x:.6}\n20\n{y:.6}\n40\n{:.6}\n1\n{clean}",
            layer(text.ink),
            text.height_mm
        );
        // Code 50 is the counterclockwise turn of the text.
        if text.clockwise_deg != 0.0 {
            let _ = writeln!(self.buf, "50\n{:.6}", -text.clockwise_deg);
        }
        // Codes 72 and 73 put the middle of the text at the second point.
        if text.centred {
            let _ = writeln!(self.buf, "72\n1\n11\n{x:.6}\n21\n{y:.6}\n73\n2");
        }
        self.entities += 1;
    }
}
