// SPDX-License-Identifier: GPL-2.0-only
//! Detached face-draft construction using Martensite `BRepOffsetAPIDraftAngle` (#3918).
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

    let (pull_origin, mut pull_vec) = if !request.pull_direction.is_empty() {
        let pull_shape = named_face_source(&sources, request.pull_direction, "pull direction")?;
        let pull_frame = super::super::face_topology::planar_shape_frame(&body, pull_shape)?;
        (pull_frame.recipe().origin, pull_frame.normal())
    } else {
        request.parting_plane.ok_or(
            "draft neutral plane: expected a resolved origin or work plane; errors during the part update",
        )?
    };
    if request.direction_flipped {
        pull_vec = pull_vec.map(|c| -c);
    }
    let pull_dir = Direction3::new(pull_vec[0], pull_vec[1], pull_vec[2])
        .map_err(|cause| format!("draft pull direction: {cause}"))?;
    let neutral_plane = resolve_neutral_plane(request, pull_origin, pull_vec)?;
    let angle_rad = request.angle_deg.to_radians();

    let (maker, shape) = match run_draft_angle_maker(
        &body,
        &sources,
        request,
        pull_dir,
        &neutral_plane,
        angle_rad,
    ) {
        Ok(result) => result,
        Err(err) => {
            input.source = original_sources;
            if let Some(Ok(candidate)) = super::draft_fallback::try_topology_changing_draft(
                input,
                history,
                document,
                request.feature,
                &body,
                &sources,
                request.faces,
                pull_dir,
                &neutral_plane,
                angle_rad,
            ) {
                return Ok(candidate);
            }
            return Err(err);
        }
    };
    let achieved = if input.resolution.is_some() {
        Some(super::tolerances::check_budget(
            &body,
            &shape,
            input.resolution,
            "draft",
        )?)
    } else {
        None
    };
    let records = draft_history_records(&maker, &sources)?;
    Ok(input.into_candidate(history, document, shape, records, achieved))
}

