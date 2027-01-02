// SPDX-License-Identifier: GPL-2.0-only
//! Detached face-draft construction using Martensite `BRepOffsetAPIDraftAngle` (#3918).
mod diagnostics;
use diagnostics::{describe_problematic_shape, format_face_key_label};

use super::*;
use crate::feature::draft::{DraftAngleMode, DraftMode, validate_angle_deg};
use martensite_tkbrep::topods;
use martensite_tkernel::message::ProgressRange;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIDraftAngle;
use martensite_tktopalgo::brep_check::BRepCheckAnalyzer;
use std::collections::BTreeSet;

/// Resolved inputs for detached Martensite face-draft construction.
pub(in crate::kernel::prism::named) struct DraftRequest<'a> {
    pub feature: FeatureId,
    pub mode: DraftMode,
    pub pull_direction: &'a [u8],
    pub parting_plane: Option<([f64; 3], [f64; 3])>,
    pub faces: &'a [Vec<u8>],
    pub angle_deg: f64,
    pub angle_mode: DraftAngleMode,
    pub direction_flipped: bool,
    pub tangent_propagation: bool,
}

impl NamedPrismSnapshot {
    /// Construct a detached drafted solid candidate from named faces (#3918).
    pub(in crate::kernel::prism::named) fn draft_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &DraftRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        build_draft_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            request,
        )
    }
}

pub(super) fn build_draft_candidate(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &DraftRequest<'_>,
) -> Result<BlendCandidate, String> {
    validate_draft_inputs(&input.source, request)?;
    let original_sources = input.source.clone();
    let (body, sources) = input.copy_body_and_sources("draft input")?;
    let frame = resolve_draft_frame(&body, &sources, request)?;
    let res = run_draft_angle_maker(&body, &sources, request, &frame);
    complete_draft_candidate(
        input,
        original_sources,
        (history, document, request),
        (&body, &sources),
        &frame,
        res,
    )
}

type DraftOutcome = Result<(BRepOffsetAPIDraftAngle, Shape), String>;

