// SPDX-License-Identifier: GPL-2.0-only
//! Detached B-rep face replacement with planar extension/trimming and general surface splitting (#3918).
use super::replace_face_geom::{dot, face_plane_point_normal, sub};
use super::thicken_offset_chain::{collect_shapes, planar_outward_normal};
use super::*;
use super::{FaceChain, FaceGraph};
use crate::feature::{FeatureId, replace_face::ResolvedReplaceFace};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_check::BRepCheckAnalyzer;

mod ops;

impl NamedSolid {
    /// Replace one or more faces on this solid with replacement surface/solid faces (#3918).
    pub(in crate::kernel::prism::named) fn evaluate_replace_face_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        new_bodies: &[&NamedSolid],
        input: &ResolvedReplaceFace,
    ) -> Result<NamedSolid, String> {
        let auto = input.automatic_face_chain;
        let keys = expand_existing_faces(self, history, document, &input.existing_faces, auto)?;
        let (body, existing) = copy_body_and_faces(self, history, document, &keys)?;
        let new_shapes = copy_replacement_faces(new_bodies, history, document, &input.new_faces)?;
        let result = replace_faces_brep(&body, &existing, &new_shapes)?;
        validate_replaced_solid(&result)?;
        self.wrap_replaced_solid(history, document, feature, result)
    }

    fn wrap_replaced_solid(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let preserved = self.preserved_replace_body(history, document, feature, shape)?;
        let topology = BlendNamedTopology::from_tagged_preserving_body("replace-face", preserved)?
            .inherit_splits_from(self);
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn preserved_replace_body<'a>(
        &self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<PreservedDerivedBody<'a>, String> {
        let primary_body = self.body_reference_key(history, document)?.to_vec();
        let deleted = self.prior_non_body_keys(history, document, &primary_body)?;
        Ok(PreservedDerivedBody {
            history,
            document,
            feature,
            primary_body,
            deleted,
            shape,
            resolution: self.replace_resolution(),
        })
    }

    fn replace_resolution(&self) -> Option<PrismResolution> {
        match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        }
    }
}

fn validate_replaced_solid(result_shape: &Shape) -> Result<(), String> {
    let valid = BRepCheckAnalyzer::new(result_shape, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| {
            format!("Create Replace Face feature failed: BRep check error ({cause})")
        })?;
    if !valid {
        return Err(
            "Create Replace Face feature failed: resulting solid failed BRep validation".into(),
        );
    }
    Ok(())
}

fn expand_existing_faces(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    seeds: &[Vec<u8>],
    automatic_face_chain: bool,
) -> Result<Vec<Vec<u8>>, String> {
    if !automatic_face_chain {
        return Ok(seeds.to_vec());
    }
    let graph = FaceGraph::of(body, history, document)?;
    let mut expanded = Vec::new();
    for seed in seeds {
        // The chain of a face is also the chain of each face in it.
        if !expanded.contains(seed) {
            expanded.extend(graph.chain(seed, FaceChain::TangentSameClass)?);
        }
    }
    Ok(expanded)
}

fn copy_body_and_faces(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    face_keys: &[Vec<u8>],
) -> Result<(Shape, Vec<Shape>), String> {
    let body_shape = body.native_shape(history, document)?;
    let mut copier = crate::kernel::checked_shape::copy_shape(body_shape, "replace face target")
        .map_err(|cause| cause.to_string())?;
    let copied_body = copier.shape().map_err(|cause| cause.to_string())?.clone();
    let copied_faces = face_keys
        .iter()
        .map(|key| copy_mapped_face(&mut copier, body, history, document, key))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((copied_body, copied_faces))
}

fn copy_mapped_face(
    copier: &mut martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    key: &[u8],
) -> Result<Shape, String> {
    let source = body.native_face(history, document, key)?;
    let copies = copier.modified(source).map_err(|cause| cause.to_string())?;
    copies.first().cloned().ok_or_else(|| {
        format!(
            "Create Replace Face feature failed: missing detached copy for {}",
            super::diagnostics::format_shape_label(None, key, source)
        )
    })
}

fn copy_replacement_faces(
    new_bodies: &[&NamedSolid],
    history: &DocumentEditHistory,
    document: DocumentGuid,
    new_face_keys: &[Vec<u8>],
) -> Result<Vec<Shape>, String> {
    if new_bodies.len() != new_face_keys.len() || new_bodies.is_empty() {
        return Err(
            "Create Replace Face feature failed: expected at least one replacement face".into(),
        );
    }
    new_bodies
        .iter()
        .zip(new_face_keys)
        .map(|(owner, key)| copy_detached_face(owner, history, document, key))
        .collect()
}

