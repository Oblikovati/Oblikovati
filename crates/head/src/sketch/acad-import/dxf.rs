// SPDX-License-Identifier: GPL-2.0-only
//! ASCII DXF reader for 2D Sketch Insert -> ACAD.
use oblikovati_gui::GuiAcadImportUnit;

/// Supported 2D geometric primitives extracted from an ASCII DXF file (in file units).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DxfEntity2D {
    Line([f64; 2], [f64; 2]),
    Circle([f64; 2], f64),
    Arc {
        center: [f64; 2],
        radius: f64,
        start_deg: f64,
        end_deg: f64,
    },
    Point([f64; 2]),
}

/// Parsed DXF header metadata and 2D entity list.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ParsedDxf {
    pub detected_unit: GuiAcadImportUnit,
    pub entities: Vec<DxfEntity2D>,
}

/// Parse `$INSUNITS` and 2D entities from ASCII DXF bytes.
pub(crate) fn parse_ascii_dxf(raw: &[u8]) -> Result<ParsedDxf, String> {
    if raw.is_empty() {
        return Err("drawing file is empty".into());
    }
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let detected_unit = parse_insunits(&lines);
    let entities = parse_entities(&lines);
    Ok(ParsedDxf {
        detected_unit,
        entities,
    })
}

/// Read `$INSUNITS` from a DXF file without needing full entity conversion.
pub(crate) fn detect_dxf_unit(raw: &[u8]) -> GuiAcadImportUnit {
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    parse_insunits(&lines)
}

fn parse_insunits(lines: &[&str]) -> GuiAcadImportUnit {
    let mut i = 0;
    while i + 3 < lines.len() {
        if lines[i] == "9" && lines[i + 1] == "$INSUNITS" {
            let mut j = i + 2;
            while j + 1 < lines.len() && lines[j] != "9" && lines[j] != "0" {
                if lines[j] == "70"
                    && let Ok(code) = lines[j + 1].parse::<i32>()
                {
                    return GuiAcadImportUnit::from_dxf_insunits(code);
                }
                j += 2;
            }
        }
        i += 1;
    }
    GuiAcadImportUnit::Millimeters
}

fn parse_entities(lines: &[&str]) -> Vec<DxfEntity2D> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i] != "0" {
            i += 1;
            continue;
        }
        match lines[i + 1] {
            "LINE" => {
                i += 2;
                let (mut x0, mut y0, mut x1, mut y1) = (0.0, 0.0, 0.0, 0.0);
                while i + 1 < lines.len() && lines[i] != "0" {
                    let val: f64 = lines[i + 1].parse().unwrap_or(0.0);
                    match lines[i] {
                        "10" => x0 = val,
                        "20" => y0 = val,
                        "11" => x1 = val,
                        "21" => y1 = val,
                        _ => {}
                    }
                    i += 2;
                }
                if (x1 - x0).hypot(y1 - y0) > 1e-9 {
                    out.push(DxfEntity2D::Line([x0, y0], [x1, y1]));
                }
            }
            "CIRCLE" => {
                i += 2;
                let (mut cx, mut cy, mut r) = (0.0, 0.0, 0.0);
                while i + 1 < lines.len() && lines[i] != "0" {
                    let val: f64 = lines[i + 1].parse().unwrap_or(0.0);
                    match lines[i] {
                        "10" => cx = val,
                        "20" => cy = val,
                        "40" => r = val,
                        _ => {}
                    }
                    i += 2;
                }
                if r > 1e-9 {
                    out.push(DxfEntity2D::Circle([cx, cy], r));
                }
            }
            "ARC" => {
                i += 2;
                let (mut cx, mut cy, mut r, mut start_deg, mut end_deg) =
                    (0.0, 0.0, 0.0, 0.0, 360.0);
                while i + 1 < lines.len() && lines[i] != "0" {
                    let val: f64 = lines[i + 1].parse().unwrap_or(0.0);
                    match lines[i] {
                        "10" => cx = val,
                        "20" => cy = val,
                        "40" => r = val,
                        "50" => start_deg = val,
                        "51" => end_deg = val,
                        _ => {}
                    }
                    i += 2;
                }
                if r > 1e-9 {
                    out.push(DxfEntity2D::Arc {
                        center: [cx, cy],
                        radius: r,
                        start_deg,
                        end_deg,
                    });
                }
            }
            "LWPOLYLINE" => {
                i += 2;
                let mut vertices: Vec<[f64; 2]> = Vec::new();
                let mut pending_x: Option<f64> = None;
                let mut closed = false;
                while i + 1 < lines.len() && lines[i] != "0" {
                    match lines[i] {
                        "70" => {
                            if let Ok(flags) = lines[i + 1].parse::<i32>() {
                                closed = (flags & 1) != 0;
                            }
                        }
                        "10" => {
                            if let Ok(x) = lines[i + 1].parse::<f64>() {
                                pending_x = Some(x);
                            }
                        }
                        "20" => {
                            if let (Some(x), Ok(y)) =
                                (pending_x.take(), lines[i + 1].parse::<f64>())
                            {
                                vertices.push([x, y]);
                            }
                        }
                        _ => {}
                    }
                    i += 2;
                }
                for pair in vertices.windows(2) {
                    if (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]) > 1e-9 {
                        out.push(DxfEntity2D::Line(pair[0], pair[1]));
                    }
                }
                if closed && vertices.len() >= 3 {
                    let first = vertices[0];
                    if let Some(&last) = vertices.last()
                        && (first[0] - last[0]).hypot(first[1] - last[1]) > 1e-9
                    {
                        out.push(DxfEntity2D::Line(last, first));
                    }
                }
            }
            "POINT" => {
                i += 2;
                let (mut x, mut y) = (0.0, 0.0);
                while i + 1 < lines.len() && lines[i] != "0" {
                    let val: f64 = lines[i + 1].parse().unwrap_or(0.0);
                    match lines[i] {
                        "10" => x = val,
                        "20" => y = val,
                        _ => {}
                    }
                    i += 2;
                }
                out.push(DxfEntity2D::Point([x, y]));
            }
            _ => {
                i += 1;
            }
        }
    }
    out
}
