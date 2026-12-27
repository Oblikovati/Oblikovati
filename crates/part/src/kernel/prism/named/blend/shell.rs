// SPDX-License-Identifier: GPL-2.0-only
//! Exact directional and per-face override Shell candidates with named opening faces (#4106).
use super::*;
use crate::feature::shell::{ResolvedShell, ShellDirection, ShellOptions, ShellType};
use martensite_tkbrep::topods::Face;
use martensite_tkernel::message::ProgressRange;
use martensite_tkmath::geom_abs::JoinType;
use martensite_tkoffset::brep_offset::{BRepOffsetMakeOffset, MakeOffsetOptions};
use std::collections::BTreeSet;

pub(super) fn uniform_inside_shell(thickness: f64) -> ResolvedShell {
    ResolvedShell {
        thickness,
        direction: ShellDirection::Inside,
        face_thicknesses: Vec::new(),
        options: ShellOptions::default(),
    }
}

impl NamedPrismSnapshot {
    /// Build a validated uniform inward shell; example: `body.shell_candidate(&history, document, &faces, 0.1)?`.
    pub fn shell_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        openings: &[Vec<u8>],
        thickness: f64,
    ) -> Result<BlendCandidate, String> {
        self.shell_v2_candidate(
            history,
            document,
            openings,
            &uniform_inside_shell(thickness),
        )
    }

    /// Build a validated directional/override shell candidate.
    pub(in crate::kernel::prism::named) fn shell_v2_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        openings: &[Vec<u8>],
        resolved: &ResolvedShell,
    ) -> Result<BlendCandidate, String> {
        build_shell_v2_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            openings,
            resolved,
        )
    }
}

pub(super) fn build_shell_v2_candidate(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    openings: &[Vec<u8>],
    resolved: &ResolvedShell,
) -> Result<BlendCandidate, String> {
    validate_shell_inputs(&input.source, openings, resolved.thickness)?;
    let resolution = input
        .resolution
        .ok_or("shell input: expected a certified source resolution")?
        .validate()?;
    let (body, sources) = input.copy_body_and_sources("shell input")?;
    let offset_tol = resolution.sew.min(resolution.maximum_tolerance * 0.5);
    let join = match resolved.options.shell_type {
        ShellType::Sharp => JoinType::Intersection,
        ShellType::Rounded => JoinType::Arc,
    };
    let options = MakeOffsetOptions {
        join,
        thickening: false,
        ..MakeOffsetOptions::default()
    };

    let faces = ShellFaces {
        sources: &sources,
        openings,
        overrides: &resolved.face_thicknesses,
    };
    let wall = resolved.thickness;
    let (shape, records) = match resolved.direction {
        ShellDirection::Inside => {
            run_single_shell(&body, &faces, (wall, -1.0), offset_tol, options)?
        }
        ShellDirection::Outside => {
            run_single_shell(&body, &faces, (wall, 1.0), offset_tol, options)?
        }
        ShellDirection::Both => run_both_shell(&body, &faces, wall, offset_tol, options)?,
    };

    let achieved = super::tolerances::check_budget(&body, &shape, Some(resolution), "shell")?;
    let mut candidate = input.into_candidate(history, document, shape, records, Some(achieved));
    candidate.resolution = Some(resolution);
    Ok(candidate)
}

/// The faces that a shell opens, and the retained faces with their own thickness.
struct ShellFaces<'a> {
    sources: &'a [(Vec<u8>, Shape)],
    openings: &'a [Vec<u8>],
    overrides: &'a [(Vec<u8>, f64)],
}

impl ShellFaces<'_> {
    fn source(&self, key: &[u8]) -> Result<Face, String> {
        face_of(unique_source_face(self.sources, key)?)
    }

    /// The faces that the first offset made from the face `key`.
    fn images(&self, first: &BRepOffsetMakeOffset, key: &[u8]) -> Result<Vec<Face>, String> {
        let source = unique_source_face(self.sources, key)?;
        let made = first.offset_faces_from_shapes();
        let images = match made.has_image(source) {
            true => made.last_image(source),
            false => Vec::new(),
        };
        match images.is_empty() {
            true => Err("shell both: expected each selected face on the inner side".into()),
            false => images.iter().map(face_of).collect(),
        }
    }
}

fn face_of(shape: &Shape) -> Result<Face, String> {
    martensite_tkbrep::topods::face(shape).map_err(|cause| cause.to_string())
}

/// Move all walls to one side of the source faces; `side` is 1 for outward and -1 for inward.
fn run_single_shell(
    body: &Shape,
    faces: &ShellFaces<'_>,
    (thickness, side): (f64, f64),
    offset_tol: f64,
    options: MakeOffsetOptions,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    let mut maker = BRepOffsetMakeOffset::new();
    maker.initialize(body, side * thickness, offset_tol, options);
    for key in faces.openings {
        maker.add_face(&faces.source(key)?);
    }
    for (key, wall) in faces.overrides {
        maker.set_offset_on_face(&faces.source(key)?, side * *wall);
    }
    let shape = thick_solid(&mut maker, thickness)?;
    let records = offset_history_records(&mut maker, faces.sources)?;
    Ok((shape, records))
}

