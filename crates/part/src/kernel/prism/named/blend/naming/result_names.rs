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

const TOPOLOGY_LEVELS: [(u32, ShapeEnum); 3] = [
    (1, ShapeEnum::Face),
    (2, ShapeEnum::Edge),
    (3, ShapeEnum::Vertex),
];

impl BlendCandidate {
    pub(super) fn result_names(
        &self,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<ResultNames, String> {
        let history_index = HistoryIndex::build(&self.history)?;
        let (mut entries, mut upper, mut splits) =
            (Vec::new(), Vec::new(), SplitTopologyNames::new());
        for (kind, shape_kind) in TOPOLOGY_LEVELS {
            let level = (document, feature, kind, shape_kind);
            upper = self.resolve_kind_level(level, &history_index, &upper, &mut splits)?;
            entries.extend(upper.iter().cloned());
        }
        Ok(ResultNames { entries, splits })
    }

    fn resolve_kind_level(
        &self,
        (doc, feat, kind, shape_kind): (DocumentGuid, FeatureId, u32, ShapeEnum),
        history_index: &HistoryIndex<'_>,
        upper: &[Entry],
        splits: &mut SplitTopologyNames,
    ) -> Result<Entries, String> {
        let inc = (!upper.is_empty())
            .then(|| UpperIncidenceIndex::build(upper, shape_kind))
            .transpose()?;
        let ctx = NamingCtx {
            document: doc,
            feature: feat,
            kind,
            history_index,
            upper,
            incidence: inc.as_ref(),
        };
        split_names_ctx(self.names_of_kind(&ctx, shape_kind)?, &ctx, splits)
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
    let direct = ctx
        .history_index
        .direct_name(shape, ctx.kind, ctx.document, ctx.feature)?;
    if let Some(key) = direct {
        return Ok(key);
    }
    if ctx.kind == 1 {
        return Err("blend face: expected kernel history".into());
    }
    let (doc, feat, k, up) = (ctx.document, ctx.feature, ctx.kind, ctx.upper);
    match ctx.incidence {
        Some(idx) => incident_name_indexed(doc, feat, k, shape, up, idx),
        None => incident_name(doc, feat, k, shape_kind, shape, up),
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
    let grouped = group_entries_by_name(names);
    let (mut vertex_upper, mut entries) = (None, Vec::new());
    for (parent, desc) in grouped {
        if let [shape] = desc.as_slice() {
            entries.push((parent, shape.clone()));
            continue;
        }
        let mut children = name_split_group(&parent, &desc, ctx, &mut vertex_upper)?;
        entries.extend(children.iter().cloned().zip(desc));
        children.sort();
        splits.insert(parent, children);
    }
    require_unique(&entries)?;
    Ok(entries)
}

fn group_entries_by_name(names: Entries) -> BTreeMap<Vec<u8>, Vec<Shape>> {
    let mut grouped = BTreeMap::<Vec<u8>, Vec<Shape>>::new();
    for (name, shape) in names {
        grouped.entry(name).or_default().push(shape);
    }
    grouped
}

fn name_split_group(
    parent: &[u8],
    descendants: &[Shape],
    ctx: &NamingCtx<'_>,
    vertex_upper: &mut Option<UpperIncidenceIndex>,
) -> Result<Vec<Vec<u8>>, String> {
    let mut w: Vec<_> = descendants
        .iter()
        .map(|s| incident_sources(s, ctx))
        .collect::<Result<_, _>>()?;
    if ctx.kind == 2 && !ctx.upper.is_empty() && has_duplicate_witnesses(&w) {
        let idx = match vertex_upper.as_ref() {
            Some(i) => i,
            None => vertex_upper.insert(UpperIncidenceIndex::build(ctx.upper, ShapeEnum::Vertex)?),
        };
        add_vertex_upper_witnesses(descendants, &mut w, ctx.upper, idx)?;
    }
    disambiguate_identical_siblings(descendants, &mut w, ctx.document, ctx.feature, ctx.kind)?;
    encode_split_names(parent, &w, ctx.document, ctx.feature, ctx.kind)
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
    for (rank, index) in sorted_sibling_indices(descendants)?.into_iter().enumerate() {
        witnesses[index].insert(split_ordinal_tag(document, feature, kind, rank + 1)?);
    }
    Ok(())
}

fn sorted_sibling_indices(descendants: &[Shape]) -> Result<Vec<usize>, String> {
    let mut keys: Vec<_> = descendants
        .iter()
        .enumerate()
        .map(|(i, s)| Ok((i, geometric_sort_key(s)?)))
        .collect::<Result<_, String>>()?;
    keys.sort_by_key(|(_, key)| *key);
    Ok(keys.into_iter().map(|(index, _)| index).collect())
}

fn split_ordinal_tag(
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
    ordinal: usize,
) -> Result<Vec<u8>, String> {
    crate::identity::SemanticReferenceName::new(
        document,
        feature.0,
        kind,
        "split",
        "ordinal",
        &[ordinal as u64],
    )?
    .encode()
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
    let cands: BTreeSet<_> = witnesses
        .iter()
        .flatten()
        .filter(|k| k.as_slice() != parent)
        .map(|k| (k.len(), k))
        .collect();
    let mut unresolved: Vec<_> = (0..witnesses.len())
        .flat_map(|a| ((a + 1)..witnesses.len()).map(move |b| (a, b)))
        .collect();
    let mut sigs = vec![BTreeSet::new(); witnesses.len()];
    cands
        .into_iter()
        .any(|(_, key)| apply_distinguishing_key(key, witnesses, &mut unresolved, &mut sigs))
        .then_some(sigs)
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

fn incident_sources(shape: &Shape, ctx: &NamingCtx<'_>) -> Result<BTreeSet<Vec<u8>>, String> {
    let mut parents = BTreeSet::new();
    ctx.history_index.contributing_names(shape, &mut parents);
    if ctx.kind == 1 {
        collect_child_contributors(shape, ShapeEnum::Edge, ctx.history_index, &mut parents)?;
    }
    if ctx.kind <= 2 {
        collect_child_contributors(shape, ShapeEnum::Vertex, ctx.history_index, &mut parents)?;
    }
    if let Some(index) = ctx.incidence {
        parents.extend(
            index
                .parent_indices(shape)
                .iter()
                .map(|&i| ctx.upper[i].0.clone()),
        );
    }
    Ok(parents)
}

fn collect_child_contributors(
    shape: &Shape,
    kind: ShapeEnum,
    history_index: &HistoryIndex<'_>,
    out: &mut BTreeSet<Vec<u8>>,
) -> Result<(), String> {
    for child in shapes(shape, kind)? {
        history_index.contributing_names(&child, out);
    }
    Ok(())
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
    let parents = matching_parent_names(kind, shape, upper)?;
    if parents.is_empty() {
        return Err(format!(
            "blend result kind {target_kind}: expected named incident entities"
        ));
    }
    DerivedReferenceName::new(document, feature.0, target_kind, "incidence", &parents)?.encode()
}

fn matching_parent_names(
    kind: ShapeEnum,
    shape: &Shape,
    upper: &[(Vec<u8>, Shape)],
) -> Result<Vec<Vec<u8>>, String> {
    let mut parents = Vec::new();
    for (name, entity) in upper {
        if shapes(entity, kind)?.iter().any(|c| c.is_same(shape)) {
            parents.push(name.clone());
        }
    }
    Ok(parents)
}

/// The check of [`require_unique`] for names in their byte order.
pub(super) fn require_different_neighbors(names: &[(Vec<u8>, Shape)]) -> Result<(), String> {
    match names.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        Some(pair) => require_unique(pair),
        None => Ok(()),
    }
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
