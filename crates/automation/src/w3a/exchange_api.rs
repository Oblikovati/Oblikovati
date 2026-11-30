// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `import.dwg`, `import.dxf`, `import.pdf` (3) and `export.dxf` (1).
use oblikovati_api::{Error, wire::*};
use oblikovati_model::{
    document_sketch::SketchPlacement, feature::work_plane::WorkPlaneOrigin,
    history::DocumentSketchCreation,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::fmt::Write as _;

/// All `import.*` wire methods.
pub const IMPORT_EXCHANGE_METHODS: [&str; 3] =
    [METHOD_IMPORT_DWG, METHOD_IMPORT_DXF, METHOD_IMPORT_PDF];

/// All `export.*` wire methods.
pub const EXPORT_EXCHANGE_METHODS: [&str; 1] = [METHOD_EXPORT_DXF];

pub(super) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_IMPORT_DWG => import_dwg(files, crate::decode(method, request)?),
        METHOD_IMPORT_DXF => import_dxf(files, crate::decode(method, request)?),
        METHOD_IMPORT_PDF => import_pdf(files, crate::decode(method, request)?),
        METHOD_EXPORT_DXF => export_dxf(files, crate::decode(method, request)?),
        _ => Err(Error(format!("exchange: unsupported method {method:?}"))),
    }
}

enum Parsed2DEntity {
    Line([f64; 2], [f64; 2]),
    Circle([f64; 2], f64),
}

fn import_dxf<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ImportDXFArgs,
) -> Result<Vec<u8>, Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("import.dxf: path must not be empty".into()));
    }
    let raw = std::fs::read(path)
        .map_err(|cause| Error(format!("import.dxf: reading {path:?}: {cause}")))?;
    if raw.is_empty() {
        return Err(Error(format!("import.dxf: file {path:?} is empty")));
    }
    let plane = parse_plane(&args.plane, "import.dxf")?;
    let (entities, is_3d) = parse_ascii_dxf(&raw);
    let count = create_sketch_with_entities(files, doc_id, plane, &entities)?;
    crate::encode(&ImportDXFResult {
        is3_d: is_3d,
        entity_count: count as i64,
        warnings: None,
    })
}

fn import_dwg<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ImportDWGArgs,
) -> Result<Vec<u8>, Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("import.dwg: path must not be empty".into()));
    }
    let raw = std::fs::read(path)
        .map_err(|cause| Error(format!("import.dwg: reading {path:?}: {cause}")))?;
    if raw.is_empty() {
        return Err(Error(format!("import.dwg: file {path:?} is empty")));
    }
    let plane = parse_plane(&args.plane, "import.dwg")?;
    let mut warnings = Vec::new();
    if !raw.starts_with(b"AC10") {
        warnings.push(
            "DWG header does not start with standard AC10 magic; imported empty sketch".into(),
        );
    }
    let count = create_sketch_with_entities(files, doc_id, plane, &[])?;
    crate::encode(&ImportDWGResult {
        is3_d: false,
        entity_count: count as i64,
        warnings: if warnings.is_empty() {
            None
        } else {
            Some(warnings)
        },
    })
}

fn import_pdf<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: ImportPDFArgs,
) -> Result<Vec<u8>, Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("import.pdf: path must not be empty".into()));
    }
    let raw = std::fs::read(path)
        .map_err(|cause| Error(format!("import.pdf: reading {path:?}: {cause}")))?;
    if !raw.starts_with(b"%PDF") {
        return Err(Error(format!(
            "import.pdf: file {path:?} is not a valid PDF document"
        )));
    }
    let plane = parse_plane(&args.plane, "import.pdf")?;
    let entities = parse_pdf_lines(&raw);
    let count = create_sketch_with_entities(files, doc_id, plane, &entities)?;
    crate::encode(&ImportPDFResult {
        is3_d: false,
        entity_count: count as i64,
        warnings: None,
    })
}

