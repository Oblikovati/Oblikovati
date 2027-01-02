// SPDX-License-Identifier: GPL-2.0-only
//! Extended markup annotation wire handlers (`addCoG`, `addCenterMarks`, `addBalloon`,
//! `addHoleTable`, `addHoleNotes`, `addChamferNote`, `addBendNote`) for `#4301` Wave 1 parity.

use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingBaseViewDefinition, DrawingDocument,
        DrawingMarkupAnnotation, DrawingMarkupKind,
    },
    models::DrawingModels,
    slices::{
        wire::{decode_json, encode_json, find_view, wire_err},
        wire_dimensions_fmt::safe_scale,
        wire_sheets::{annotation_reply, to_annotation_info},
        wire_view_geom::{
            ViewArc, ViewGeometry, ViewSegment, all_straight_segments, extract_view_geometry,
            resolve_key_index, unique_arcs, view_centroid_mm,
        },
    },
    tolerances::{MODEL_EPS, NORM_EPS},
};
use oblikovati_api::wire::{
    AddBalloonArgs, AddBendNoteArgs, AddCenterMarksArgs, AddChamferNoteArgs, AddCoGMarkerArgs,
    AddHoleNotesArgs, AddHoleTableArgs, CenterMarksResult, METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
    METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE, METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
    METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
    METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES, METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
};
use oblikovati_foundation::DomainError;

/// Dispatch extended markup `drawingAnnotations.*` wire mutations.
pub(super) fn try_dispatch_markup_annotations(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G => handle_add_cog(doc, models, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS => handle_add_center_marks(doc, models, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON => handle_add_balloon(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE => handle_add_hole_table(doc, models, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES => handle_add_hole_notes(doc, models, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE => handle_add_chamfer_note(doc, models, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE => handle_add_bend_note(doc, models, json),
        _ => return None,
    })
}

fn handle_add_cog(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddCoGMarkerArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CO_G, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let geom = extract_view_geometry(&doc.sheets()[doc.active_sheet()].views, &view, models)?;
    let pos = view_centroid_mm(&geom, [view.center_x_mm, view.center_y_mm]);
    let name = next_markup_name(doc, &args.name, "COG");
    let markup = placed_markup(
        (name, DrawingMarkupKind::CoG),
        &view.name,
        pos,
        String::new(),
        4,
    );
    store_markup(doc, "addCoG", markup)
}

fn handle_add_center_marks(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddCenterMarksArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view_name)?.clone();
    let holes = unique_arcs(&extract_view_geometry(
        &doc.sheets()[doc.active_sheet()].views,
        &view,
        models,
    )?);
    let mut created = Vec::with_capacity(holes.len());
    for hole in holes {
        created.push(store_center_mark(doc, &view.name, hole.center_mm)?);
    }
    encode_json(&CenterMarksResult {
        annotations: Some(created),
    })
}

fn store_center_mark(
    doc: &mut DrawingDocument,
    view_name: &str,
    pos: [f64; 2],
) -> Result<oblikovati_api::wire::DrawingAnnotationInfo, DomainError> {
    let name = next_markup_name(doc, "", "CM");
    let markup = placed_markup(
        (name, DrawingMarkupKind::CenterMark),
        view_name,
        pos,
        String::new(),
        2,
    );
    let def = DrawingAnnotationDefinition::Markup(Box::new(markup));
    doc.add_annotation_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addCenterMarks", e))?;
    Ok(to_annotation_info(&def, 0))
}

fn handle_add_balloon(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddBalloonArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON, json)?;
    if args.item <= 0 {
        return Err(wire_err(
            "addBalloon",
            format!("positive item number, got {}", args.item),
        ));
    }
    let markup = build_balloon_markup(doc, &args);
    store_markup(doc, "addBalloon", markup)
}

fn build_balloon_markup(doc: &DrawingDocument, args: &AddBalloonArgs) -> DrawingMarkupAnnotation {
    let has_leader = args.leader_xmm != 0.0 || args.leader_ymm != 0.0;
    DrawingMarkupAnnotation {
        name: next_markup_name(doc, &args.name, "BALLOON"),
        kind: DrawingMarkupKind::Balloon,
        view_name: String::new(),
        position_mm: [args.xmm, args.ymm],
        leader_mm: [args.leader_xmm, args.leader_ymm],
        tag: args.item.to_string(),
        item: args.item,
        curve_count: if has_leader { 17 } else { 16 },
        row_count: 0,
        thread_count: 0,
    }
}

fn view_geometry(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    view_name: &str,
) -> Result<(DrawingBaseViewDefinition, ViewGeometry), DomainError> {
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, view_name)?.clone();
    let geom = extract_view_geometry(&doc.sheets()[sheet].views, &view, models)?;
    Ok((view, geom))
}

fn handle_add_hole_table(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddHoleTableArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE, json)?;
    let (view, geom) = view_geometry(doc, models, &args.view_name)?;
    let holes = unique_arcs(&geom);
    let tag = format_hole_table_summary(&view, &holes);
    let name = next_markup_name(doc, &args.name, "HT");
    let key = (name, DrawingMarkupKind::HoleTable);
    let mut m = placed_markup(key, &view.name, [args.xmm, args.ymm], tag, 6 + holes.len());
    m.row_count = holes.len();
    store_markup(doc, "addHoleTable", m)
}