/// Move the faces inward by one half of the thickness, then add all of it on the outer side. Thus
/// each wall is on both sides of its source face, and an opening stays in its plane.
///
/// The inward move comes first, because a rounded corner cannot meet an opening that stays.
fn run_both_shell(
    body: &Shape,
    faces: &ShellFaces<'_>,
    thickness: f64,
    offset_tol: f64,
    options: MakeOffsetOptions,
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    let mut inner = inner_half(body, faces, thickness, offset_tol, options)?;
    let mut outer = BRepOffsetMakeOffset::new();
    outer.initialize(inner.shape(), thickness, offset_tol, options);
    apply_outer_shell_faces(&mut outer, &inner, faces)?;
    let shape = thick_solid(&mut outer, thickness)?;
    let records = composed_offset_history(&mut inner, &mut outer, faces.sources)?;
    Ok((shape, records))
}

fn apply_outer_shell_faces(
    outer: &mut BRepOffsetMakeOffset,
    inner: &BRepOffsetMakeOffset,
    faces: &ShellFaces<'_>,
) -> Result<(), String> {
    for key in faces.openings {
        for face in faces.images(inner, key)? {
            outer.add_face(&face);
        }
    }
    for (key, wall) in faces.overrides {
        for face in faces.images(inner, key)? {
            outer.set_offset_on_face(&face, *wall);
        }
    }
    Ok(())
}

/// The body with each face that stays moved inward by one half of its wall.
///
/// The edges stay sharp: only the outer side of the finished wall can have round corners.
fn inner_half(
    body: &Shape,
    faces: &ShellFaces<'_>,
    thickness: f64,
    offset_tol: f64,
    options: MakeOffsetOptions,
) -> Result<BRepOffsetMakeOffset, String> {
    let sharp = MakeOffsetOptions {
        join: JoinType::Intersection,
        ..options
    };
    let mut inner = BRepOffsetMakeOffset::new();
    inner.initialize(body, -thickness * 0.5, offset_tol, sharp);
    apply_inner_face_offsets(&mut inner, faces)?;
    inner
        .make_offset_shape(&ProgressRange::default())
        .map_err(|c| format!("shell both, thickness {thickness}: inner side: {c}"))?;
    require_done(&inner, thickness)?;
    Ok(inner)
}

fn apply_inner_face_offsets(
    inner: &mut BRepOffsetMakeOffset,
    faces: &ShellFaces<'_>,
) -> Result<(), String> {
    for key in faces.openings {
        inner.set_offset_on_face(&faces.source(key)?, 0.0);
    }
    for (key, wall) in faces.overrides {
        inner.set_offset_on_face(&faces.source(key)?, wall * -0.5);
    }
    Ok(())
}

fn thick_solid(maker: &mut BRepOffsetMakeOffset, thickness: f64) -> Result<Shape, String> {
    let made = maker.make_thick_solid(&ProgressRange::default());
    made.map_err(|cause| {
        format!("shell thickness {thickness}: expected a completed shell: {cause}")
    })?;
    require_done(maker, thickness)?;
    let shape = maker.shape().clone();
    let checked = crate::kernel::checked_shape::require_geometry(&shape, "shell");
    checked.map_err(|cause| cause.to_string())?;
    Ok(shape)
}

fn require_done(maker: &BRepOffsetMakeOffset, thickness: f64) -> Result<(), String> {
    match maker.is_done() {
        true => Ok(()),
        false => Err(format!(
            "shell thickness {thickness}: expected a completed shell, got {:?}",
            maker.error()
        )),
    }
}

fn offset_history_records(
    maker: &mut BRepOffsetMakeOffset,
    sources: &[(Vec<u8>, Shape)],
) -> Result<Vec<BlendHistoryRecord>, String> {
    sources
        .iter()
        .map(|(name, src)| single_offset_record(maker, name, src))
        .collect()
}

fn single_offset_record(
    maker: &mut BRepOffsetMakeOffset,
    name: &[u8],
    source: &Shape,
) -> Result<BlendHistoryRecord, String> {
    let generated = shape_list_vec(maker.generated(source))?;
    let modified = shape_list_vec(maker.modified(source))?;
    let deleted = maker.is_deleted(source).map_err(|c| c.to_string())?;
    Ok(BlendHistoryRecord {
        name: name.to_vec(),
        source: source.clone(),
        generated,
        modified,
        deleted,
        transient: false,
    })
}

fn shape_list_vec(
    list: Result<
        &martensite_tkernel::ncollection::List<Shape>,
        martensite_tkernel::standard::Failure,
    >,
) -> Result<Vec<Shape>, String> {
    Ok(list.map_err(|c| c.to_string())?.iter().cloned().collect())
}