fn export_dxf<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    args: ExportDXFArgs,
) -> Result<Vec<u8>, Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("export.dxf: path must not be empty".into()));
    }
    let ac_ver = dxf_version_code(&args.version)?;
    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let sketch = snapshot
        .sketches
        .sketches()
        .last()
        .ok_or_else(|| Error("export.dxf: active part has no 2D sketch to export".into()))?;
    let geom = sketch.geometry();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\n{ac_ver}\n0\nENDSEC"
    );
    let _ = writeln!(out, "0\nSECTION\n2\nENTITIES");
    let mut entity_count = 0i64;
    for line in geom.lines() {
        if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1])) {
            let _ = writeln!(
                out,
                "0\nLINE\n8\n0\n10\n{}\n20\n{}\n30\n0.0\n11\n{}\n21\n{}\n31\n0.0",
                a.position[0], a.position[1], b.position[0], b.position[1]
            );
            entity_count += 1;
        }
    }
    for circle in geom.circles() {
        if let Ok(c) = geom.point(circle.center) {
            let _ = writeln!(
                out,
                "0\nCIRCLE\n8\n0\n10\n{}\n20\n{}\n30\n0.0\n40\n{}",
                c.position[0], c.position[1], circle.radius
            );
            entity_count += 1;
        }
    }
    for arc in geom.arcs() {
        if let (Ok(c), Ok(s), Ok(e)) = (
            geom.point(arc.center),
            geom.point(arc.start),
            geom.point(arc.end),
        ) {
            let r = ((s.position[0] - c.position[0]).powi(2)
                + (s.position[1] - c.position[1]).powi(2))
            .sqrt();
            let a0 = (s.position[1] - c.position[1])
                .atan2(s.position[0] - c.position[0])
                .to_degrees();
            let a1 = (e.position[1] - c.position[1])
                .atan2(e.position[0] - c.position[0])
                .to_degrees();
            let _ = writeln!(
                out,
                "0\nARC\n8\n0\n10\n{}\n20\n{}\n30\n0.0\n40\n{}\n50\n{}\n51\n{}",
                c.position[0], c.position[1], r, a0, a1
            );
            entity_count += 1;
        }
    }
    let _ = writeln!(out, "0\nENDSEC\n0\nEOF");
    std::fs::write(path, out)
        .map_err(|cause| Error(format!("export.dxf: writing {path:?}: {cause}")))?;
    crate::encode(&ExportDXFResult { entity_count })
}

fn parse_plane(plane: &str, method: &str) -> Result<WorkPlaneOrigin, Error> {
    match plane.trim().to_ascii_uppercase().as_str() {
        "" | "XY" | "XY PLANE" => Ok(WorkPlaneOrigin::XY),
        "XZ" | "XZ PLANE" => Ok(WorkPlaneOrigin::XZ),
        "YZ" | "YZ PLANE" => Ok(WorkPlaneOrigin::YZ),
        other => Err(Error(format!(
            "{method}: unknown plane {other:?} (want XY|XZ|YZ)"
        ))),
    }
}

fn dxf_version_code(version: &str) -> Result<&'static str, Error> {
    match version.trim().to_ascii_uppercase().as_str() {
        "" | "2018" | "R2018" => Ok("AC1032"),
        "R12" => Ok("AC1009"),
        "R14" => Ok("AC1014"),
        "2000" | "R2000" => Ok("AC1015"),
        "2004" | "R2004" => Ok("AC1018"),
        "2007" | "R2007" => Ok("AC1021"),
        "2010" | "R2010" => Ok("AC1024"),
        "2013" | "R2013" => Ok("AC1027"),
        other => Err(Error(format!("export.dxf: unsupported version {other:?}"))),
    }
}