fn format_hole_table_summary(view: &DrawingBaseViewDefinition, holes: &[ViewArc]) -> String {
    let scale = safe_scale(view.scale);
    holes
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let dx = (h.center_mm[0] - view.center_x_mm) / scale;
            let dy = (h.center_mm[1] - view.center_y_mm) / scale;
            let diam = 2.0 * h.radius_mm / scale;
            format!("A{}: X={dx:.2} Y={dy:.2} Ø{diam:.2}", i + 1)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn handle_add_hole_notes(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddHoleNotesArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES, json)?;
    require_hole_note_quantity(&args.quantity)?;
    let sheet = doc.active_sheet();
    let view = find_view(doc, sheet, &args.view_name)?.clone();
    let (first, count) = first_hole_arc(&doc.sheets()[sheet].views, &view, models)?;
    let diam = 2.0 * first.radius_mm / safe_scale(view.scale);
    let tag = format_hole_note_tag(&args.format, &args.quantity, diam, count);
    let key = (
        next_markup_name(doc, &args.name, "HN"),
        DrawingMarkupKind::HoleNotes,
    );
    let mut m = placed_markup(key, &view.name, first.center_mm, tag, 2);
    m.row_count = count;
    store_markup(doc, "addHoleNotes", m)
}

fn first_hole_arc(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    models: &DrawingModels<'_>,
) -> Result<(ViewArc, usize), DomainError> {
    let holes = unique_arcs(&extract_view_geometry(views, view, models)?);
    let first = holes.first().copied().ok_or_else(|| {
        wire_err(
            "addHoleNotes",
            format!(
                "view {:?} with at least one circular hole curve, found 0",
                view.name
            ),
        )
    })?;
    Ok((first, holes.len()))
}

fn require_hole_note_quantity(quantity: &str) -> Result<(), DomainError> {
    if matches!(quantity, "" | "perHole" | "combined") {
        return Ok(());
    }
    Err(wire_err(
        "addHoleNotes",
        format!("perHole|combined quantity, got {quantity:?}"),
    ))
}

fn format_hole_note_tag(template: &str, quantity: &str, diam_mm: f64, count: usize) -> String {
    let d_str = format!("{diam_mm:.2}");
    if template.is_empty() {
        return if quantity == "combined" && count > 1 {
            format!("{count}x Ø{d_str}")
        } else {
            format!("Ø{d_str}")
        };
    }
    template
        .replace("{d}", &d_str)
        .replace("{n}", &count.to_string())
        .replace("{thread}", "")
}

fn handle_add_chamfer_note(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddChamferNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, json)?;
    require_chamfer_edges(&args.edge_a, &args.edge_b)?;
    let (view, geom) = view_geometry(doc, models, &args.view_name)?;
    let (pos, tag) = derive_chamfer_callout(&view, &geom, &args.edge_a, &args.edge_b)?;
    let name = next_markup_name(doc, &args.name, "CHAMFER");
    let m = placed_markup(
        (name, DrawingMarkupKind::ChamferNote),
        &view.name,
        pos,
        tag,
        2,
    );
    store_markup(doc, "addChamferNote", m)
}