fn run_draft_angle_maker(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    request: &DraftRequest<'_>,
    pull_dir: Direction3,
    neutral_plane: &Plane3,
    angle_rad: f64,
) -> Result<(BRepOffsetAPIDraftAngle, Shape), String> {
    let mut maker = BRepOffsetAPIDraftAngle::with_shape(body)
        .map_err(|cause| format!("draft init: {cause}; errors during the part update"))?;
    for key in request.faces {
        let shape = named_face_source(sources, key, "draft face")?;
        let face_label = format_face_key_label(key, sources);
        let face = topods::face(shape)
            .map_err(|cause| format!("draft {face_label}: expected a face: {cause}"))?;
        maker
            .add(
                &face,
                pull_dir,
                angle_rad,
                neutral_plane,
                request.tangent_propagation,
            )
            .map_err(|cause| {
                format!(
                    "draft {face_label}, angle {} deg: {cause}; errors during the part update",
                    request.angle_deg
                )
            })?;
        let add_ok = maker.add_done().map_err(|cause| cause.to_string())?;
        if !add_ok {
            let status = maker.status().ok();
            let detail = describe_problematic_shape(&maker, body, sources);
            return Err(format!(
                "draft {face_label}: cannot draft face ({status:?}, {detail}); errors during the part update"
            ));
        }
    }
    maker.build(&ProgressRange::default()).map_err(|cause| {
        let detail = describe_problematic_shape(&maker, body, sources);
        format!(
            "draft angle {} deg: build failed ({cause}, {detail}); errors during the part update",
            request.angle_deg
        )
    })?;
    if !maker.is_done() {
        let status = maker.status().ok();
        let detail = describe_problematic_shape(&maker, body, sources);
        return Err(format!(
            "draft angle {} deg: operation did not complete ({status:?}, {detail}); errors during the part update",
            request.angle_deg
        ));
    }
    let shape = maker
        .shape()
        .map_err(|cause| {
            format!(
                "draft angle {} deg: expected a completed shape ({cause}); errors during the part update",
                request.angle_deg
            )
        })?
        .clone();
    crate::kernel::checked_shape::require_geometry(&shape, "draft").map_err(|cause| {
        format!("draft geometry validation failed ({cause}); errors during the part update")
    })?;
    let topo_ok = BRepCheckAnalyzer::new(&shape, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .ok();
    if topo_ok != Some(true) {
        return Err(format!(
            "draft angle {} deg: resulting solid failed topology validation; errors during the part update",
            request.angle_deg
        ));
    }
    Ok((maker, shape))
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
    let _ = request.angle_mode;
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
    let face_label = format_face_key_label(key, sources);
    let [shape] = matches.as_slice() else {
        return Err(format!(
            "draft {label} ({face_label}), matches {}: expected exactly one named face in the source body",
            matches.len()
        ));
    };
    topods::face(shape)
        .map_err(|cause| format!("draft {label} ({face_label}): expected a face: {cause}"))?;
    Ok(shape)
}

fn format_face_key_label(key: &[u8], sources: &[(Vec<u8>, Shape)]) -> String {
    if let Some((idx, (_, shape))) = sources
        .iter()
        .enumerate()
        .find(|(_, (name, _))| name.as_slice() == key)
    {
        format!("face#{idx} at {}", shape_midpoint_mm(shape))
    } else {
        format!("unmatched face key ({} bytes)", key.len())
    }
}

fn describe_problematic_shape(
    maker: &BRepOffsetAPIDraftAngle,
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
) -> String {
    use martensite_tkbrep::brep::BRepTool;
    use martensite_tkbrep::topexp::{self, Explorer};
    use martensite_tkbrep::toptools::IndexedDataMapOfShapeListOfShape;
    use martensite_tkg3d::top_abs::ShapeEnum;

    let Ok(bad) = maker.problematic_shape() else {
        return "problematic shape unavailable".to_string();
    };
    if bad.is_null() {
        return "no problematic shape reported".to_string();
    }
    match bad.shape_type() {
        Ok(ShapeEnum::Face) => {
            let name = matching_source_label(&bad, sources);
            let center = shape_midpoint_mm(&bad);
            format!("failing face {name} at {center}")
        }
        Ok(ShapeEnum::Edge) => {
            let mut ef_map = IndexedDataMapOfShapeListOfShape::default();
            let adjacent = if topexp::map_shapes_and_ancestors(
                body,
                ShapeEnum::Edge,
                ShapeEnum::Face,
                &mut ef_map,
            )
            .is_ok()
            {
                ef_map
                    .find_from_key(&bad)
                    .ok()
                    .map(|faces| {
                        faces
                            .iter()
                            .map(|f| matching_source_label(f, sources))
                            .collect::<Vec<_>>()
                            .join(" / ")
                    })
                    .unwrap_or_else(|| "unknown".to_string())
            } else {
                "unknown".to_string()
            };
            let endpoints = topods::edge(&bad)
                .ok()
                .and_then(|edge| {
                    let (v1, v2) = topexp::vertices(&edge, false);
                    let p1 = BRepTool::pnt(&v1).ok()?;
                    let p2 = BRepTool::pnt(&v2).ok()?;
                    Some(format!(
                        "({:.2}, {:.2}, {:.2})->({:.2}, {:.2}, {:.2}) mm",
                        p1.x() * 10.0,
                        p1.y() * 10.0,
                        p1.z() * 10.0,
                        p2.x() * 10.0,
                        p2.y() * 10.0,
                        p2.z() * 10.0
                    ))
                })
                .unwrap_or_else(|| shape_midpoint_mm(&bad));
            format!("failing edge {endpoints} between faces [{adjacent}]")
        }
        Ok(ShapeEnum::Vertex) => {
            let pos = topods::vertex(&bad)
                .ok()
                .and_then(|v| BRepTool::pnt(&v).ok())
                .map(|p| {
                    format!(
                        "({:.2}, {:.2}, {:.2}) mm",
                        p.x() * 10.0,
                        p.y() * 10.0,
                        p.z() * 10.0
                    )
                })
                .unwrap_or_else(|| "unknown".to_string());
            let mut vf_map = IndexedDataMapOfShapeListOfShape::default();
            let adjacent = if topexp::map_shapes_and_ancestors(
                body,
                ShapeEnum::Vertex,
                ShapeEnum::Face,
                &mut vf_map,
            )
            .is_ok()
            {
                vf_map
                    .find_from_key(&bad)
                    .ok()
                    .map(|faces| {
                        faces
                            .iter()
                            .map(|f| matching_source_label(f, sources))
                            .collect::<Vec<_>>()
                            .join(" / ")
                    })
                    .unwrap_or_else(|| "unknown".to_string())
            } else {
                "unknown".to_string()
            };
            format!("failing vertex at {pos} on faces [{adjacent}]")
        }
        other => {
            let _ = Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape);
            format!("failing {other:?} at {}", shape_midpoint_mm(&bad))
        }
    }
}

fn matching_source_label(shape: &Shape, sources: &[(Vec<u8>, Shape)]) -> String {
    if let Some((idx, (name, _))) = sources
        .iter()
        .enumerate()
        .find(|(_, (_, src))| src.is_same(shape))
    {
        let center = shape_midpoint_mm(shape);
        format!("face#{idx} ({} bytes, center {center})", name.len())
    } else {
        format!("unnamed face (center {})", shape_midpoint_mm(shape))
    }
}

fn shape_midpoint_mm(shape: &Shape) -> String {
    if let Ok(center) = super::super::bounds::shape_bounds_center(shape) {
        return format!(
            "({:.2}, {:.2}, {:.2}) mm",
            center[0] * 10.0,
            center[1] * 10.0,
            center[2] * 10.0
        );
    }
    "unknown".to_string()
}