fn complete_draft_candidate(
    mut input: BlendInputTopology<'_>,
    original_sources: Vec<(Vec<u8>, Shape)>,
    ctx: (&DocumentEditHistory, DocumentGuid, &DraftRequest<'_>),
    copied: (&Shape, &[(Vec<u8>, Shape)]),
    frame: &DraftFrame,
    outcome: DraftOutcome,
) -> Result<BlendCandidate, String> {
    match outcome {
        Ok((maker, shape)) => {
            finish_draft_candidate(input, (ctx.0, ctx.1), copied, (&maker, shape))
        }
        Err(err) => {
            input.source = original_sources;
            try_draft_fallback(input, ctx, copied, frame, err)
        }
    }
}

type DraftFrame = (Direction3, Plane3, f64);

fn finish_draft_candidate(
    input: BlendInputTopology<'_>,
    (history, document): (&DocumentEditHistory, DocumentGuid),
    (body, sources): (&Shape, &[(Vec<u8>, Shape)]),
    (maker, shape): (&BRepOffsetAPIDraftAngle, Shape),
) -> Result<BlendCandidate, String> {
    let achieved = draft_tolerance(body, &shape, input.resolution)?;
    let records = draft_history_records(maker, sources)?;
    Ok(input.into_candidate(history, document, shape, records, achieved))
}

fn resolve_draft_frame(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
) -> Result<DraftFrame, String> {
    let (pull_origin, mut pull_vec) = resolve_pull_origin_vec(body, sources, request)?;
    if request.direction_flipped {
        pull_vec = pull_vec.map(|c| -c);
    }
    let pull_dir = Direction3::new(pull_vec[0], pull_vec[1], pull_vec[2])
        .map_err(|cause| format!("draft pull direction: {cause}"))?;
    let neutral_plane = resolve_neutral_plane(request, pull_origin, pull_vec)?;
    Ok((pull_dir, neutral_plane, request.angle_deg.to_radians()))
}

fn resolve_pull_origin_vec(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
) -> Result<([f64; 3], [f64; 3]), String> {
    if !request.pull_direction.is_empty() {
        let pull_shape = named_face_source(sources, request.pull_direction, "pull direction")?;
        let pull_frame = super::super::face_topology::planar_shape_frame(body, pull_shape)?;
        return Ok((pull_frame.recipe().origin, pull_frame.normal()));
    }
    request
        .parting_plane
        .ok_or_else(|| "draft neutral plane: expected a resolved origin or work plane; errors during the part update".into())
}

fn try_draft_fallback(
    input: BlendInputTopology<'_>,
    (history, document, request): (&DocumentEditHistory, DocumentGuid, &DraftRequest<'_>),
    (body, sources): (&Shape, &[(Vec<u8>, Shape)]),
    &(pull_dir, ref neutral_plane, angle_rad): &DraftFrame,
    err: String,
) -> Result<BlendCandidate, String> {
    if request.angle_mode != DraftAngleMode::Absolute {
        return Err(err);
    }
    super::draft_fallback::try_topology_changing_draft(
        input,
        (history, document, request.feature),
        (body, sources, request.faces),
        (pull_dir, neutral_plane, angle_rad),
    )
    .and_then(Result::ok)
    .ok_or(err)
}

fn draft_tolerance(
    body: &Shape,
    shape: &Shape,
    resolution: Option<PrismResolution>,
) -> Result<Option<PrismAchievedTolerance>, String> {
    if resolution.is_none() {
        return Ok(None);
    }
    Ok(Some(super::tolerances::check_budget(
        body, shape, resolution, "draft",
    )?))
}

fn run_draft_angle_maker(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
    frame: &DraftFrame,
) -> Result<(BRepOffsetAPIDraftAngle, Shape), String> {
    let mut maker = BRepOffsetAPIDraftAngle::with_shape(body)
        .map_err(|cause| format!("draft init: {cause}; errors during the part update"))?;
    for key in request.faces {
        add_draft_face(&mut maker, (body, sources), key, frame, request)?;
    }
    let shape = build_draft_shape(&mut maker, body, sources, request.angle_deg)?;
    validate_draft_result_shape(&shape, request.angle_deg)?;
    Ok((maker, shape))
}

fn add_draft_face(
    maker: &mut BRepOffsetAPIDraftAngle,
    (body, sources): (&Shape, &[(Vec<u8>, Shape)]),
    key: &[u8],
    &(pull_dir, ref plane, angle_rad): &DraftFrame,
    req: &DraftRequest<'_>,
) -> Result<(), String> {
    let label = format_face_key_label(key, sources);
    let shape = named_face_source(sources, key, "draft face")?;
    let face = topods::face(shape).map_err(|c| format!("draft {label}: expected a face: {c}"))?;
    let effective = effective_face_angle_rad(body, shape, &label, (pull_dir, angle_rad), req)?;
    maker
        .add(&face, pull_dir, effective, plane, req.tangent_propagation)
        .map_err(|c| draft_add_err(&label, req.angle_deg, &c.to_string()))?;
    check_draft_add_done(maker, body, sources, &label)
}

fn effective_face_angle_rad(
    body: &Shape,
    shape: &Shape,
    label: &str,
    (pull_dir, angle_rad): (Direction3, f64),
    req: &DraftRequest<'_>,
) -> Result<f64, String> {
    match req.angle_mode {
        DraftAngleMode::Absolute => Ok(angle_rad),
        DraftAngleMode::Relative => {
            relative_face_angle_rad(body, shape, label, pull_dir, angle_rad)
        }
    }
}

fn relative_face_angle_rad(
    body: &Shape,
    shape: &Shape,
    label: &str,
    pull_dir: Direction3,
    angle_rad: f64,
) -> Result<f64, String> {
    let frame = super::super::face_topology::planar_shape_frame(body, shape).map_err(|_| {
        format!(
            "draft {label}: Relative angle mode requires a planar face; errors during the part update"
        )
    })?;
    let n = frame.normal();
    let sin_cur = (n[0] * pull_dir.x() + n[1] * pull_dir.y() + n[2] * pull_dir.z())
        .abs()
        .clamp(0.0, 1.0);
    let total_rad = sin_cur.asin() + angle_rad;
    validate_angle_deg(total_rad.to_degrees())?;
    Ok(total_rad)
}

fn draft_add_err(label: &str, angle_deg: f64, cause: &str) -> String {
    format!("draft {label}, angle {angle_deg} deg: {cause}; errors during the part update")
}

fn check_draft_add_done(
    maker: &BRepOffsetAPIDraftAngle,
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    face_label: &str,
) -> Result<(), String> {
    if !maker.add_done().map_err(|cause| cause.to_string())? {
        let status = maker.status().ok();
        let detail = describe_problematic_shape(maker, body, sources);
        return Err(format!(
            "draft {face_label}: cannot draft face ({status:?}, {detail}); errors during the part update"
        ));
    }
    Ok(())
}

fn build_draft_shape(
    maker: &mut BRepOffsetAPIDraftAngle,
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    angle_deg: f64,
) -> Result<Shape, String> {
    if let Err(c) = maker.build(&ProgressRange::default()) {
        let msg = format!("build failed ({c}");
        return Err(draft_build_err(maker, body, sources, angle_deg, &msg));
    }
    if !maker.is_done() {
        let msg = format!("operation did not complete ({:?}", maker.status().ok());
        return Err(draft_build_err(maker, body, sources, angle_deg, &msg));
    }
    maker
        .shape()
        .cloned()
        .map_err(|c| draft_angle_err(angle_deg, &format!("expected a completed shape ({c})")))
}

fn draft_build_err(
    maker: &BRepOffsetAPIDraftAngle,
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    angle_deg: f64,
    prefix: &str,
) -> String {
    let detail = describe_problematic_shape(maker, body, sources);
    draft_angle_err(angle_deg, &format!("{prefix}, {detail})"))
}

fn draft_angle_err(angle_deg: f64, msg: &str) -> String {
    format!("draft angle {angle_deg} deg: {msg}; errors during the part update")
}

fn validate_draft_result_shape(shape: &Shape, angle_deg: f64) -> Result<(), String> {
    crate::kernel::checked_shape::require_geometry(shape, "draft").map_err(|cause| {
        format!("draft geometry validation failed ({cause}); errors during the part update")
    })?;
    let topo_ok = BRepCheckAnalyzer::new(shape, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .ok();
    if topo_ok != Some(true) {
        return Err(format!(
            "draft angle {angle_deg} deg: resulting solid failed topology validation; errors during the part update"
        ));
    }
    Ok(())
}

fn resolve_neutral_plane(
    request: &DraftRequest<'_>,
    pull_origin: [f64; 3],
    pull_vec: [f64; 3],
) -> Result<Plane3, String> {
    let (origin, normal) = neutral_plane_origin_normal(request, pull_origin, pull_vec)?;
    let dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|c| format!("draft neutral plane normal: {c}"))?;
    Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
        .map_err(|c| format!("draft neutral plane: {c}"))
}

fn neutral_plane_origin_normal(
    request: &DraftRequest<'_>,
    pull_origin: [f64; 3],
    pull_vec: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    Ok(match request.mode {
        DraftMode::FixedEdge => (pull_origin, pull_vec),
        DraftMode::FixedPlane => request
            .parting_plane
            .map_or((pull_origin, pull_vec), |(o, n)| {
                orient_neutral_plane(o, n, pull_vec)
            }),
        DraftMode::PartingTool => {
            let (o, n) = request
                .parting_plane
                .ok_or("draft parting tool: expected a resolved parting plane")?;
            orient_neutral_plane(o, n, pull_vec)
        }
    })
}

fn orient_neutral_plane(
    part_origin: [f64; 3],
    part_normal: [f64; 3],
    pull_vec: [f64; 3],
) -> ([f64; 3], [f64; 3]) {
    let alignment = (part_normal[0] * pull_vec[0]
        + part_normal[1] * pull_vec[1]
        + part_normal[2] * pull_vec[2])
        .abs();
    // When the parting plane is transverse to the pull direction, use it directly.
    // When parallel to pull_dir (e.g. XZ origin plane on a Z-extruded block), anchor the
    // neutral plane at the parting plane's origin normal to the pull direction.
    if alignment > 1e-3 {
        (part_origin, part_normal)
    } else {
        (part_origin, pull_vec)
    }
}

fn draft_history_records(
    maker: &BRepOffsetAPIDraftAngle,
    sources: &[(Vec<u8>, Shape)],
) -> Result<Vec<BlendHistoryRecord>, String> {
    let record = |(name, source): &(Vec<u8>, Shape)| BlendHistoryRecord {
        name: name.clone(),
        source: source.clone(),
        generated: Vec::new(),
        modified: match maker.modified_shape(source) {
            Ok(image) if !image.is_same(source) => vec![image],
            _ => Vec::new(),
        },
        deleted: false,
        transient: false,
    };
    Ok(sources.iter().map(record).collect())
}

fn validate_draft_inputs(
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
) -> Result<(), String> {
    validate_angle_deg(request.angle_deg)?;
    validate_draft_pull(sources, request)?;
    let unique: BTreeSet<_> = request.faces.iter().collect();
    if request.faces.is_empty() || unique.len() != request.faces.len() {
        return Err(format!(
            "draft faces {}, unique {}: expected unique nonempty faces",
            request.faces.len(),
            unique.len()
        ));
    }
    validate_draft_face_keys(sources, request)
}

fn validate_draft_face_keys(
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
) -> Result<(), String> {
    for key in request.faces {
        if !request.pull_direction.is_empty() && key.as_slice() == request.pull_direction {
            return Err(
                "draft face matches pull direction face; errors during the part update".into(),
            );
        }
        let _ = named_face_source(sources, key, "draft face")?;
    }
    Ok(())
}

fn validate_draft_pull(
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
) -> Result<(), String> {
    if !request.pull_direction.is_empty() {
        let _ = named_face_source(sources, request.pull_direction, "pull direction")?;
    } else if request.parting_plane.is_none() {
        return Err(
            "draft neutral plane: expected a resolved origin or work plane; errors during the part update"
                .into(),
        );
    }
    Ok(())
}

fn named_face_source<'a>(
    sources: &'a [(Vec<u8>, Shape)],
    key: &[u8],
    label: &str,
) -> Result<&'a Shape, String> {
    let matches: Vec<_> = sources
        .iter()
        .filter(|(n, _)| n == key)
        .map(|(_, s)| s)
        .collect();
    let fl = format_face_key_label(key, sources);
    let [shape] = matches.as_slice() else {
        return Err(format!(
            "draft {label} ({fl}), matches {}: expected exactly one named face in the source body",
            matches.len()
        ));
    };
    topods::face(shape).map_err(|c| format!("draft {label} ({fl}): expected a face: {c}"))?;
    Ok(shape)
}