fn composed_offset_history(
    first: &mut BRepOffsetMakeOffset,
    second: &mut BRepOffsetMakeOffset,
    sources: &[(Vec<u8>, Shape)],
) -> Result<Vec<BlendHistoryRecord>, String> {
    let mut records = Vec::with_capacity(sources.len());
    for (name, source) in sources {
        let mid_mod: Vec<Shape> = first
            .modified(source)
            .map_err(|cause| cause.to_string())?
            .iter()
            .cloned()
            .collect();
        let mid_gen: Vec<Shape> = first
            .generated(source)
            .map_err(|cause| cause.to_string())?
            .iter()
            .cloned()
            .collect();
        let first_deleted = first
            .is_deleted(source)
            .map_err(|cause| cause.to_string())?;
        let mut intermediates: Vec<Shape> = Vec::new();
        for shape in mid_mod.iter().chain(&mid_gen) {
            push_unique_shape(&mut intermediates, shape);
        }
        if intermediates.is_empty() {
            let first_faces = first.offset_faces_from_shapes();
            if first_faces.has_image(source) {
                for shape in first_faces.last_image(source) {
                    push_unique_shape(&mut intermediates, &shape);
                }
            }
        }
        if intermediates.is_empty() {
            let first_edges = first.offset_edges_from_shapes();
            if first_edges.has_image(source) {
                for shape in first_edges.last_image(source) {
                    push_unique_shape(&mut intermediates, &shape);
                }
            }
        }
        if intermediates.is_empty() && !first_deleted {
            intermediates.push(source.clone());
        }
        let source_type = source.shape_type().ok();
        let mut generated = Vec::new();
        let mut modified = Vec::new();
        let mut any_deleted = first_deleted;
        for item in &intermediates {
            let second_gen: Vec<Shape> = second
                .generated(item)
                .map_err(|cause| cause.to_string())?
                .iter()
                .cloned()
                .collect();
            let second_mod: Vec<Shape> = second
                .modified(item)
                .map_err(|cause| cause.to_string())?
                .iter()
                .cloned()
                .collect();
            let second_del = second.is_deleted(item).map_err(|cause| cause.to_string())?;
            if second_del {
                any_deleted = true;
            }
            for shape in &second_gen {
                push_unique_shape(&mut generated, shape);
            }
            let same_kind = source_type.is_some() && item.shape_type().ok() == source_type;
            if same_kind {
                if !second_mod.is_empty() {
                    for shape in &second_mod {
                        push_unique_shape(&mut modified, shape);
                    }
                } else if !second_del {
                    push_unique_shape(&mut modified, item);
                }
            } else if !second_mod.is_empty() {
                for shape in &second_mod {
                    push_unique_shape(&mut generated, shape);
                }
            } else if !second_del {
                push_unique_shape(&mut generated, item);
            }
        }
        let deleted = any_deleted && generated.is_empty() && modified.is_empty();
        records.push(BlendHistoryRecord {
            name: name.clone(),
            source: source.clone(),
            generated,
            modified,
            deleted,
            transient: false,
        });
    }
    Ok(records)
}

fn push_unique_shape(out: &mut Vec<Shape>, candidate: &Shape) {
    if !out.iter().any(|existing| existing.is_same(candidate)) {
        out.push(candidate.clone());
    }
}

fn validate_shell_inputs(
    sources: &[(Vec<u8>, Shape)],
    openings: &[Vec<u8>],
    thickness: f64,
) -> Result<(), String> {
    let unique: BTreeSet<_> = openings.iter().collect();
    if openings.is_empty()
        || unique.len() != openings.len()
        || !thickness.is_finite()
        || thickness <= 0.
    {
        return Err(format!(
            "shell openings {}, unique {}, thickness {thickness}: expected unique nonempty openings and finite positive thickness",
            openings.len(),
            unique.len()
        ));
    }
    validate_opening_faces(sources, openings)
}

fn validate_opening_faces(
    sources: &[(Vec<u8>, Shape)],
    openings: &[Vec<u8>],
) -> Result<(), String> {
    for key in openings {
        let shape = unique_source_face(sources, key)?;
        let label = diagnostics::format_shape_label(None, key, shape);
        martensite_tkbrep::topods::face(shape)
            .map_err(|cause| format!("shell opening {label}: expected a face: {cause}"))?;
    }
    Ok(())
}

fn unique_source_face<'a>(
    sources: &'a [(Vec<u8>, Shape)],
    key: &[u8],
) -> Result<&'a Shape, String> {
    let matches: Vec<_> = sources
        .iter()
        .filter(|(name, _)| name == key)
        .map(|(_, shape)| shape)
        .collect();
    let [shape] = matches.as_slice() else {
        return Err(format!(
            "shell opening {}, matches {}: expected exactly one named face in the source body",
            diagnostics::format_key_summary(key),
            matches.len()
        ));
    };
    Ok(shape)
}

#[cfg(test)]
#[path = "shell_tests.rs"]
mod tests;
