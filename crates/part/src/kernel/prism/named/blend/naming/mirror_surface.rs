// SPDX-License-Identifier: GPL-2.0-only
//! Surface shell assembly and joined-surface mirror provenance naming (#4351, #4352).
use super::{
    MirrorTopologySpec, NamedShapeList, ReflectionRequest, copy_body_with_sources,
    reflect_body_with_provenance,
};
use crate::kernel::prism::named::blend::naming::{
    BlendInputTopology, BlendNamedTopology, ReferenceEnvelope, Shape, ShapeEnum,
    derived::{bind_derived_entries, derived_body_key},
    shapes,
};
use martensite_tkbrep::topods::{Builder, Shell};

pub(super) fn build_mirror_join_surface_topology(
    input: BlendInputTopology<'_>,
    spec: MirrorTopologySpec<'_>,
) -> Result<BlendNamedTopology, String> {
    let active = mirror_surface_body_key(spec)?;
    let (orig, orig_ent) = copy_body_with_sources(input.body, &input.source, "mirror surface")?;
    let (refl, refl_ent) = reflect_mirror_surface(&input, spec, &active)?;
    let combined = combine_surface_shells(&orig, &refl)?;
    let entries = collect_joined_surface_entries(
        &input.source_bodies,
        &active,
        &combined,
        orig_ent,
        refl_ent,
    );
    finalize_joined_surface(input, spec, active, combined, entries)
}

fn mirror_surface_body_key(spec: MirrorTopologySpec<'_>) -> Result<Vec<u8>, String> {
    derived_body_key(
        spec.document,
        spec.feature,
        "mirror-surface",
        spec.output_index,
    )
}

fn reflect_mirror_surface(
    input: &BlendInputTopology<'_>,
    spec: MirrorTopologySpec<'_>,
    active: &[u8],
) -> Result<(Shape, NamedShapeList), String> {
    let req = ReflectionRequest {
        spec,
        label: "mirror surface input",
        role: "mirror-entity",
        marker: active,
    };
    reflect_body_with_provenance(input.body, &input.source, &req)
}

pub(super) fn ensure_surface_shell(reflected: Shape) -> Result<Shape, String> {
    if matches!(reflected.shape_type(), Ok(ShapeEnum::Shell)) {
        return Ok(reflected);
    }
    let faces = shapes(&reflected, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err("mirror surface: reflected shell has no faces".into());
    }
    shell_from_faces(&faces)
}

fn finalize_joined_surface(
    input: BlendInputTopology<'_>,
    spec: MirrorTopologySpec<'_>,
    active_body: Vec<u8>,
    shape: Shape,
    entries: NamedShapeList,
) -> Result<BlendNamedTopology, String> {
    verify_joined_face_coverage(&shape, &entries)?;
    let (bindings, live) = bind_derived_entries(spec.history, spec.document, entries)?;
    Ok(BlendNamedTopology::from_derived_bindings(
        input.resolution,
        live,
        input.inherited_deleted,
        bindings,
        active_body,
        input.primary_body,
        shape,
    )
    .with_prior_splits(input.inherited_splits))
}

fn collect_joined_surface_entries(
    source_bodies: &[Vec<u8>],
    active_body: &[u8],
    shape: &Shape,
    orig_entities: NamedShapeList,
    reflected_entities: NamedShapeList,
) -> NamedShapeList {
    let mut entries: NamedShapeList = source_bodies
        .iter()
        .filter(|key| key.as_slice() != active_body)
        .map(|key| (key.clone(), shape.clone()))
        .collect();
    entries.push((active_body.to_vec(), shape.clone()));
    entries.extend(orig_entities);
    entries.extend(reflected_entities);
    entries
}

fn combine_surface_shells(original: &Shape, reflected: &Shape) -> Result<Shape, String> {
    let orig_faces = shapes(original, ShapeEnum::Face)?;
    let refl_faces = shapes(reflected, ShapeEnum::Face)?;
    if orig_faces.is_empty() || refl_faces.is_empty() {
        return Err(format!(
            "mirror surface join faces (original={}, reflected={}): expected non-empty faces",
            orig_faces.len(),
            refl_faces.len()
        ));
    }
    shell_from_faces(orig_faces.iter().chain(&refl_faces))
}

fn shell_from_faces<'a>(faces: impl IntoIterator<Item = &'a Shape>) -> Result<Shape, String> {
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    for face in faces {
        builder
            .add(&mut shell_shape, face)
            .map_err(|e| e.to_string())?;
    }
    Ok(shell_shape)
}

fn verify_joined_face_coverage(shape: &Shape, entries: &[(Vec<u8>, Shape)]) -> Result<(), String> {
    let named_faces =
        entries
            .iter()
            .try_fold(0usize, |acc, (key, _)| -> Result<usize, String> {
                let kind = ReferenceEnvelope::decode(key)
                    .map_err(|e| e.to_string())?
                    .kind;
                Ok(acc + usize::from(kind == 1))
            })?;
    let actual = shapes(shape, ShapeEnum::Face)?.len();
    if named_faces != actual {
        return Err(format!(
            "mirror joined surface faces {named_faces} vs result faces {actual}: expected complete provenance mapping"
        ));
    }
    Ok(())
}
