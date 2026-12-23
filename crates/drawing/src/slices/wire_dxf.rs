// SPDX-License-Identifier: GPL-2.0-only
//! ASCII DXF exporter for the active sheet of a [`DrawingDocument`].

use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingDimensionDefinition, DrawingDocument,
        DrawingMarkupAnnotation, DrawingSheetRecipe, DrawingSheetSketchEntity,
    },
    projection::SheetCurve,
    slices::{
        followed_dimensions::followed_dimensions,
        wire::wire_err,
        wire_view_geom::{ViewArc, ViewGeometry, append_curve, extract_view_geometry},
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use std::fmt::Write as _;

const DEFAULT_TEXT_HEIGHT_MM: f64 = 3.5;

/// Rendered ASCII DXF document text and exact emitted entity count.
pub(super) struct ExportedDxf {
    pub content: String,
    pub entity_count: usize,
}

/// Build an ASCII DXF representation of `doc`'s active sheet.
pub(super) fn build_active_sheet_dxf(
    doc: &DrawingDocument,
    source_part: Option<&EvaluatedPart>,
    version: &str,
) -> Result<ExportedDxf, DomainError> {
    let sheet = &doc.sheets()[doc.active_sheet()];
    let [w, h] = sheet
        .dimensions_mm()
        .map_err(|e| wire_err("exportDXF", e))?;
    let mut writer = DxfWriter::new(acad_version_code(version));
    writer.emit_rect("BORDER", [0.0, 0.0], [w, h]);
    emit_sheet_views(&mut writer, sheet, source_part)?;
    emit_sheet_sketches(&mut writer, sheet);
    emit_sheet_annotations(&mut writer, doc, sheet);
    for now in followed_dimensions(doc, doc.active_sheet(), source_part) {
        emit_dimension(&mut writer, doc, &now.dimension);
    }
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

fn emit_sheet_views(
    w: &mut DxfWriter,
    sheet: &DrawingSheetRecipe,
    source_part: Option<&EvaluatedPart>,
) -> Result<(), DomainError> {
    for view in &sheet.views {
        let geom = extract_view_geometry(&sheet.views, view, source_part)?;
        emit_view_geometry(w, &geom);
        emit_view_geometry(w, &symbol_geometry(&geom));
    }
    Ok(())
}

/// Hatching and outlines are drawn as visible curves.
fn symbol_geometry(geom: &ViewGeometry) -> ViewGeometry {
    let mut symbols = ViewGeometry::default();
    for curve in geom.symbols.iter().cloned() {
        let hidden = false;
        append_curve(SheetCurve { curve, hidden }, &mut symbols);
    }
    symbols
}

fn emit_view_geometry(w: &mut DxfWriter, geom: &ViewGeometry) {
    for seg in &geom.segments {
        let layer = if seg.hidden { "HIDDEN" } else { "VISIBLE" };
        w.emit_line(layer, seg.start, seg.end);
    }
    for arc in &geom.arcs {
        let layer = if arc.hidden { "HIDDEN" } else { "VISIBLE" };
        emit_view_arc(w, layer, *arc);
    }
    for poly in &geom.polylines {
        let layer = if poly.hidden { "HIDDEN" } else { "VISIBLE" };
        w.emit_lwpolyline(layer, &poly.points);
    }
}

fn emit_view_arc(w: &mut DxfWriter, layer: &str, arc: ViewArc) {
    if arc.is_full_circle {
        w.emit_circle(layer, arc.center_mm, arc.radius_mm);
        return;
    }
    let start_deg = arc.start_angle_rad.to_degrees().rem_euclid(360.0);
    let end_deg = (arc.start_angle_rad + arc.sweep_rad)
        .to_degrees()
        .rem_euclid(360.0);
    w.emit_arc(layer, arc.center_mm, arc.radius_mm, start_deg, end_deg);
}

fn emit_sheet_sketches(w: &mut DxfWriter, sheet: &DrawingSheetRecipe) {
    for sketch in &sheet.sketches {
        for entity in &sketch.entities {
            emit_sheet_sketch_entity(w, entity);
        }
    }
}

fn emit_sheet_sketch_entity(w: &mut DxfWriter, entity: &DrawingSheetSketchEntity) {
    use DrawingSheetSketchEntity as E;
    match *entity {
        E::Line { start, end } => w.emit_line("SKETCH", start, end),
        E::Circle { center, radius_mm } => w.emit_circle("SKETCH", center, radius_mm),
        E::Rectangle { corner_a, corner_b } => w.emit_rect("SKETCH", corner_a, corner_b),
        E::HatchRegion {
            x_mm: x,
            y_mm: y,
            width_mm: dw,
            height_mm: dh,
            ..
        } => w.emit_rect("SKETCH", [x, y], [x + dw, y + dh]),
    }
}

fn emit_sheet_annotations(w: &mut DxfWriter, doc: &DrawingDocument, sheet: &DrawingSheetRecipe) {
    for ann in &sheet.annotations {
        emit_annotation(w, doc, ann);
    }
}

fn emit_annotation(w: &mut DxfWriter, doc: &DrawingDocument, ann: &DrawingAnnotationDefinition) {
    use DrawingAnnotationDefinition as A;
    match ann {
        // The dimensions follow the model, thus they come from `followed_dimensions`.
        A::Dimension(_) => {}
        A::OrdinateDimension(ord) => emit_ordinate_dimension(w, doc, ord),
        A::Note {
            x_mm,
            y_mm,
            leader_x_mm,
            leader_y_mm,
            text,
            ..
        } => {
            emit_note(w, [*x_mm, *y_mm], [*leader_x_mm, *leader_y_mm], text);
        }
        A::TextNote(n) => w.emit_text("ANNOTATIONS", n.position_mm, &n.text),
        A::LeaderText(l) => emit_leader_text(w, &l.points_mm, &l.text),
        A::Markup(m) => emit_markup(w, m),
        _ => emit_symbol_annotation(w, ann),
    }
}

fn emit_ordinate_dimension(
    w: &mut DxfWriter,
    doc: &DrawingDocument,
    ord: &crate::model::DrawingOrdinateDimension,
) {
    let style = doc.resolve_dimension_style(ord.style_name.as_deref());
    w.emit_text("DIMENSIONS", ord.text_position_mm, &ord.format(&style));
}

fn emit_leader_text(w: &mut DxfWriter, points: &[[f64; 2]], text: &str) {
    for pair in points.windows(2) {
        w.emit_line("ANNOTATIONS", pair[0], pair[1]);
    }
    if let Some(&pos) = points.last() {
        w.emit_text("ANNOTATIONS", pos, text);
    }
}

fn emit_dimension(w: &mut DxfWriter, doc: &DrawingDocument, dim: &DrawingDimensionDefinition) {
    let style = doc.resolve_dimension_style(dim.style_name.as_deref());
    let kind_str = crate::slices::wire_dimensions_fmt::wire_kind_str(dim);
    let text = dim.format_wire_text(kind_str, &style);
    w.emit_line("DIMENSIONS", dim.anchor_start_mm, dim.anchor_end_mm);
    w.emit_text("DIMENSIONS", dim.text_position_mm, &text);
}

fn emit_note(w: &mut DxfWriter, pos: [f64; 2], leader: [f64; 2], text: &str) {
    if leader != [0.0, 0.0] && leader != pos {
        w.emit_line("ANNOTATIONS", leader, pos);
    }
    w.emit_text("ANNOTATIONS", pos, text);
}

fn emit_markup(w: &mut DxfWriter, m: &DrawingMarkupAnnotation) {
    if m.leader_mm != [0.0, 0.0] && m.leader_mm != m.position_mm {
        w.emit_line("ANNOTATIONS", m.leader_mm, m.position_mm);
    }
    if !m.tag.is_empty() {
        w.emit_text("ANNOTATIONS", m.position_mm, &m.tag);
        return;
    }
    let [cx, cy] = m.position_mm;
    w.emit_line("ANNOTATIONS", [cx - 2.0, cy], [cx + 2.0, cy]);
    w.emit_line("ANNOTATIONS", [cx, cy - 2.0], [cx, cy + 2.0]);
}

fn emit_symbol_annotation(w: &mut DxfWriter, ann: &DrawingAnnotationDefinition) {
    use DrawingAnnotationDefinition as A;
    let (pos, label) = match ann {
        A::DatumFeature {
            x_mm, y_mm, letter, ..
        } => ([*x_mm, *y_mm], letter.as_str()),
        A::SurfaceTexture {
            x_mm,
            y_mm,
            roughness,
            ..
        } => ([*x_mm, *y_mm], roughness.as_str()),
        A::RevisionTag {
            x_mm,
            y_mm,
            revision,
            ..
        } => ([*x_mm, *y_mm], revision.as_str()),
        _ => return,
    };
    w.emit_text("ANNOTATIONS", pos, label);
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

    fn emit_line(&mut self, layer: &str, a: [f64; 2], b: [f64; 2]) {
        let _ = writeln!(
            self.buf,
            "0\nLINE\n8\n{layer}\n10\n{:.6}\n20\n{:.6}\n11\n{:.6}\n21\n{:.6}",
            a[0], a[1], b[0], b[1]
        );
        self.entities += 1;
    }

    fn emit_rect(&mut self, layer: &str, a: [f64; 2], b: [f64; 2]) {
        let p0 = [a[0], a[1]];
        let p1 = [b[0], a[1]];
        let p2 = [b[0], b[1]];
        let p3 = [a[0], b[1]];
        self.emit_line(layer, p0, p1);
        self.emit_line(layer, p1, p2);
        self.emit_line(layer, p2, p3);
        self.emit_line(layer, p3, p0);
    }

    fn emit_circle(&mut self, layer: &str, center: [f64; 2], radius: f64) {
        let _ = writeln!(
            self.buf,
            "0\nCIRCLE\n8\n{layer}\n10\n{:.6}\n20\n{:.6}\n40\n{:.6}",
            center[0], center[1], radius
        );
        self.entities += 1;
    }

    fn emit_arc(
        &mut self,
        layer: &str,
        center: [f64; 2],
        radius: f64,
        start_deg: f64,
        end_deg: f64,
    ) {
        let _ = writeln!(
            self.buf,
            "0\nARC\n8\n{layer}\n10\n{:.6}\n20\n{:.6}\n40\n{:.6}\n50\n{:.6}\n51\n{:.6}",
            center[0], center[1], radius, start_deg, end_deg
        );
        self.entities += 1;
    }

    fn emit_lwpolyline(&mut self, layer: &str, points: &[[f64; 2]]) {
        if points.len() < 2 {
            return;
        }
        let _ = writeln!(
            self.buf,
            "0\nLWPOLYLINE\n8\n{layer}\n90\n{}\n70\n0",
            points.len()
        );
        for p in points {
            let _ = writeln!(self.buf, "10\n{:.6}\n20\n{:.6}", p[0], p[1]);
        }
        self.entities += 1;
    }

    fn emit_text(&mut self, layer: &str, pos: [f64; 2], text: &str) {
        let clean = text.replace(['\r', '\n'], " ");
        let _ = writeln!(
            self.buf,
            "0\nTEXT\n8\n{layer}\n10\n{:.6}\n20\n{:.6}\n40\n{:.6}\n1\n{clean}",
            pos[0], pos[1], DEFAULT_TEXT_HEIGHT_MM
        );
        self.entities += 1;
    }

    fn finish(mut self) -> ExportedDxf {
        let _ = writeln!(self.buf, "0\nENDSEC\n0\nEOF");
        ExportedDxf {
            content: self.buf,
            entity_count: self.entities,
        }
    }
}
