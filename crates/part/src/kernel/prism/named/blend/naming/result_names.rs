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

struct NamingCtx<'a> {
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
    history_index: &'a HistoryIndex<'a>,
    upper: &'a [Entry],
    incidence: Option<&'a UpperIncidenceIndex>,
}

impl BlendCandidate {
    pub(super) fn result_names(
        &self,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<ResultNames, String> {
        let history_index = HistoryIndex::build(&self.history)?;
        let (mut entries, mut upper, mut splits) =
            (Vec::new(), Vec::new(), SplitTopologyNames::new());
        for (kind, shape_kind) in [
            (1, ShapeEnum::Face),
            (2, ShapeEnum::Edge),
            (3, ShapeEnum::Vertex),
        ] {
            let incidence = (!upper.is_empty())
                .then(|| UpperIncidenceIndex::build(&upper, shape_kind))
                .transpose()?;
            let ctx = NamingCtx {
                document,
                feature,
                kind,
                history_index: &history_index,
                upper: &upper,
                incidence: incidence.as_ref(),
            };
            let names = self.names_of_kind(&ctx, shape_kind)?;
            upper = split_names_ctx(names, &ctx, &mut splits)?;
            entries.extend(upper.iter().cloned());
        }
        Ok(ResultNames { entries, splits })
    }

    fn names_of_kind(&self, ctx: &NamingCtx<'_>, shape_kind: ShapeEnum) -> Result<Entries, String> {
        shapes(&self.shape, shape_kind)?
            .into_iter()
            .map(|shape| Ok((resolve_entity_name(ctx, shape_kind, &shape)?, shape)))
            .collect()
    }
}

fn resolve_entity_name(
    ctx: &NamingCtx<'_>,
    shape_kind: ShapeEnum,
    shape: &Shape,
) -> Result<Vec<u8>, String> {
    if let Some(key) = ctx
        .history_index
        .direct_name(shape, ctx.kind, ctx.document, ctx.feature)?
    {
        return Ok(key);
    }
    if ctx.kind == 1 {
        return Err("blend face: expected kernel history".into());
    }
    match ctx.incidence {
        Some(idx) => {
            incident_name_indexed(ctx.document, ctx.feature, ctx.kind, shape, ctx.upper, idx)
        }
        None => incident_name(
            ctx.document,
            ctx.feature,
            ctx.kind,
            shape_kind,
            shape,
            ctx.upper,
        ),
    }
}

#[cfg(test)]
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
    let ctx = NamingCtx {
        document,
        feature,
        kind,
        history_index,
        upper,
        incidence,
    };
    split_names_ctx(names, &ctx, splits)
}

fn split_names_ctx(
    names: Entries,
    ctx: &NamingCtx<'_>,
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
        let child_names = name_split_group(&parent, &descendants, ctx, &mut vertex_upper)?;
        entries.extend(child_names.iter().cloned().zip(descendants));
        let mut sorted = child_names;
        sorted.sort();
        splits.insert(parent, sorted);
    }
    require_unique(&entries)?;
    Ok(entries)
}

fn name_split_group(
    parent: &[u8],
    descendants: &[Shape],
    ctx: &NamingCtx<'_>,
    vertex_upper: &mut Option<UpperIncidenceIndex>,
) -> Result<Vec<Vec<u8>>, String> {
    let mut witnesses = descendants
        .iter()
        .map(|s| incident_sources(s, ctx.history_index, ctx.upper, ctx.incidence, ctx.kind))
        .collect::<Result<Vec<_>, _>>()?;
    if ctx.kind == 2 && !ctx.upper.is_empty() && has_duplicate_witnesses(&witnesses) {
        let index = match vertex_upper.as_ref() {
            Some(i) => i,
            None => vertex_upper.insert(UpperIncidenceIndex::build(ctx.upper, ShapeEnum::Vertex)?),
        };
        add_vertex_upper_witnesses(descendants, &mut witnesses, ctx.upper, index)?;
    }
    disambiguate_identical_siblings(
        descendants,
        &mut witnesses,
        ctx.document,
        ctx.feature,
        ctx.kind,
    )?;
    encode_split_names(parent, &witnesses, ctx.document, ctx.feature, ctx.kind)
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
    if witnesses.iter().any(BTreeSet::is_empty) || !has_duplicate_witnesses(witnesses) {
        return Ok(());
    }
    let mut keys: Vec<_> = descendants
        .iter()
        .enumerate()
        .map(|(index, shape)| Ok((index, geometric_sort_key(shape)?)))
        .collect::<Result<_, String>>()?;
    keys.sort_by_key(|(_, key)| *key);
    for (rank, (index, _)) in keys.into_iter().enumerate() {
        let tag = crate::identity::SemanticReferenceName::new(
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
    let encode = |sig: &BTreeSet<Vec<u8>>| encode_one_split(parent, sig, document, feature, kind);
    match witnesses.iter().map(encode).collect::<Result<_, _>>() {
        Ok(names) => Ok(names),
        Err(limit) => {
            let signatures = distinguishing_signatures(parent, witnesses).ok_or(limit)?;
            signatures.iter().map(encode).collect()
        }
    }
}

fn encode_one_split(
    parent: &[u8],
    signature: &BTreeSet<Vec<u8>>,
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
) -> Result<Vec<u8>, String> {
    let mut parents = signature.clone();
    parents.insert(parent.to_vec());
    if parents.len() > DerivedReferenceName::MAX_PARENTS {
        return Err(format!(
            "split parents {}: expected at most {}",
            parents.len(),
            DerivedReferenceName::MAX_PARENTS
        ));
    }
    let parents: Vec<_> = parents.into_iter().collect();
    DerivedReferenceName::new(document, feature.0, kind, "split", &parents)?.encode()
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
        .flat_map(|a| ((a + 1)..witnesses.len()).map(move |b| (a, b)))
        .collect();
    let mut signatures = vec![BTreeSet::new(); witnesses.len()];
    for (_, key) in candidates {
        if apply_distinguishing_key(key, witnesses, &mut unresolved, &mut signatures) {
            return Some(signatures);
        }
    }
    None
}

fn apply_distinguishing_key(
    key: &Vec<u8>,
    witnesses: &[BTreeSet<Vec<u8>>],
    unresolved: &mut Vec<(usize, usize)>,
    signatures: &mut [BTreeSet<Vec<u8>>],
) -> bool {
    let before = unresolved.len();
    unresolved.retain(|&(a, b)| witnesses[a].contains(key) == witnesses[b].contains(key));
    if unresolved.len() != before {
        for (w, sig) in witnesses.iter().zip(signatures) {
            if w.contains(key) {
                sig.insert(key.clone());
            }
        }
    }
    unresolved.is_empty()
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
#[path = "result_names_tests.rs"]
mod tests;
