// SPDX-License-Identifier: GPL-2.0-only
//! Reference keys for the faces of a split body, taken from the splitter history.
use super::{FaceSplitSpec, Imprint};
use crate::kernel::body_queries::collect_unique_shapes;
use martensite_tkbo::brep_algo_api::BRepAlgoAPISplitter;
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};

/// The key of each face in the split body, and the keys of the new sub-faces only.
pub(super) struct SplitFaceNames {
    pub(super) faces: Vec<(Shape, String)>,
    pub(super) split_keys: Vec<String>,
}

/// An associative ID with the images of its curve in the split body.
struct NamedCurve<'a> {
    id: &'a str,
    edges: Vec<Shape>,
    wanted: Orientation,
}

/// Name each face of the split body from its source face or from an associative ID.
/// Example: `name_split_faces(&splitter, &keyed, &selected, &imprints, &spec)?.split_keys`.
pub(super) fn name_split_faces(
    splitter: &BRepAlgoAPISplitter,
    keyed: &[(Shape, String)],
    selected: &[(Shape, String)],
    imprints: &[Imprint],
    spec: &FaceSplitSpec,
) -> Result<SplitFaceNames, String> {
    let curves = named_curves(splitter, imprints)?;
    let mut names = SplitFaceNames {
        faces: Vec::new(),
        split_keys: Vec::new(),
    };
    for (face, key) in keyed {
        let images = images_of(splitter, face)?;
        if let [only] = images.as_slice() {
            names.faces.push((only.clone(), key.clone()));
            continue;
        }
        require_selected_face(selected, key)?;
        let keys = sub_face_keys(&images, key, &curves, spec.keep_parent_keys)?;
        names.split_keys.extend(keys.iter().cloned());
        names.faces.extend(images.into_iter().zip(keys));
    }
    Ok(names)
}

fn require_selected_face(selected: &[(Shape, String)], key: &str) -> Result<(), String> {
    if !selected.iter().any(|(_, wanted)| wanted == key) {
        return Err(format!(
            "face {key:?} was split but is not in faceKeys: expected tools that stay on the selected faces"
        ));
    }
    Ok(())
}

fn named_curves<'a>(
    splitter: &BRepAlgoAPISplitter,
    imprints: &'a [Imprint],
) -> Result<Vec<NamedCurve<'a>>, String> {
    imprints
        .iter()
        .filter(|i| !i.associative_id.is_empty())
        .map(|imprint| {
            let mut edges = Vec::new();
            for edge in &imprint.edges {
                edges.extend(images_of(splitter, edge)?);
            }
            let wanted = if imprint.names_left_side {
                Orientation::Forward
            } else {
                Orientation::Reversed
            };
            Ok(NamedCurve {
                id: &imprint.associative_id,
                edges,
                wanted,
            })
        })
        .collect()
}

fn images_of(splitter: &BRepAlgoAPISplitter, source: &Shape) -> Result<Vec<Shape>, String> {
    let images = splitter
        .modified(source)
        .map_err(|cause| format!("split faces history: {cause}"))?;
    Ok(if images.is_empty() {
        vec![source.clone()]
    } else {
        images
    })
}

fn sub_face_keys(
    images: &[Shape],
    parent: &str,
    curves: &[NamedCurve<'_>],
    keep_parent_key: bool,
) -> Result<Vec<String>, String> {
    let claims = images
        .iter()
        .map(|image| claiming_id(image, curves))
        .collect::<Result<Vec<_>, _>>()?;
    let unclaimed = claims.iter().filter(|claim| claim.is_none()).count();
    let keep_parent = keep_parent_key && unclaimed == 1;
    let mut ordinal = 0;
    Ok(claims
        .into_iter()
        .map(|claim| match claim {
            Some(id) => id.to_owned(),
            None if keep_parent => parent.to_owned(),
            None => {
                ordinal += 1;
                format!("{parent}/split:{ordinal}")
            }
        })
        .collect())
}

/// Return the ID of the curve that has `image` on its named side.
///
/// With the face taken as forward, a forward boundary edge has the face material on its left in
/// (u, v) space. The edge orientation thus decides the side exactly, without a sample point.
fn claiming_id<'a>(image: &Shape, curves: &[NamedCurve<'a>]) -> Result<Option<&'a str>, String> {
    let forward = image.oriented(Orientation::Forward);
    let boundary = collect_unique_shapes(&forward, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let mut claims = curves.iter().filter(|curve| {
        boundary.iter().any(|edge| {
            edge.orientation() == curve.wanted && curve.edges.iter().any(|e| e.is_same(edge))
        })
    });
    let first = claims.next().map(|curve| curve.id);
    match (first, claims.next()) {
        (Some(a), Some(b)) => Err(format!(
            "associativeId {a:?} and {:?} name the same sub-face: expected one ID for each sub-face",
            b.id
        )),
        _ => Ok(first),
    }
}

/// Refuse a split in which an associative ID names no sub-face, or more than one.
/// Example: `require_every_id_used(&imprints, &names.split_keys)?`.
pub(super) fn require_every_id_used(
    imprints: &[Imprint],
    split_keys: &[String],
) -> Result<(), String> {
    let ids = imprints.iter().map(|imprint| &imprint.associative_id);
    for id in ids.filter(|id| !id.is_empty()) {
        let uses = split_keys.iter().filter(|key| *key == id).count();
        if uses != 1 {
            return Err(format!(
                "associativeId {id:?} names {uses} sub-faces: expected exactly one"
            ));
        }
    }
    Ok(())
}
