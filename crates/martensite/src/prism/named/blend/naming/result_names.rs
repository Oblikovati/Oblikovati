// SPDX-License-Identifier: GPL-2.0-only
//! Distinguish the descendants of a split by exact topology history.
use super::history_index::{HistoryIndex, UpperIncidenceIndex};
use super::*;

type Entry = (Vec<u8>, Shape);
type Entries = Vec<Entry>;

pub(super) struct ResultNames {
    pub(super) entries: Entries,
    pub(super) splits: SplitTopologyNames,
}

impl BlendCandidate {
    pub(super) fn result_names(
        &self,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<ResultNames, String> {
        let history_index = HistoryIndex::build(&self.history)?;
        let mut entries = Vec::new();
        let mut upper = Vec::new();
        let mut splits = SplitTopologyNames::new();
        for (kind, shape_kind) in [
            (1, ShapeEnum::Face),
            (2, ShapeEnum::Edge),
            (3, ShapeEnum::Vertex),
        ] {
            let incidence = if upper.is_empty() {
                None
            } else {
                Some(UpperIncidenceIndex::build(&upper, shape_kind)?)
            };
            let names = self.names_of_kind(
                document,
                feature,
                kind,
                shape_kind,
                &upper,
                &history_index,
                incidence.as_ref(),
            )?;
            upper = split_names(
                names,
                &history_index,
                &upper,
                incidence.as_ref(),
                document,
                feature,
                kind,
                &mut splits,
            )?;
            entries.extend(upper.iter().cloned());
        }
        Ok(ResultNames { entries, splits })
    }

    #[allow(clippy::too_many_arguments)]
    fn names_of_kind(
        &self,
        document: DocumentGuid,
        feature: FeatureId,
        kind: u32,
        shape_kind: ShapeEnum,
        upper: &[Entry],
        history_index: &HistoryIndex<'_>,
        incidence: Option<&UpperIncidenceIndex>,
    ) -> Result<Entries, String> {
        shapes(&self.shape, shape_kind)?
            .into_iter()
            .map(|shape| {
                let name = match history_index.direct_name(&shape, kind, document, feature)? {
                    Some(key) => key,
                    None if kind != 1 => match incidence {
                        Some(index) => {
                            incident_name_indexed(document, feature, kind, &shape, upper, index)?
                        }
                        None => incident_name(document, feature, kind, shape_kind, &shape, upper)?,
                    },
                    None => return Err("blend face: expected kernel history".into()),
                };
                Ok((name, shape))
            })
            .collect()
    }
}

#[allow(clippy::too_many_arguments)]
fn split_names(
    names: Entries,
    history_index: &HistoryIndex<'_>,
    upper: &[Entry],
    incidence: Option<&UpperIncidenceIndex>,
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
    splits: &mut SplitTopologyNames,
) -> Result<Entries, String> {
    let mut grouped = BTreeMap::<Vec<u8>, Vec<Shape>>::new();
    for (name, shape) in names {
        grouped.entry(name).or_default().push(shape);
    }
    let mut vertex_upper: Option<UpperIncidenceIndex> = None;
    let mut entries = Vec::new();
    for (parent, descendants) in grouped {
        if let [shape] = descendants.as_slice() {
            entries.push((parent, shape.clone()));
            continue;
        }
        let mut witnesses = descendants
            .iter()
            .map(|shape| incident_sources(shape, history_index, upper, incidence, kind))
            .collect::<Result<Vec<_>, _>>()?;
        if kind == 2 && !upper.is_empty() && has_duplicate_witnesses(&witnesses) {
            let index = match vertex_upper.as_ref() {
                Some(index) => index,
                None => vertex_upper.insert(UpperIncidenceIndex::build(upper, ShapeEnum::Vertex)?),
            };
            add_vertex_upper_witnesses(&descendants, &mut witnesses, upper, index)?;
        }
        disambiguate_identical_siblings(&descendants, &mut witnesses, document, feature, kind)?;
        let mut child_names = encode_split_names(&parent, &witnesses, document, feature, kind)?;
        entries.extend(child_names.iter().cloned().zip(descendants));
        child_names.sort();
        splits.insert(parent, child_names);
    }
    require_unique(&entries)?;
    Ok(entries)
}

fn has_duplicate_witnesses(witnesses: &[BTreeSet<Vec<u8>>]) -> bool {
    witnesses.iter().collect::<BTreeSet<_>>().len() < witnesses.len()
}

fn add_vertex_upper_witnesses(
    descendants: &[Shape],
    witnesses: &mut [BTreeSet<Vec<u8>>],
    upper: &[Entry],
    vertex_upper: &UpperIncidenceIndex,
) -> Result<(), String> {
    for (shape, witness) in descendants.iter().zip(witnesses.iter_mut()) {
        for vertex in shapes(shape, ShapeEnum::Vertex)? {
            for &idx in vertex_upper.parent_indices(&vertex) {
                witness.insert(upper[idx].0.clone());
            }
        }
    }
    Ok(())
}

fn disambiguate_identical_siblings(
    descendants: &[Shape],
    witnesses: &mut [BTreeSet<Vec<u8>>],
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
) -> Result<(), String> {
    if witnesses.iter().any(BTreeSet::is_empty) {
        return Ok(());
    }
    let unique: BTreeSet<&BTreeSet<Vec<u8>>> = witnesses.iter().collect();
    if unique.len() == witnesses.len() {
        return Ok(());
    }
    let mut keys: Vec<(usize, [i64; 6])> = descendants
        .iter()
        .enumerate()
        .map(|(index, shape)| Ok((index, geometric_sort_key(shape)?)))
        .collect::<Result<_, String>>()?;
    keys.sort_by_key(|(_, key)| *key);
    for (rank, (index, _)) in keys.into_iter().enumerate() {
        let tag = oblikovati_model::identity::SemanticReferenceName::new(
            document,
            feature.0,
            kind,
            "split",
            "ordinal",
            &[(rank + 1) as u64],
        )?
        .encode()?;
        witnesses[index].insert(tag);
    }
    Ok(())
}

pub(super) fn geometric_sort_key(shape: &Shape) -> Result<[i64; 6], String> {
    use martensite_tkmath::bnd::BoundingBox3;
    use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false).map_err(|cause| cause.to_string())?;
    let coords = bounds.get().map_err(|cause| cause.to_string())?;
    Ok(coords.map(|value| (value * 10_000.0).round() as i64))
}