fn require_chamfer_edges(edge_a: &str, edge_b: &str) -> Result<(), DomainError> {
    if !edge_a.is_empty() && !edge_b.is_empty() {
        return Ok(());
    }
    Err(wire_err(
        "addChamferNote",
        format!("non-empty edge keys (edgeA, edgeB), got edgeA={edge_a:?}, edgeB={edge_b:?}"),
    ))
}

fn derive_chamfer_callout(
    view: &DrawingBaseViewDefinition,
    geom: &ViewGeometry,
    edge_a: &str,
    edge_b: &str,
) -> Result<([f64; 2], String), DomainError> {
    let segs = all_straight_segments(geom);
    if segs.len() < 2 {
        return Err(wire_err(
            "addChamferNote",
            format!(
                "view {:?} with at least two edges for edgeA={edge_a:?}, edgeB={edge_b:?}, found {}",
                view.name,
                segs.len()
            ),
        ));
    }
    let pair = select_edge_pair(&segs, edge_a, edge_b)?;
    format_chamfer_leg(view.scale, pair, (edge_a, edge_b))
}

fn format_chamfer_leg(
    scale: f64,
    (seg_a, seg_b): (ViewSegment, ViewSegment),
    (edge_a, edge_b): (&str, &str),
) -> Result<([f64; 2], String), DomainError> {
    let angle_deg = acute_edge_angle_deg(seg_a, seg_b);
    let angle = angle_deg.to_radians();
    if angle.sin() <= MODEL_EPS || angle.cos() <= MODEL_EPS {
        let msg = format!(
            "edgeA={edge_a:?} at a slope to edgeB={edge_b:?}, got an angle of {angle_deg:.1}°"
        );
        return Err(wire_err("addChamferNote", msg));
    }
    // The distance is along the reference edge B, not along the slope of the chamfer.
    let leg_mm = seg_a.length() * angle.cos() / safe_scale(scale);
    Ok((seg_a.midpoint(), format!("{leg_mm:.2} x {angle_deg:.1}°")))
}

fn select_edge_pair(
    segs: &[ViewSegment],
    edge_a: &str,
    edge_b: &str,
) -> Result<(ViewSegment, ViewSegment), DomainError> {
    let idx_a = require_edge_index(segs.len(), "edgeA", edge_a)?;
    let idx_b = require_edge_index(segs.len(), "edgeB", edge_b)?;
    if idx_a == idx_b {
        return Err(wire_err(
            "addChamferNote",
            format!("two distinct edge keys, got edgeA={edge_a:?} and edgeB={edge_b:?}"),
        ));
    }
    Ok((segs[idx_a], segs[idx_b]))
}

fn require_edge_index(len: usize, label: &str, key: &str) -> Result<usize, DomainError> {
    resolve_key_index(key, len).ok_or_else(|| {
        wire_err(
            "addChamferNote",
            format!("{label}={key:?}: expected explicit edge index in 1..={len} (or 0..{len})"),
        )
    })
}

fn acute_edge_angle_deg(seg_a: ViewSegment, seg_b: ViewSegment) -> f64 {
    let (Some(da), Some(db)) = (seg_a.unit_dir(), seg_b.unit_dir()) else {
        return 0.0;
    };
    let sin_val = (da[0] * db[1] - da[1] * db[0]).abs();
    let cos_val = (da[0] * db[0] + da[1] * db[1]).abs();
    sin_val.atan2(cos_val).to_degrees()
}

fn handle_add_bend_note(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBendNoteArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE, json)?;
    require_bend_edge(&args.bend_edge)?;
    let (view, geom) = view_geometry(doc, models, &args.view_name)?;
    let (pos, tag) = derive_bend_callout(&view, &geom, &args.bend_edge)?;
    let key = (
        next_markup_name(doc, &args.name, "BEND"),
        DrawingMarkupKind::BendNote,
    );
    let m = placed_markup(key, &view.name, pos, tag, 2);
    store_markup(doc, "addBendNote", m)
}