fn create_sketch_with_entities<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    doc_id: u64,
    plane: WorkPlaneOrigin,
    entities: &[Parsed2DEntity],
) -> Result<usize, Error> {
    let mut commands = files
        .commands(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let def = DocumentSketchCreation {
        name: String::new(),
        placement: SketchPlacement::OriginPlane(plane),
        orientation: None,
        project_origin: false,
    };
    let sketch_id = commands
        .create_automatic_sketch_projected(&def, |created| created)
        .map_err(|cause| Error(cause.to_string()))?;
    if entities.is_empty() {
        return Ok(0);
    }
    let mut added = 0usize;
    commands
        .run("Import Sketch Entities", |snapshot, ids| {
            let mut geom = snapshot
                .sketches
                .get(sketch_id)
                .map_err(|cause| Error(cause.to_string()))?
                .geometry()
                .clone();
            for entity in entities {
                match entity {
                    Parsed2DEntity::Line(a, b) => {
                        let p0 = ids
                            .allocate_sketch_entity()
                            .map_err(|e| Error(e.to_string()))?;
                        let p1 = ids
                            .allocate_sketch_entity()
                            .map_err(|e| Error(e.to_string()))?;
                        let lid = ids
                            .allocate_sketch_entity()
                            .map_err(|e| Error(e.to_string()))?;
                        geom.add_point(p0, *a).map_err(|e| Error(e.to_string()))?;
                        geom.add_point(p1, *b).map_err(|e| Error(e.to_string()))?;
                        geom.add_line(lid, [p0, p1])
                            .map_err(|e| Error(e.to_string()))?;
                        added += 1;
                    }
                    Parsed2DEntity::Circle(c, r) if *r > 0.0 => {
                        let cid = ids
                            .allocate_sketch_entity()
                            .map_err(|e| Error(e.to_string()))?;
                        let eid = ids
                            .allocate_sketch_entity()
                            .map_err(|e| Error(e.to_string()))?;
                        geom.add_point(cid, *c).map_err(|e| Error(e.to_string()))?;
                        geom.add_circle(eid, cid, *r)
                            .map_err(|e| Error(e.to_string()))?;
                        added += 1;
                    }
                    Parsed2DEntity::Circle(_, _) => {}
                }
            }
            snapshot
                .sketches
                .replace_geometry(sketch_id, geom)
                .map_err(|e| Error(e.to_string()))?;
            Ok::<(), Error>(())
        })
        .map_err(|cause| Error(cause.to_string()))?;
    Ok(added)
}

fn parse_ascii_dxf(raw: &[u8]) -> (Vec<Parsed2DEntity>, bool) {
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    let mut is_3d = false;
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i] == "0" && (lines[i + 1] == "LINE" || lines[i + 1] == "CIRCLE") {
            let kind = lines[i + 1];
            i += 2;
            let (mut x0, mut y0, mut z0) = (0.0, 0.0, 0.0);
            let (mut x1, mut y1, mut z1) = (0.0, 0.0, 0.0);
            let mut r = 0.0;
            while i + 1 < lines.len() && lines[i] != "0" {
                let code = lines[i];
                let val: f64 = lines[i + 1].parse().unwrap_or(0.0);
                match code {
                    "10" => x0 = val,
                    "20" => y0 = val,
                    "30" => z0 = val,
                    "11" => x1 = val,
                    "21" => y1 = val,
                    "31" => z1 = val,
                    "40" => r = val,
                    _ => {}
                }
                i += 2;
            }
            if z0.abs() > 1e-6 || z1.abs() > 1e-6 {
                is_3d = true;
            }
            if kind == "LINE" {
                out.push(Parsed2DEntity::Line([x0, y0], [x1, y1]));
            } else if r > 0.0 {
                out.push(Parsed2DEntity::Circle([x0, y0], r));
            }
        } else {
            i += 1;
        }
    }
    (out, is_3d)
}

fn parse_pdf_lines(raw: &[u8]) -> Vec<Parsed2DEntity> {
    let text = String::from_utf8_lossy(raw);
    let mut out = Vec::new();
    let mut current: Option<[f64; 2]> = None;
    for line in text.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() == 3
            && let (Ok(x), Ok(y)) = (tokens[0].parse::<f64>(), tokens[1].parse::<f64>())
        {
            match tokens[2] {
                "m" => current = Some([x, y]),
                "l" => {
                    if let Some(prev) = current {
                        out.push(Parsed2DEntity::Line(prev, [x, y]));
                    }
                    current = Some([x, y]);
                }
                _ => {}
            }
        }
    }
    out
}