fn encode_split_names(
    parent: &[u8],
    witnesses: &[BTreeSet<Vec<u8>>],
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
) -> Result<Vec<Vec<u8>>, String> {
    let encode = |signature: &BTreeSet<Vec<u8>>| {
        let mut parents = signature.clone();
        parents.insert(parent.to_vec());
        let parents: Vec<_> = parents.into_iter().collect();
        DerivedReferenceName::new(document, feature.0, kind, "split", &parents)?.encode()
    };
    match witnesses.iter().map(encode).collect::<Result<_, _>>() {
        Ok(names) => Ok(names),
        Err(limit) => {
            // Use a bounded exact signature when the complete ancestry does
            // not fit. A witness is useful only if it separates siblings.
            let signatures = distinguishing_signatures(parent, witnesses).ok_or(limit)?;
            signatures.iter().map(encode).collect()
        }
    }
}

fn distinguishing_signatures(
    parent: &[u8],
    witnesses: &[BTreeSet<Vec<u8>>],
) -> Option<Vec<BTreeSet<Vec<u8>>>> {
    let candidates: BTreeSet<_> = witnesses
        .iter()
        .flatten()
        .filter(|key| key.as_slice() != parent)
        .map(|key| (key.len(), key))
        .collect();
    let mut unresolved: Vec<_> = (0..witnesses.len())
        .flat_map(|first| ((first + 1)..witnesses.len()).map(move |second| (first, second)))
        .collect();
    let mut signatures = vec![BTreeSet::new(); witnesses.len()];
    for (_, key) in candidates {
        let remaining = unresolved.len();
        unresolved.retain(|&(first, second)| {
            witnesses[first].contains(key) == witnesses[second].contains(key)
        });
        if unresolved.len() != remaining {
            for (witnesses, signature) in witnesses.iter().zip(&mut signatures) {
                if witnesses.contains(key) {
                    signature.insert(key.clone());
                }
            }
        }
        if unresolved.is_empty() {
            return Some(signatures);
        }
    }
    None
}

fn incident_sources(
    shape: &Shape,
    history_index: &HistoryIndex<'_>,
    upper: &[Entry],
    incidence: Option<&UpperIncidenceIndex>,
    kind: u32,
) -> Result<BTreeSet<Vec<u8>>, String> {
    let mut parents = BTreeSet::new();
    history_index.contributing_names(shape, &mut parents);
    if kind == 1 {
        for edge in shapes(shape, ShapeEnum::Edge)? {
            history_index.contributing_names(&edge, &mut parents);
        }
    }
    if kind <= 2 {
        for vertex in shapes(shape, ShapeEnum::Vertex)? {
            history_index.contributing_names(&vertex, &mut parents);
        }
    }
    if let Some(index) = incidence {
        for &idx in index.parent_indices(shape) {
            parents.insert(upper[idx].0.clone());
        }
    }
    Ok(parents)
}

fn incident_name_indexed(
    document: DocumentGuid,
    feature: FeatureId,
    target_kind: u32,
    shape: &Shape,
    upper: &[(Vec<u8>, Shape)],
    incidence: &UpperIncidenceIndex,
) -> Result<Vec<u8>, String> {
    let parents: Vec<Vec<u8>> = incidence
        .parent_indices(shape)
        .iter()
        .map(|&idx| upper[idx].0.clone())
        .collect();
    if parents.is_empty() {
        return Err(format!(
            "blend result kind {target_kind}: expected named incident entities"
        ));
    }
    DerivedReferenceName::new(document, feature.0, target_kind, "incidence", &parents)?.encode()
}