fn require_bend_edge(bend_edge: &str) -> Result<(), DomainError> {
    if bend_edge.is_empty() {
        let msg = format!("non-empty bend edge key (bendEdge), got {bend_edge:?}");
        return Err(wire_err("addBendNote", msg));
    }
    Ok(())
}

fn derive_bend_callout(
    view: &DrawingBaseViewDefinition,
    geom: &ViewGeometry,
    bend_edge: &str,
) -> Result<([f64; 2], String), DomainError> {
    let scale = safe_scale(view.scale);
    if let Some(idx) = resolve_key_index(bend_edge, geom.arcs.len()) {
        let arc = geom.arcs[idx];
        let dir = if arc.ccw { "UP" } else { "DOWN" };
        let tag = format!(
            "{dir} {:.1}° R{:.2}",
            arc.sweep_rad.to_degrees(),
            arc.radius_mm / scale
        );
        return Ok((arc.center_mm, tag));
    }
    derive_bend_from_segments(view, geom, bend_edge, scale)
}

fn derive_bend_from_segments(
    view: &DrawingBaseViewDefinition,
    geom: &ViewGeometry,
    bend_edge: &str,
    scale: f64,
) -> Result<([f64; 2], String), DomainError> {
    let segs = all_straight_segments(geom);
    let idx = resolve_bend_segment_index(view, &segs, bend_edge)?;
    let seg = segs[idx];
    let dir = if seg.end[1] >= seg.start[1] {
        "UP"
    } else {
        "DOWN"
    };
    let angle = bend_angle_from_neighbors(&segs, idx);
    let radius = (seg.length() / scale) * 0.5;
    Ok((seg.midpoint(), format!("{dir} {angle:.1}° R{radius:.2}")))
}

fn resolve_bend_segment_index(
    view: &DrawingBaseViewDefinition,
    segs: &[ViewSegment],
    bend_edge: &str,
) -> Result<usize, DomainError> {
    resolve_key_index(bend_edge, segs.len()).ok_or_else(|| {
        wire_err(
            "addBendNote",
            format!(
                "view {:?} with projected bend geometry for bendEdge={bend_edge:?}, found 0 curves",
                view.name
            ),
        )
    })
}

fn bend_angle_from_neighbors(segs: &[ViewSegment], idx: usize) -> f64 {
    let seg = segs[idx];
    for (i, other) in segs.iter().enumerate() {
        if i == idx {
            continue;
        }
        let angle = acute_edge_angle_deg(seg, *other);
        if angle > NORM_EPS {
            return angle;
        }
    }
    let dy = (seg.end[1] - seg.start[1]).abs();
    let dx = (seg.end[0] - seg.start[0]).abs();
    dy.atan2(dx).to_degrees()
}

fn placed_markup(
    (name, kind): (String, DrawingMarkupKind),
    view_name: &str,
    position_mm: [f64; 2],
    tag: String,
    curve_count: usize,
) -> DrawingMarkupAnnotation {
    DrawingMarkupAnnotation {
        name,
        kind,
        view_name: view_name.to_owned(),
        position_mm,
        leader_mm: [0.0, 0.0],
        tag,
        item: 0,
        curve_count,
        row_count: 0,
        thread_count: 0,
    }
}

fn store_markup(
    doc: &mut DrawingDocument,
    subject: &str,
    markup: DrawingMarkupAnnotation,
) -> Result<String, DomainError> {
    let def = DrawingAnnotationDefinition::Markup(Box::new(markup));
    doc.add_annotation_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err(subject, e))?;
    annotation_reply(doc, &DrawingModels::default(), &def)
}

fn next_markup_name(doc: &DrawingDocument, requested: &str, prefix: &str) -> String {
    if !requested.is_empty() {
        return requested.to_owned();
    }
    let annotations = &doc.sheets()[doc.active_sheet()].annotations;
    let mut idx = annotations.len() + 1;
    while annotations
        .iter()
        .any(|a| a.name() == format!("{prefix}:{idx}"))
    {
        idx += 1;
    }
    format!("{prefix}:{idx}")
}