fn copy_detached_face(
    owner: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    key: &[u8],
) -> Result<Shape, String> {
    let source = owner.native_face(history, document, key)?;
    let mut copier = crate::kernel::checked_shape::copy_shape(source, "replace face new surface")
        .map_err(|cause| cause.to_string())?;
    Ok(copier.shape().map_err(|cause| cause.to_string())?.clone())
}

fn replace_faces_brep(
    body: &Shape,
    existing_faces: &[Shape],
    new_faces: &[Shape],
) -> Result<Shape, String> {
    validate_replace_face_target(body, existing_faces)?;
    if let Some(planes) = common_planar_replacement(existing_faces, new_faces)? {
        return ops::replace_planar_faces(body, existing_faces, new_faces, planes);
    }
    ops::replace_general_faces_by_split(body, existing_faces, new_faces)
}

fn validate_replace_face_target(body: &Shape, existing_faces: &[Shape]) -> Result<(), String> {
    if collect_shapes(body, ShapeEnum::Solid)?.is_empty() {
        return Err("Create Replace Face feature failed: target body must be a solid".into());
    }
    let all_faces = collect_shapes(body, ShapeEnum::Face)?;
    if existing_faces.len() >= all_faces.len() {
        return Err(
            "Create Replace Face feature failed: cannot replace every face of the target solid"
                .into(),
        );
    }
    if !has_adjacent_remaining_face(&all_faces, existing_faces)? {
        return Err(
            "Create Replace Face feature failed: selected faces have no adjacent faces to extend or trim"
                .into(),
        );
    }
    Ok(())
}

fn has_adjacent_remaining_face(all_faces: &[Shape], existing: &[Shape]) -> Result<bool, String> {
    let mut existing_edges = Vec::new();
    for face in existing {
        existing_edges.extend(collect_shapes(face, ShapeEnum::Edge)?);
    }
    for candidate in all_faces {
        if existing.iter().any(|face| face.is_same(candidate)) {
            continue;
        }
        let edges = collect_shapes(candidate, ShapeEnum::Edge)?;
        if edges
            .iter()
            .any(|edge| existing_edges.iter().any(|shared| edge.is_same(shared)))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

type PlanarReplacement = ([f64; 3], [f64; 3], [f64; 3]);

fn common_planar_replacement(
    existing_faces: &[Shape],
    new_faces: &[Shape],
) -> Result<Option<PlanarReplacement>, String> {
    let Some(n_old) = common_existing_normal(existing_faces)? else {
        return Ok(None);
    };
    let Some((p_new, n_new)) = common_new_plane(new_faces, n_old)? else {
        return Ok(None);
    };
    Ok(Some((n_old, p_new, n_new)))
}

fn common_existing_normal(existing_faces: &[Shape]) -> Result<Option<[f64; 3]>, String> {
    let Some(first) = existing_faces.first() else {
        return Ok(None);
    };
    let Some(n_old) = planar_outward_normal(first)? else {
        return Ok(None);
    };
    for face in &existing_faces[1..] {
        if planar_outward_normal(face)?.is_none_or(|n| dot(n_old, n) < 0.999) {
            return Ok(None);
        }
    }
    Ok(Some(n_old))
}

type PlanePointNormal = ([f64; 3], [f64; 3]);

fn common_new_plane(
    new_faces: &[Shape],
    n_old: [f64; 3],
) -> Result<Option<PlanePointNormal>, String> {
    let Some(first) = new_faces.first() else {
        return Ok(None);
    };
    let Some((p_new, raw)) = face_plane_point_normal(first)? else {
        return Ok(None);
    };
    let n_new = if dot(raw, n_old) < 0.0 {
        [-raw[0], -raw[1], -raw[2]]
    } else {
        raw
    };
    if !all_coplanar_with(&new_faces[1..], p_new, n_new)? {
        return Ok(None);
    }
    Ok(Some((p_new, n_new)))
}

fn all_coplanar_with(faces: &[Shape], p_new: [f64; 3], n_new: [f64; 3]) -> Result<bool, String> {
    for face in faces {
        let Some((pt, n)) = face_plane_point_normal(face)? else {
            return Ok(false);
        };
        if dot(n, n_new).abs() < 0.999 || dot(sub(pt, p_new), n_new).abs() > 1.0e-4 {
            return Ok(false);
        }
    }
    Ok(true)
}