pub(super) fn incident_name(
    document: DocumentGuid,
    feature: FeatureId,
    target_kind: u32,
    kind: ShapeEnum,
    shape: &Shape,
    upper: &[(Vec<u8>, Shape)],
) -> Result<Vec<u8>, String> {
    let mut parents = Vec::new();
    for (name, entity) in upper {
        if shapes(entity, kind)?
            .iter()
            .any(|candidate| candidate.is_same(shape))
        {
            parents.push(name.clone());
        }
    }
    if parents.is_empty() {
        return Err(format!(
            "blend result kind {target_kind}: expected named incident entities"
        ));
    }
    DerivedReferenceName::new(document, feature.0, target_kind, "incidence", &parents)?.encode()
}

pub(super) fn require_unique(names: &[(Vec<u8>, Shape)]) -> Result<(), String> {
    let mut seen = BTreeMap::new();
    for (name, shape) in names {
        if seen.insert(name, shape).is_some() {
            return Err(format!(
                "blend name {}: expected one result entity",
                super::super::diagnostics::format_shape_label(None, name, shape)
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
    use oblikovati_model::identity::SemanticReferenceName;

    #[test]
    fn split_descendants_use_exact_boundary_history_independent_of_result_order() {
        let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let name = |id, kind| {
            SemanticReferenceName::new(document, id, kind, "fixture", "source", &[1])
                .unwrap()
                .encode()
                .unwrap()
        };
        let shape = martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox::from_sizes(1., 1., 1.)
            .unwrap()
            .shape()
            .unwrap()
            .clone();
        let faces = shapes(&shape, ShapeEnum::Face).unwrap();
        let entries = vec![
            (name(1, 1), faces[0].clone()),
            (name(1, 1), faces[1].clone()),
        ];
        let other_edges = shapes(&faces[1], ShapeEnum::Edge).unwrap();
        let edge = shapes(&faces[0], ShapeEnum::Edge)
            .unwrap()
            .into_iter()
            .find(|edge| !other_edges.iter().any(|other| edge.is_same(other)))
            .unwrap();
        let witness = BlendHistoryRecord {
            name: name(2, 2),
            source: edge,
            generated: Vec::new(),
            modified: Vec::new(),
            deleted: false,
            transient: true,
        };
        let feature = FeatureId(3);
        let witness_history = std::slice::from_ref(&witness);
        let witness_index = HistoryIndex::build(witness_history).unwrap();
        let mut first = SplitTopologyNames::new();
        let bound = split_names(
            entries.clone(),
            &witness_index,
            &[],
            None,
            document,
            feature,
            1,
            &mut first,
        )
        .unwrap();
        let mut reversed = entries;
        reversed.reverse();
        let mut second = SplitTopologyNames::new();
        let rebound = split_names(
            reversed.clone(),
            &witness_index,
            &[],
            None,
            document,
            feature,
            1,
            &mut second,
        )
        .unwrap();
        assert_eq!(first, second);
        assert_eq!(first[&name(1, 1)].len(), 2);
        for (key, face) in bound {
            assert!(
                rebound
                    .iter()
                    .any(|(other, other_face)| other == &key && other_face.is_same(&face))
            );
            assert_ne!(key, name(1, 1));
        }
        let empty_index = HistoryIndex::build(&[]).unwrap();
        let ambiguous = split_names(
            reversed,
            &empty_index,
            &[],
            None,
            document,
            feature,
            1,
            &mut SplitTopologyNames::new(),
        );
        assert!(ambiguous.is_err());
    }
    #[test]
    fn oversized_split_ancestry_uses_a_stable_distinguishing_witness() {
        let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let name = |id, kind| {
            SemanticReferenceName::new(document, id, kind, "fixture", "source", &[1])
                .unwrap()
                .encode()
                .unwrap()
        };
        let first: BTreeSet<_> = (2..22).map(|id| name(id, 2)).collect();
        let mut second = first.clone();
        second.insert(name(22, 2));
        let parent = name(1, 1);
        let feature = FeatureId(23);
        let keys = encode_split_names(
            &parent,
            &[first.clone(), second.clone()],
            document,
            feature,
            1,
        )
        .unwrap();
        let reversed =
            encode_split_names(&parent, &[second, first.clone()], document, feature, 1).unwrap();
        assert_eq!(keys[0], reversed[1]);
        assert_eq!(keys[1], reversed[0]);
        assert_ne!(keys[0], keys[1]);
        assert!(
            encode_split_names(&parent, &[first.clone(), first], document, feature, 1).is_err()
        );
    }
}
